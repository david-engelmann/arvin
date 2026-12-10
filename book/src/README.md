# Arvin Operator Handbook

Arvin (`v0.4.1`) is the deterministic staged kill switch for autonomous agent runs, shipped as a standalone Rust crate, a single-binary CLI, an `abi3` Python binding, a read-only MCP stdio server, and a browser [WebAssembly Playground](https://david-engelmann.github.io/arvin/playground/).

A host registers each agent run in one `deadman-state/1` file, posts verifiable progress proofs and spend reports as work advances, and polls the evaluated stage before granting tools, budget, or execution.

## Install in one command

```sh
cargo install arvin
pip install arvin
cargo binstall arvin
brew install david-engelmann/tap/arvin
curl -fsSL https://raw.githubusercontent.com/david-engelmann/arvin/v0.4.1/install.sh | sh
```

Windows PowerShell installation

```powershell
irm https://raw.githubusercontent.com/david-engelmann/arvin/v0.4.1/install.ps1 | iex
```

## Handbook map

- [Quickstart](./quickstart.md) walks from registration through escalation, inspection, and latched pull.
- [Operator Guide](./guide.md) covers proof intervals, ceilings, hysteresis, and judge tuning.
- [Architecture and Guarantees](./architecture.md) explains exclusive locking, atomic publication, and crash safety.
- [Ladder and Hysteresis](./ladder-and-hysteresis.md) covers the six escalation rungs and two-evaluation recovery.
- [Wire Formats](./formats.md) documents `deadman-state/1` JSON fields and log records.
- [CLI Reference](./cli-reference.md) lists every CLI subcommand, option, and exit status.
- [System One Judges](./system-one-judges.md) explains confidence bars, fallbacks, and the five provider dialects.
- [MCP and AI Plugins](./mcp-and-plugins.md) documents the read-only `arvin mcp` server and `Claude` / `Codex` / `Cursor` plugins.
- [Defense-in-Depth Integration](./integration.md) shows shell completions and composition with `ironpost`, `nightlatch`, and `mayflybox`.
- [Benchmarks](./benchmarks.md) reports synthetic release microbenchmark latency across validation, explanation, and provider codecs.
- [Security Model and Verification](./security.md) covers `SHA256SUMS.txt` verification, hook guards, and vulnerability reporting.
