# Security Policy

## Supported Versions

Security fixes land on the `0.4.x` release line. Versions prior to `0.4.1` do not receive security patches.

## Security Model

Arvin evaluates run stage transitions deterministically over one local state file in the `deadman-state/1` format under an exclusive file lock. The library performs zero network access, stores zero credentials, and signals zero processes on its own. Hosts poll the evaluated stage and enforce it against their own processes, and any model consultation runs strictly inside the deterministic bounds of `CONTRACT.md`. When configured with a remote judge subprocess transport, TLS verification and transport security rely on the host transport binary.

## Reporting a Vulnerability

Do not open a public issue for a suspected security vulnerability. Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/david-engelmann/arvin/security/advisories/new) with a minimal synthetic reproduction, the affected version, and the contract obligation involved. Every report receives an initial review within seven days, and confirmed fixes ship with a regression pin in the test suite before public disclosure.
