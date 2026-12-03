# Security Model and Verification

## Release archive verification

Every GitHub Release publishes `SHA256SUMS.txt` alongside per-archive `.sha256` digests. The bundled POSIX `install.sh` script verifies the archive `SHA-256` digest automatically before unpacking, and refuses installation on any mismatch.

```sh
curl -fsSLO https://github.com/david-engelmann/arvin/releases/download/v0.3.0/arvin-v0.3.0-x86_64-unknown-linux-gnu.tar.gz
curl -fsSLO https://github.com/david-engelmann/arvin/releases/download/v0.3.0/SHA256SUMS.txt
sha256sum -c --ignore-missing SHA256SUMS.txt
```

## Threat boundaries

- Arvin executes zero external commands unless the caller explicitly passes `--judge PROG`, which spawns `PROG` directly via `Command` without invoking a shell.
- Arvin signals zero operating-system processes directly so host supervisors retain explicit control over process groups, containers, and sandboxes.
- Report suspected security vulnerabilities privately via [GitHub Security Advisories](https://github.com/david-engelmann/arvin/security/advisories/new).
