<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/arvin-lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/arvin-lockup-light.svg">
  <img alt="arvin v0.4.1 brand lockup" src="docs/media/arvin-lockup-dark.svg" width="960">
</picture>

[![CI](https://github.com/david-engelmann/arvin/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/arvin/actions/workflows/ci.yml)
[![Portability](https://github.com/david-engelmann/arvin/actions/workflows/portability.yml/badge.svg)](https://github.com/david-engelmann/arvin/actions/workflows/portability.yml)
[![Crates.io](https://img.shields.io/crates/v/arvin.svg)](https://crates.io/crates/arvin)
[![PyPI](https://img.shields.io/pypi/v/arvin.svg)](https://pypi.org/project/arvin/)
[![docs.rs](https://docs.rs/arvin/badge.svg)](https://docs.rs/arvin)
[![Handbook](https://img.shields.io/badge/handbook-github%20pages-f59e0b.svg)](https://david-engelmann.github.io/arvin/)
[![Playground](https://img.shields.io/badge/playground-wasm32-ef4444.svg)](https://david-engelmann.github.io/arvin/playground/)
[![Release](https://img.shields.io/badge/release-v0.4.1-blue.svg)](https://github.com/david-engelmann/arvin/releases/tag/v0.4.1)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Deterministic staged kill switch and safety ladder for autonomous agent runs.**

[Install](#install) | [Quickstart](#quickstart) | [Interactive Playground](#interactive-playground) | [Architecture](#architecture) | [Usage](#usage) | [MCP and AI Plugins](#mcp-and-ai-plugins) | [Benchmarks](#benchmarks) | [Guides and examples](#guides-and-examples) | [Contributing](CONTRIBUTING.md)

</div>

Arvin gives every autonomous run a bounded lease on tools, budget, and execution. A host supervisor registers the run, posts periodic progress proofs and spend reports into one locked `deadman-state/1` state file, and polls the evaluated rung (`none`, `warn`, `throttle`, `cut tools`, `cut budget`, `kill`) before granting further capabilities. Upward escalations act immediately, downward recovery waits for two consecutive clean evaluations, and `kill` latches forever. The `deadman-state/1` format identifier is a legacy permanent wire name that remains stable across all releases.

<div align="center">
  <img src="docs/media/demo.gif" alt="arvin v0.4.1 interactive CLI lifecycle demo" width="840">
</div>

## Install

Install from Cargo, PyPI, `cargo-binstall`, Homebrew, POSIX `install.sh`, Windows `install.ps1`, or prebuilt archives on the [v0.4.0 release](https://github.com/david-engelmann/arvin/releases/tag/v0.4.1).

```sh
# Rust binary and library
cargo install arvin

# Python abi3 package
pip install arvin

# Prebuilt Rust CLI via cargo-binstall or Homebrew
cargo binstall arvin
brew install david-engelmann/tap/arvin

# Checksum-verified POSIX shell installer (Linux and macOS ARM64/x86_64)
curl -fsSL https://raw.githubusercontent.com/david-engelmann/arvin/v0.4.1/install.sh | sh

# Source build from a local checkout
cargo install --path .
```

Windows PowerShell installer with `SHA-256` verification

```powershell
irm https://raw.githubusercontent.com/david-engelmann/arvin/v0.4.1/install.ps1 | iex
```

Published Linux binary and Python wheel artifacts target `arvin-v0.4.1-x86_64-unknown-linux-gnu.tar.gz`, `arvin-v0.4.1-aarch64-unknown-linux-gnu.tar.gz`, `arvin-v0.4.1-aarch64-apple-darwin.tar.gz`, `arvin-v0.4.1-x86_64-apple-darwin.tar.gz`, `arvin-v0.4.1-x86_64-pc-windows-msvc.zip`, and `arvin-0.4.1-cp39-abi3-manylinux_2_34_x86_64.whl` alongside `SHA256SUMS.txt` and SLSA build provenance attestations.

## Quickstart

Register a run, validate state strictly read-only, record spend, inspect deterministic evaluation with `explain`, and pull `kill`.

```sh
arvin --state runs.json register agent-01 --proof-interval 60 --missed-limit 5 --soft-ceiling 500 --hard-ceiling 900
arvin validate runs.json
arvin --state runs.json spend --amount 550 agent-01
arvin explain runs.json agent-01
arvin --state runs.json pull agent-01
```

Drive the exact same state machine natively in Rust ([examples/quickstart.rs](examples/quickstart.rs)) or Python ([examples/supervisor_loop.py](examples/supervisor_loop.py)).

```python
import arvin

state = "runs.json"
arvin.register(state, "agent-01", "2031-05-04T12:00:00+00:00", soft_ceiling=500, hard_ceiling=900)
arvin.spend(state, "agent-01", 550, "2031-05-04T12:00:30+00:00")
plan = arvin.explain_state(state, "agent-01", "2031-05-04T12:00:45+00:00")
print(plan["warranted_stage"], plan["projected_stage"], plan["reasons"])
```

## Interactive Playground

Inspect `deadman-state/1` state JSON, test duplicate-key strict parsing, simulate six-rung hysteresis across custom ISO-8601 instants, and inspect System One wire requests locally inside the zero-server [WebAssembly Playground](https://david-engelmann.github.io/arvin/playground/) compiled from pure `arvin` to `wasm32-unknown-unknown`.

## Architecture

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/how-it-works-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/how-it-works-light.svg">
  <img alt="arvin evaluation lifecycle diagram" src="docs/media/how-it-works-dark.svg" width="940">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/ladder-hysteresis-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/ladder-hysteresis-light.svg">
  <img alt="arvin six-rung safety ladder and hysteresis" src="docs/media/ladder-hysteresis-dark.svg" width="940">
</picture>

</div>

| Stage | Upward warrant | Recovery rule | Host enforcement action |
| --- | --- | --- | --- |
| `none` | Initial baseline with zero triggers | Holding baseline | Run with full host policy |
| `warn` | `1` missed proof interval | Steps down on `2`nd clean evaluation (requiring `>= 0.85` model endorsement when judged) | Emit supervisor alert and watch cadence |
| `throttle` | `2` missed proof intervals | Steps down on `2`nd clean evaluation (requiring `>= 0.85` model endorsement when judged) | Insert host backoff between tool calls |
| `cut tools` | `3` missed proof intervals | Steps down on `2`nd clean evaluation (requiring `>= 0.85` model endorsement when judged) | Revoke mutating and external tools |
| `cut budget` | `4+` missed or `spend_total >= soft_ceiling` | Steps down on `2`nd clean evaluation | Halt model spend and notify operator |
| `kill` | `missed_proof_limit`, `hard_ceiling`, or `pull` | Latched permanently until new run registration | Tear down container and revoke tokens |

### Composing the runtime defense stack

Arvin carries zero dependencies on sibling tools and signals no OS processes directly. Hosts compose it cleanly as the final rung alongside `ironpost` (pre-call firewall), `nightlatch` (capability secrets broker), and `mayflybox` (disposable Linux sandbox). See [Four-Tool Suite Composition](https://david-engelmann.github.io/mayflybox/suite-composition.html) and the runnable [composition script](https://github.com/david-engelmann/mayflybox/blob/main/examples/suite-composition/run.py) verified end to end on Ubuntu 24.04.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/safety-stack-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/safety-stack-light.svg">
  <img alt="runtime safety stack diagram" src="docs/media/safety-stack-dark.svg" width="940">
</picture>

</div>

## Usage

Every mutation acquires an exclusive advisory lock (`flock` on Unix, `LockFileEx` on Windows) and writes via temp file plus atomic rename. Read-only `validate`, `explain`, and MCP calls refuse symbolic links and never create `.lock` files on missing paths.

```sh
arvin validate runs.json
arvin explain runs.json agent-01 2031-05-04T12:03:00+00:00
arvin --state runs.json runs
arvin --state runs.json log agent-01
arvin completions bash
```

Optional System One judge consultations (`--judge`, `--judge-fixture`, or Python `stage_with_model`) open only at the middle rungs (`warn`, `throttle`, `cut tools`) and support TypeSafe (`jev-1.14.0`, `jev-1.13.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`, `gpt-oss-safeguard-120b`, `gpt-oss-safeguard-20b`), Perplexity (`pplx-decider-v1.3`), and Cloudflare (`@cf/cloudflare/clef`).

## MCP and AI Plugins

Run `arvin mcp` for a strictly read-only line-delimited JSON-RPC 2.0 stdio server (`arvin_validate`, `arvin_runs`, `arvin_explain`, `arvin_log`, `arvin_provider_detect`) with 1 MiB line bounds and strict duplicate-key rejection. Generate ready-to-paste client configs or load bundled manifests from `.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, and `skills/arvin/SKILL.md`.

```sh
/plugin install arvin --marketplace david-engelmann/arvin
arvin mcp-config claude-code
arvin mcp-config codex
arvin mcp-config cursor
```

Attach [examples/hooks/claude-pre-tool-use.py](examples/hooks/claude-pre-tool-use.py) in Claude Code to block watched agent shells from forging `arvin prove` heartbeats or modifying raw state or `.lock` files behind the flock.

## Benchmarks

Synthetic release measurements produced by `cargo run --release --example bench`

| Operation | Mean latency | Throughput |
| --- | --- | --- |
| `validate_state_bytes (1 run)` | `9.67 us` | `103,410 ops/s` |
| `validate_state_bytes (100 runs)` | `681.82 us` | `1,467 ops/s` |
| `explain_state_bytes (warm step-down)` | `7.90 us` | `126,646 ops/s` |
| `simulate_stage_json + vignette` | `23.27 us` | `42,978 ops/s` |
| `detect_provider + openai codec` | `12.40 us` | `80,676 ops/s` |

## Guides and examples

- [Operator Guide](docs/GUIDE.md) ([docs/GUIDE.md](docs/GUIDE.md)) and twelve-chapter [Operator Handbook](https://david-engelmann.github.io/arvin/)
- [examples/README.md](examples/README.md), [examples/quickstart.rs](examples/quickstart.rs), [examples/supervisor_loop.py](examples/supervisor_loop.py), [examples/bench.rs](examples/bench.rs), and [examples/hooks/claude-pre-tool-use.py](examples/hooks/claude-pre-tool-use.py)
- [Documentation Index](docs/README.md) and [Contract](CONTRACT.md)
- [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md)

## Status

In [CONTRACT.md](CONTRACT.md), obligations DM-1 to DM-33 state the full specification for `arvin` `v0.4.0` over `deadman-state/1`, shipping native Rust, `abi3` Python, `wasm32` browser playground, read-only MCP inspection, signed `v0.4.0` release binaries, and full handbook verification.

## License

MIT. See [LICENSE](LICENSE) and [CHANGELOG.md](CHANGELOG.md).
