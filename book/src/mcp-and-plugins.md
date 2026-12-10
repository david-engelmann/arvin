# MCP and AI Plugins

Arvin ships a zero-network, read-only stdio JSON-RPC 2.0 Model Context Protocol server and matching client manifests for `Claude Code`, `Codex`, and `Cursor`.

## MCP server tools (`arvin mcp`)

All five exported tools inspect state read-only without mutating files, refusing symlinks and never creating companion `.lock` files on missing paths.

| Tool name | Required parameters | Behavior |
| --- | --- | --- |
| `arvin_validate` | `state` | Runs strict `deadman-state/1` parsing and `DM-8` validation |
| `arvin_runs` | `state` | Returns standing run summaries in registration order |
| `arvin_explain` | `state`, `run`, `now` | Projects deterministic evaluation, missed proofs, and open judge seat |
| `arvin_log` | `state`, `run` | Returns the decision log records for one run |
| `arvin_provider_detect` | `model` | Resolves the System One provider dialect for a model identifier |

Input parsing bounds requests to `1 MiB` per line (`-32700` on overflow or duplicate JSON keys) and rejects unknown schema keys (`-32602`).

## Client setup (`arvin mcp-config`)

```sh
arvin mcp-config claude-code
arvin mcp-config codex
arvin mcp-config cursor
```

Manifests stand under `.claude-plugin/plugin.json`, `.codex-plugin/plugin.json`, and `.cursor-plugin/plugin.json` alongside the operational playbook at `skills/arvin/SKILL.md`.

## Fail-closed `PreToolUse` hook

Attach `examples/hooks/claude-pre-tool-use.py` to prevent watched agents from editing raw state JSON, deleting `.lock` files, or forging `arvin ... prove` heartbeats inside their own shell loop.
