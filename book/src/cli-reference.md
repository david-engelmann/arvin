# CLI Reference

Arvin ships one binary whose `--state` option stands optional for read-only and configuration subcommands.

## Commands

```sh
arvin --version
arvin completions <bash|zsh|fish|powershell>
arvin mcp
arvin mcp-config <claude-code|codex|cursor>
arvin validate <path>
arvin explain <path> <run-id> [ISO-8601-instant]
arvin --state <path> register [--proof-interval N] [--missed-limit N] [--soft-ceiling N] [--hard-ceiling N] <run-id>
arvin --state <path> prove [--note TEXT] <run-id>
arvin --state <path> spend --amount N <run-id>
arvin --state <path> stage [--judge PROG [--judge-arg ARG ...] | --judge-fixture FILE] [--judge-model MODEL] <run-id>
arvin --state <path> pull <run-id>
arvin --state <path> log <run-id>
arvin --state <path> runs
```

## Exit codes

- Exit `0` indicates completed mutation, valid read-only output, clean help, version output, or shell completions.
- Exit `1` indicates a runtime, state corruption, symlink, missing file, or output write refusal.
- Exit `2` indicates malformed command-line arguments.
