# Security Model and Verification

## Release archive verification and SLSA provenance

Every GitHub Release publishes `SHA256SUMS.txt`, per-archive `.sha256` files, and GitHub build provenance attestations (`actions/attest-build-provenance`). Both `install.sh` (POSIX) and `install.ps1` (Windows) verify archive `SHA-256` digests before unpacking and atomically replacing binaries.

```sh
curl -fsSLO https://github.com/david-engelmann/arvin/releases/download/v0.4.1/arvin-v0.4.1-x86_64-unknown-linux-gnu.tar.gz
curl -fsSLO https://github.com/david-engelmann/arvin/releases/download/v0.4.1/SHA256SUMS.txt
sha256sum -c --ignore-missing SHA256SUMS.txt
```

## Read-only and hook hardening

- Read-only `validate`, `explain`, and `arvin mcp` verify `symlink_metadata` plus open descriptor `fstat` (`is_file()`), refusing symbolic links and creating zero `.lock` files on missing paths.
- `examples/hooks/claude-pre-tool-use.py` fails closed at exit `2` on malformed JSON and inspects chained shell segments independently to block forged `arvin prove` calls and direct state edits.

## Threat boundaries and disclosure

- Arvin executes zero external commands unless `--judge PROG` is explicitly supplied, in which case `PROG` spawns directly via `Command` with zero shell interpolation.
- Arvin signals no OS processes directly so supervisors retain explicit control over process groups, containers, and sandboxes.
- Report security issues privately via [GitHub Security Advisories](https://github.com/david-engelmann/arvin/security/advisories/new).
