# rInstaller

An open-source, cross-platform, cross-language application packaging, installation, uninstallation, and incremental update framework written in Rust (targeting **Windows** and **Linux**).

## Features
- **Cross-Language**: Packages any compiled or interpreted app via a declarative `rinstaller.toml` manifest.
- **Self-Extracting Installer (SFX)**: Zero-dependency single-binary installer using an indexed `.rpkg` per-file `zstd` container.
- **Intelligent Incremental Updates (GitHub Releases)**: Diffs local `install-receipt.json` SHA-256 hashes against `rinstaller-release.json` and downloads only changed/added byte ranges via HTTP `Range` requests.
- **Dynamic-Link Friendly**: Supports modular `lib/` layouts (`.dll` / `.so`) so unchanged libraries and assets are skipped during updates.
- **Integrity & Security**: Per-file SHA-256 checksum verification, `verify`/`repair` commands, and optional Ed25519 release signing.
- **UI**: CLI/`--silent` mode by default, with an optional `iced` (`tiny-skia` software-rendered) GUI backend (`--features gui`).

## Quick Start

```bash
# 1. Initialize rinstaller.toml in your app repository
cargo run -p rinstaller-packer -- init

# 2. (Optional) Generate an Ed25519 signing keypair
cargo run -p rinstaller-packer -- keygen

# 3. Package your app's dist/ directory
cargo run -p rinstaller-packer -- build --manifest rinstaller.toml --stub target/release/rinstaller-stub
```

## Versioning & Releases
This project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) (`MAJOR.MINOR.PATCH`).
Pushing a tag matching `v*.*.*` (e.g., `v0.1.0`) triggers [release.yml](.github/workflows/release.yml) to build and publish `rpack` and `rinstaller-stub` binaries for Linux and Windows.
