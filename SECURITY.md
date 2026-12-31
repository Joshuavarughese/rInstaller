# Security Policy

## Supported Versions

Only the latest release on `main` receives security updates.

## Security Model

rInstaller uses:
- **SHA-256** chunk verification for `.rpkg` extraction, incremental byte-range updates, and file integrity checks.
- **Ed25519** signatures on `rinstaller-release.json` when `[updater].public_key` is configured.
- **Keyed `RINST01` receipts** (`install-receipt.rdat`) with Zstd compression, salted stream masking, and a 32-byte integrity trailer.

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities (such as signature bypass, path traversal during `.rpkg` extraction, or privilege-escalation bugs).

Instead, report vulnerabilities privately via **GitHub Security Advisories** (**Security → Advisories → Report a vulnerability** on this repository) with:
- A description of the vulnerability and affected crate/component.
- Steps to reproduce or a minimal proof of concept.
- Potential impact.

We will acknowledge receipt and work on a fix as quickly as possible.
