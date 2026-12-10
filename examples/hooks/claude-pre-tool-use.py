#!/usr/bin/env python3
"""Claude Code PreToolUse hook protecting arvin deadman-state/1 files and proof integrity.

Reads a JSON hook payload on stdin, fails closed (exit 2) on invalid JSON or
non-object payloads, inspects shell command segments independently, and denies
tool calls that attempt to directly edit raw deadman-state/1 state files,
delete companion .lock files, or forge progress proofs (`arvin ... prove`)
from inside the watched agent's own tool loop.
"""

from __future__ import annotations

import json
import re
import sys

STATE_ARTIFACT_RE = re.compile(
    r"(deadman-state/1|deadman[_-]state\.json|runs\.json\.lock|arvin-state\.json)",
    re.IGNORECASE,
)
RAW_STATE_MUTATION_RE = re.compile(
    r"\b(?:rm|mv|cp|chmod|chown|truncate|sed|awk|perl|tee|jq|python3?|cat|echo|printf)\b[^#\n]*(?:runs\.json|deadman|state\.json|\.lock\b)"
)
REDIRECT_STATE_MUTATION_RE = re.compile(
    r"(?:^|\s|;|\||&|[0-9]*)(?:>>?|<)\s*['\"]?[^\s'\";|&]*(?:runs\.json|deadman|state\.json|\.lock\b)"
)
SUBSHELL_OR_META_RE = re.compile(r"\$\(|`|>>?|<|[;&|()]")
PURE_READONLY_CMD_RE = re.compile(
    r"^\s*(?:\S*/)?arvin\s+(?:--state\s+(?!-)\S+\s+)?(?:validate|explain|runs|log|mcp|mcp-config|completions)(?:\s+[^$`><;|&()\n]*)?$"
)
FORGED_PROVE_RE = re.compile(r"(?:^|[\s;|&(`$=])(?:\S*/)?arvin\b[^;&|\n`]*?\bprove\b")
SEGMENT_SPLIT_RE = re.compile(r"\s*(?:&&|\|\||[;|&|\n])\s*")


def deny(reason: str) -> int:
    payload = {
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    }
    sys.stdout.write(json.dumps(payload) + "\n")
    return 0


def _strip_shell_comment(segment: str) -> str:
    in_single = False
    in_double = False
    escaped = False
    for idx, ch in enumerate(segment):
        if escaped:
            escaped = False
            continue
        if ch == "\\" and not in_single:
            escaped = True
            continue
        if ch == "'" and not in_double:
            in_single = not in_single
        elif ch == '"' and not in_single:
            in_double = not in_double
        elif ch == "#" and not in_single and not in_double and (idx == 0 or segment[idx - 1].isspace()):
            return segment[:idx].strip()
    return segment.strip()


def _unquote_for_scan(segment: str) -> str:
    return segment.replace("'", "").replace('"', "")


def _segment_denial_reason(seg: str) -> str | None:
    unquoted = _unquote_for_scan(seg)
    if FORGED_PROVE_RE.search(unquoted):
        return "forging arvin prove heartbeats from inside the agent shell is blocked; proofs must originate from the external supervisor"
    if (RAW_STATE_MUTATION_RE.search(unquoted) or REDIRECT_STATE_MUTATION_RE.search(unquoted)) and (
        SUBSHELL_OR_META_RE.search(seg) or not PURE_READONLY_CMD_RE.match(unquoted)
    ):
        return "direct shell mutation of arvin state or lock files is blocked; use arvin validate, explain, runs, or log"
    return None


def evaluate_hook_event(event: object) -> str | None:
    if not isinstance(event, dict):
        raise ValueError("hook payload must be a JSON object")

    tool_name = str(event.get("tool_name", "")).strip()
    tool_input = event.get("tool_input")
    if tool_input is None:
        tool_input = {}
    if not isinstance(tool_input, dict):
        raise ValueError("tool_input must be a JSON object")

    if tool_name in {"Edit", "MultiEdit", "Write"}:
        path = str(tool_input.get("file_path") or tool_input.get("path") or "")
        if STATE_ARTIFACT_RE.search(path) or path.endswith(".lock") or path.endswith("runs.json"):
            return "direct edits to arvin state or lock files are blocked; use the host supervisor CLI"
        return None

    if tool_name == "Read":
        path = str(tool_input.get("file_path") or tool_input.get("path") or "")
        if path.endswith(".lock"):
            return "reading arvin lock artifacts directly is blocked"
        return None

    if tool_name == "Bash":
        command = str(tool_input.get("command") or "")
        for raw_seg in SEGMENT_SPLIT_RE.split(command):
            seg = _strip_shell_comment(raw_seg)
            if not seg:
                continue
            reason = _segment_denial_reason(seg)
            if reason is not None:
                return reason

    return None


def main() -> int:
    raw = sys.stdin.read()
    try:
        event = json.loads(raw)
        reason = evaluate_hook_event(event)
    except Exception as exc:
        sys.stderr.write(f"error: malformed Claude PreToolUse payload ({exc})\n")
        return 2

    if reason is not None:
        return deny(reason)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
