# Wire Formats and CLI Reference

## State document (`deadman-state/1`)

Every `arvin` state file sets `format` to `deadman-state/1` alongside a `runs` array preserving registration order. Each run object stores `id`, `registered_at`, `proof_interval_seconds`, `missed_proof_limit`, `soft_ceiling`, `hard_ceiling`, `spend_total`, `last_proof_at`, `stage`, `clean_evals`, `killed`, and its gapless `log` array.

## CLI subcommands and exit codes

```sh
arvin --version
arvin completions <bash|zsh|fish|powershell>
arvin --state <path> register [--proof-interval N] [--missed-limit N] --soft-ceiling N --hard-ceiling N <run-id>
arvin --state <path> prove [--note TEXT] <run-id>
arvin --state <path> spend --amount N <run-id>
arvin --state <path> stage [--judge PROG [--judge-arg ARG ...] | --judge-fixture FILE] [--judge-model MODEL] <run-id>
arvin --state <path> pull <run-id>
arvin --state <path> log <run-id>
arvin --state <path> runs
```

- Exit `0` indicates a completed operation or clean help, version, or completion output.
- Exit `1` indicates a domain or I/O refusal (such as duplicate registration, corrupt state JSON, or broken output pipe).
- Exit `2` indicates malformed command-line usage.
