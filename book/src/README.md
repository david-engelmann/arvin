# Arvin Operator Handbook

Arvin (`v0.3.0`) is the deterministic staged cutoff switch for autonomous agent runs, shipped as a standalone Rust library, a single-binary CLI, and an `abi3` Python binding.

A host registers each agent run in one `deadman-state/1` state file, posts verifiable progress proofs and spend reports as work advances, and polls the evaluated stage before granting further tools, budget, or sandbox execution.

## Install in one command

```sh
cargo install arvin
pip install arvin
cargo binstall arvin
curl -fsSL https://raw.githubusercontent.com/david-engelmann/arvin/v0.3.0/install.sh | sh
```

## Quick links

- [Operator Guide](./guide.md) for proof interval tuning, spend ceilings, hysteresis, and System One consultations.
- [Architecture and Guarantees](./architecture.md) for exclusive advisory locking, atomic state publication, and latched `kill`.
- [Wire Formats and CLI Reference](./formats.md) for the `deadman-state/1` JSON schema, exit codes, and subcommands.
- [Shell Completions and Defense-in-Depth Integration](./integration.md) for `arvin completions` and optional composition with `ironpost`, `nightlatch`, and `mayflybox`.
- [Security Model and Verification](./security.md) for release checksum verification and vulnerability disclosure.
