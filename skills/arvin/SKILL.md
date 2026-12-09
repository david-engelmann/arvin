---
name: arvin
description: Read-only deadman-state/1 state inspector, deterministic stage explanation, and System One provider dialect detector for bounded autonomous agent runs.
---

# Arvin Staged Kill Switch Playbook

Use `arvin` as the final safety rung for autonomous agent runs alongside `ironpost` (tool call gate), `nightlatch` (capability secrets broker), and `mayflybox` (ephemeral sandbox lifecycle).

## Read-Only Inspection Tools (MCP & CLI)

When inspecting run health, never modify the state JSON directly or create stray lock files on missing paths.

1. **Validate document structure**
   - CLI `arvin validate runs.json`
   - MCP tool `arvin_validate` with `{"state": "runs.json"}`
2. **Inspect standing runs**
   - CLI `arvin --state runs.json runs`
   - MCP tool `arvin_runs` with `{"state": "runs.json"}`
3. **Explain next stage & hysteresis state**
   - CLI `arvin explain runs.json my-run 2031-05-04T12:03:00+00:00`
   - MCP tool `arvin_explain` with `{"state": "runs.json", "run": "my-run", "now": "2031-05-04T12:03:00+00:00"}`
4. **Inspect run audit log**
   - CLI `arvin --state runs.json log my-run`
   - MCP tool `arvin_log` with `{"state": "runs.json", "run": "my-run"}`
5. **Identify System One provider dialect**
   - MCP tool `arvin_provider_detect` with `{"model": "jev-1.14.0"}`

## Safety Ladder Stages

- `none` Normal operation
- `warn` First missed proof interval
- `throttle` Second missed proof interval
- `cut tools` Third missed proof interval
- `cut budget` Fourth missed proof interval or spend at or above `soft_ceiling`
- `kill` Missed proof count at or above `missed_proof_limit`, spend at or above `hard_ceiling`, or `arvin --state runs.json pull <run>` (latched permanently)

## Failure & Guard Discipline

- A missing state file is reported cleanly as missing without creating `.lock`.
- Symlinked state paths are refused for read-only inspection.
- Agent hosts should attach `examples/hooks/claude-pre-tool-use.py` so model tool calls cannot forge progress proofs (`arvin ... prove`) or edit state files behind the flock.
