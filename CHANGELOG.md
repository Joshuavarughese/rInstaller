# Changelog

All notable changes to **rInstaller** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-31
### Added
- Initial Cargo workspace (`rinstaller-core`, `rinstaller-platform`, `rinstaller-ui`, `rinstaller-stub`, `rinstaller-packer`).
- Indexed `.rpkg` per-file `zstd` container and self-extracting binary (SFX) trailer format.
- SHA-256 checksum verification and optional Ed25519 release signing (`rpack keygen`).
- Intelligent file-level incremental updater (`UpdatePlan`) using HTTP `Range` requests on GitHub Releases.
- Cross-platform OS integration for Windows and Linux (`rinstaller-platform`).
- `UiBackend` trait with CLI/`--silent` mode and `iced` (`tiny-skia`) GUI backend.
- `rpack` CLI (`init`, `keygen`, `build`) and `rinstaller-stub` (`install`, `uninstall`, `verify`, `repair`, `check-update`, `update`).
