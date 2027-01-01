<div align="center">

<img src="assets/rInstaller_Logo.png" alt="rInstaller Logo" width="112" />

# rInstaller

**Open-source, cross-platform, cross-language application packaging, installer, uninstaller, and incremental updater framework written in Rust.**

[![CI](https://github.com/joshuavarughese/rInstaller/actions/workflows/ci.yml/badge.svg)](.github/workflows/ci.yml)
[![Release](https://github.com/joshuavarughese/rInstaller/actions/workflows/release.yml/badge.svg)](.github/workflows/release.yml)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-0ea5e9.svg)](https://joshuavarughese.github.io/rInstaller/)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](Cargo.toml)
[![Platforms: Windows & Linux](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-informational.svg)](docs/PACKAGING.md)

[Documentation Site](https://joshuavarughese.github.io/rInstaller/) • [Screenshots Gallery](https://joshuavarughese.github.io/rInstaller/pages/screenshots.html) • [Packaging Guide](docs/PACKAGING.md) • [`rinstaller.toml` Reference](docs/TOML_REFERENCE.md) • [AI Packaging Skill](skills/rinstaller-packaging/SKILL.md)

</div>

---

## Overview

> [!NOTE]
> **Status: Active Development** — `rInstaller` is currently in the development stage and has so far only been tested with **compiled-language binaries** (such as Rust, C/C++, and Go). Interpreted runtime bundles (such as Python, Node.js, etc.) have not yet been tested.

**rInstaller** is designed to package applications into:

1. **A self-extracting Installer (`-setup` / `-setup.exe`)** — guides end users through Welcome, Terms & Privacy gates, Scope & Location selection, and atomic installation.
2. **A standalone Control Utility (`rinstaller-agent`)** — installed alongside your app for GitHub Releases incremental delta updates, SHA-256 integrity verification & repair, local snapshot rollback, and clean uninstall.

<div align="center">
  <img src="docs/screenshots/01.%20welcome-screen.png" alt="rInstaller Welcome Screen on Windows 11" width="820" />
  <br />
  <sub>Live Windows 11 run — <a href="https://joshuavarughese.github.io/rInstaller/pages/screenshots.html">View all Installer &amp; Control Utility screenshots →</a></sub>
</div>

---

## Key Features

- **Cross-Language & Declarative**: Package any build directory using a single [`rinstaller.toml`](docs/TOML_REFERENCE.md) manifest.
- **Byte-Range Incremental Updates**: Diffs local SHA-256 checksums against `rinstaller-release.json` and downloads only changed `.rpkg` chunks via parallel HTTP `Range` requests.
- **Dynamic-Link Friendly**: Skips unchanged `.dll` / `.so` / `.dylib` libraries and assets during updates.
- **Cryptographic Integrity & Safe Lifecycle**: Per-file SHA-256 verification, recommended Ed25519 release signing, exact-version repair, backup/restore on cancelled reinstalls, and Zstd-compressed `RINST01` binary install receipts (`install-receipt.rdat`).
- **Native OS Integration**:
  - **Windows**: Explorer `.exe` icons, `.lnk` shortcuts, `PATH` updates, UAC elevation for system-wide installs, and Add/Remove Programs **Uninstall** & **Modify/Repair** hooks.
  - **Linux**: XDG `.desktop` entries with `Repair` and `Uninstall` desktop actions, `Control Utility` menu entry, `~/.local/bin` / `/usr/local/bin` symlinks, `zenity`/`kdialog` folder picker, and Polkit (`pkexec`) elevation.
- **Bold Modular GUI + Silent CLI**: Built with `iced` (`wgpu` / `tiny-skia`) for interactive desktop workflows, plus `--silent` CLI support for automated deployments.

---

## Architecture

| Crate / Component | Role |
|---|---|
| [`rinstaller-core`](crates/rinstaller-core) | Manifest schema, `.rpkg` Zstd chunk container, SFX builder, SHA-256/Ed25519 crypto, diff planner, and encoded `.rdat` receipt |
| [`rinstaller-platform`](crates/rinstaller-platform) | Windows & Linux paths, shortcuts, registry/XDG registration, native folder picker, and UAC/`pkexec` elevation |
| [`rinstaller-ui`](crates/rinstaller-ui) | Bold Modular `iced` GUI separated into **Installer** and **Control Utility** modes + CLI fallback |
| [`rinstaller-stub`](crates/rinstaller-stub) | Self-extracting **Installer** executable (`rinstaller-stub`) & shared runtime library |
| [`rinstaller-control`](crates/rinstaller-control) | Standalone **Control Utility** executable (`rinstaller-control`, packed as `rinstaller-agent`) |
| [`rinstaller-packer`](crates/rinstaller-packer) | Developer CLI (`rpack`) for `init`, `keygen`, and `build` (with pure-Rust Windows PE icon injection) |

---

## Tech Stack

| Layer | Technology |
|---|---|
| **Core Language** | Rust (2024 Edition) |
| **Desktop GUI** | [`iced`](https://iced.rs/) `0.13` (`wgpu` + `tiny-skia` software fallback, SVG & PNG icons) |
| **Compression & Container** | `zstd` (per-file chunked `.rpkg` + `RINST01` `.rdat` receipt) |
| **Cryptography** | `sha2` (SHA-256 verification), `ed25519-dalek` (release manifest signing) |
| **HTTP & Incremental Updates** | `ureq` (parallel HTTP `Range` downloads & HTTPS feedback) |
| **CLI & Serialization** | `clap` v4, `serde`, `serde_json`, `toml`, `semver` |
| **OS Integration** | Windows (`reg`, PowerShell `.lnk`/UAC/FolderBrowserDialog) & Linux (XDG `.desktop`, `zenity`/`kdialog`, `pkexec`) |
| **CI/CD & Docs** | GitHub Actions (`ci.yml`, `release.yml`, `pages.yml`, composite `action.yml`), Google Stitch (UI design) |

---

## Quick Start

### 1. Build the Toolchain

```bash
# Linux / macOS
make build

# Or directly with Cargo (Windows / Linux / macOS)
cargo build --release -p rinstaller-packer
cargo build --release -p rinstaller-stub -p rinstaller-control --features gui
```

### 2. Initialize & Package Your Application

```bash
# Generate rinstaller.toml in your project root
./target/release/rpack init

# (Optional) Generate an Ed25519 signing keypair
./target/release/rpack keygen

# Package using the helper scripts
./scripts/package.sh rinstaller.toml dist-rinstaller          # Linux / macOS
.\scripts\package.cmd -Manifest rinstaller.toml -OutDir dist-rinstaller   # Windows
```

---

## Automated GitHub Releases

Any repository can automatically package and publish `.rpkg`, `-setup(.exe)`, and `rinstaller-release.json` on every `v*` tag using the included [GitHub Action](action.yml):

```yaml
- uses: joshuavarughese/rInstaller@main
  with:
    manifest: rinstaller.toml
    signing-key: ${{ secrets.RINSTALLER_SIGNING_KEY }}
    upload-release: true
```

---

## Documentation

- **[Documentation Site](https://joshuavarughese.github.io/rInstaller/)** — Interactive HTML documentation & [Screenshots Gallery](https://joshuavarughese.github.io/rInstaller/pages/screenshots.html).
- **[Packaging Guide](docs/PACKAGING.md)** — Full walkthrough for local packaging, multi-channel releases, Windows/Linux integration, and CI/CD.
- **[`rinstaller.toml` Reference](docs/TOML_REFERENCE.md)** — Line-by-line documentation of every manifest section (`[app]`, `[package]`, `[install]`, `[updater]`, `[legal]`, `[[highlights]]`, `[uninstall_feedback]`, `[ui]`).
- **[AI Packaging Skill](skills/rinstaller-packaging/SKILL.md)** — Agent skill for integrating rInstaller into existing repositories.

---

## Credits & Tools

- **Planning, Design, Architecture & Review**: Author (Joshua Varughese)
- **Coding & Implementation**: Antigravity + Gemini
- **UI Design**: Google Stitch

---

## Versioning & License

This project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) (`MAJOR.MINOR.PATCH`). Tagging `v*.*.*` triggers [`.github/workflows/release.yml`](.github/workflows/release.yml) to build and publish `rpack`, `rinstaller-stub`, and `rinstaller-control` for Windows and Linux.

Dual-licensed under **[MIT](LICENSE-MIT)** or **[Apache-2.0](LICENSE-APACHE)**. See [`Cargo.toml`](Cargo.toml).
