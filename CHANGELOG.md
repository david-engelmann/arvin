# Changelog

All notable changes to arvin are recorded in this file.

## 0.4.1 on 2026-12-10

- Published the Homebrew formula tap under `david-engelmann/homebrew-tap` and wired `.github/workflows/homebrew-tap.yml` to update `Formula/arvin.rb` automatically on release publication.
- Switched Linux release binaries to `cargo-zigbuild` targeting GNU libc `2.28` (`debian:12`, `rockylinux:9`, `amazonlinux:2023`, and `ubuntu:22.04`), added `.claude-plugin/marketplace.json` passing `claude plugin validate .` cleanly, added `SHA256SUMS.txt` hashing for Python wheels and sdist alongside binary archives, added OpenGraph social metadata to the handbook and the host TLS note in `SECURITY.md`, noted `deadman-state/1` format stability in `README.md`, and replaced the 12 s wall-clock stage test in `tests/arvin.rs` with a deterministic operation counter.

## 0.4.0 on 2026-12-09

- Added root `deny.toml`, `.codexignore`, `.github/dependabot.yml`, Node-24 SHA-pinned CI and release workflows with SLSA build provenance, `x86_64-apple-darwin` release tarballs, Windows `install.ps1`, Homebrew formula `packaging/homebrew/arvin.rb`, and synthetic benchmark `examples/bench.rs` under `DM-30`.
- Added read-only `validate` and `explain` operations across library, CLI (`arvin validate`, `arvin explain`), and Python bindings (`arvin.validate_state`, `arvin.explain_state`) without creating `.lock` files on missing paths and refusing symlinks under `DM-31`.
- Added read-only stdio JSON-RPC 2.0 server `arvin mcp` (`arvin_validate`, `arvin_runs`, `arvin_explain`, `arvin_log`, `arvin_provider_detect`), `arvin mcp-config`, multi-client `.claude-plugin`/`.codex-plugin`/`.cursor-plugin` manifests, `skills/arvin/SKILL.md`, and fail-closed `examples/hooks/claude-pre-tool-use.py` under `DM-31`.
- Enabled `wasm32-unknown-unknown` core library compilation, added the `playground/` WASM crate and zero-server `playground/web/index.html` published at GitHub Pages `/playground/`, expanded the mdBook handbook to twelve chapters, and shipped deterministic brand media + terminal demo assets under `DM-32` and `DM-33`.

## 0.3.0 on 2026-12-03

- Isolated the internal `codepoint_scan` gate binary into an unpublished `crates/codepoint_scan` workspace member so bare `cargo install arvin` and `cargo install --path .` install only the `arvin` binary without `--bin arvin` under `DM-29`.
- Added `arvin completions` generating shell completions for `bash`, `zsh`, `fish`, and `powershell`, `[package.metadata.binstall]` metadata, and a checksum-verifying POSIX `install.sh` paired with `SHA256SUMS.txt` release assets under `DM-29`.
- Added the `mdBook` operator handbook under `book/` deployed via `.github/workflows/docs.yml`, `docs/README.md`, `examples/README.md`, adaptive light and dark SVGs (`hero.svg`, `architecture.svg`, `safety-stack.svg`), and `1280x640` social cards under `DM-29`.

## 0.2.1 on 2026-12-01

- Version parity moved to 0.2.1 at every release seat across the Cargo manifests, the Python package, and the project metadata under `DM-26`, with the release workflow verifying the parity and the tag match before any publish leg.
- Linux release wheels now build on the `ubuntu-22.04` runners and the published wheels carry the `manylinux_2_34` platform tag, so they install on systems with older glibc versions under `DM-26`.

## 0.2.0 on 2026-11-26

- Default decision model advanced to `jev-1.14.0` with backward-compatible reading and replay of recorded `jev-1.13.0` fixtures under `DM-24`.
- First-class provider wire codecs and `JUDGE_MODELS` support added across TypeSafe (`jev-1.14.0`, `jev-1.13.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`, `gpt-oss-safeguard-120b`, `gpt-oss-safeguard-20b`), Perplexity (`pplx-decider-v1.3`, `pplx-decider-latest`, `pplx-decider-flash-v1.3`, `pplx-decider-flash-latest`), and Cloudflare (`@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `clef`, `clef-flash`), plus standalone HTTPS helper `examples/decision_judge.py`.
- Configurable `--judge-model` on the command line and `judge_model` plus callable `transport` on `arvin.stage_with_model` in Python.
- Read-only `runs` on `Switch`, `arvin --state STATE runs`, and `arvin.runs(state)` summary inspection added alongside top-level `-V` and `--version` flags under `DM-25`.
- Cross-platform lock identity and portability CI added across Linux, macOS, and Windows, with PyO3 `0.30` `abi3-py39` bindings, PEP 561 `py.typed` and `__init__.pyi` type stubs, and automated `v0.2.0` release workflows under `DM-26`.

## 0.1.0 on 2026-11-15

- Deterministic staged escalation engine (`none`, `warn`, `throttle`, `cut tools`, `cut budget`, `kill`) over `deadman-state/1` with missed-proof counting, spend ceilings, two-evaluation step-down hysteresis, and latched operator pull (`DM-1` through `DM-12`).
- Decision model consultation seat (`stage_with_model`), rendered vignette (`DM-14`), confidence bars (`DM-15`), fallback classes (`DM-16`), subprocess and fixture transports (`DM-20`, `DM-21`), and certified step-down ancestry (`DM-22`, `DM-23`).
