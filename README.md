# rInstaller

An open-source, cross-platform, cross-language application packaging, installation, uninstallation, and incremental update framework written in Rust (targeting **Windows** and **Linux**).

## Architecture
rInstaller splits the end-user experience into two standalone applications backed by `rinstaller-core`:
- **Installer (`rinstaller-stub`)**: Self-extracting GUI/CLI setup wizard (`Welcome` → `Terms` → `Privacy` → `Install Setup` → `Install Progress` → `Install Complete`) with native OS folder browsing.
- **Control Utility (`rinstaller-control`, installed as `rinstaller-agent`)**: Standalone post-install utility located in the app root folder for **Current Installation**, **Incremental Updates**, **Integrity & Repair**, **Rollback**, **About**, and **Uninstall** (also linked to Windows Settings Uninstall & Modify/Repair).
- **Packager (`rpack`)**: Developer CLI to package apps into `.rpkg` containers, `rinstaller-release.json`, and self-extracting installers.

## Features
- **Cross-Language**: Packages any compiled or interpreted app via a declarative `rinstaller.toml` manifest.
- **Self-Extracting Installer (SFX)**: Single-binary installer using an indexed `.rpkg` per-file `zstd` container.
- **Intelligent Incremental Updates (GitHub Releases)**: Diffs local encoded `install-receipt.rdat` SHA-256 hashes against `rinstaller-release.json`, downloads only changed/added byte ranges via HTTP `Range` requests, and supports TOML-configured release channels (`channels = ["stable", ...]`).
- **Atomic Rollback & Repair**: Preserves local rollback snapshots during updates and repairs missing/corrupted files individually.
- **Integrity & Security**: Per-file SHA-256 checksum verification, Ed25519 release signing, and Zstd-compressed, salted `SHA-256` keystream-encoded `.rdat` install receipts with tamper detection.
- **UI**: CLI/`--silent` mode by default, with an optional `iced` (`wgpu` / `tiny-skia`) Bold Modular GUI (`--features gui`).

## Quick Start

See the full step-by-step guide in [docs/PACKAGING.md](docs/PACKAGING.md) and the complete line-by-line manifest reference in [docs/TOML_REFERENCE.md](docs/TOML_REFERENCE.md).

```bash
# 1. Build the packager, installer stub, and control utility
cargo build --release -p rinstaller-packer
cargo build --release -p rinstaller-stub -p rinstaller-control --features gui

# 2. Initialize rinstaller.toml in your app repository
./target/release/rpack init

# 3. (Optional) Generate an Ed25519 signing keypair
./target/release/rpack keygen

# 4. Package your app's dist/ directory into .rpkg + SFX installer
./target/release/rpack build \
  --manifest rinstaller.toml \
  --stub target/release/rinstaller-stub \
  --control target/release/rinstaller-control
```

## Versioning & Releases
This project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) (`MAJOR.MINOR.PATCH`).
Pushing a tag matching `v*.*.*` (e.g., `v0.1.0`) triggers [release.yml](.github/workflows/release.yml) to build and publish `rpack`, `rinstaller-stub`, and `rinstaller-control` binaries for Linux and Windows.
