# Packaging an Application with rInstaller

This guide explains how to package any application (Rust, C/C++, Go, Python, Node.js, Qt, etc.) into a self-extracting **GUI/CLI Installer**, a standalone **Control Utility**, and **GitHub Releases incremental delta updates** using `rpack`.

---

## 1. Quick Automation (`Makefile` & Scripts)

Instead of running the build and `rpack` commands manually, you can use the included `Makefile` or scripts:

- **Make** (Linux / macOS / MSYS2):
  ```bash
  make build
  make package MANIFEST=/path/to/rinstaller.toml OUT_DIR=/path/to/dist-rinstaller
  ```
- **Bash** (Linux / macOS):
  ```bash
  ./scripts/package.sh /path/to/rinstaller.toml /path/to/dist-rinstaller
  ```
- **Windows (CMD or PowerShell)**:
  ```bat
  .\scripts\package.cmd -Manifest C:\path\to\rinstaller.toml -OutDir C:\path\to\dist-rinstaller
  ```
  Or directly via PowerShell (bypasses `Restricted` execution policy):
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\package.ps1 -Manifest C:\path\to\rinstaller.toml -OutDir C:\path\to\dist-rinstaller
  ```

---

## 2. Build the rInstaller Binaries manually

From the `rInstaller` workspace root:

```bash
# Build the packager CLI
cargo build --release -p rinstaller-packer

# Build the Installer stub and Control Utility with the Bold Modular GUI
cargo build --release -p rinstaller-stub -p rinstaller-control --features gui
```

This produces:
- `target/release/rpack` (or `rpack.exe` on Windows)
- `target/release/rinstaller-stub` (Installer runtime)
- `target/release/rinstaller-control` (Control Utility runtime, packed into the app root as `rinstaller-agent`)

---

## 2. Prepare Your Application Directory

Place all runtime files your application needs inside a single staging directory (for example, `./dist`):

```text
dist/
├── myapp              # Main executable (or myapp.exe on Windows)
├── lib/               # Shared libraries (.so / .dll) for dynamic linking
│   └── libcore.so
└── assets/
    └── icon.png       # Optional app icon (PNG or SVG)
```

> **Tip for incremental updates:** Keep shared libraries in `lib_dirs` (e.g., `lib/`) and compile with dynamic linking where practical. During updates, `rinstaller-control` skips unchanged `.dll`/`.so` and asset chunks and downloads only modified byte ranges from `.rpkg`.

---

## 3. Create & Configure `rinstaller.toml`

Generate a starter manifest in your project root:

```bash
rpack init
```

Edit `rinstaller.toml` to match your application (for a line-by-line explanation of every section and field, see [docs/TOML_REFERENCE.md](TOML_REFERENCE.md)):

```toml
[app]
id = "com.example.myapp"
name = "MyApp"
version = "1.0.0"
publisher = "Example Dev"
description = "Cross-language application packaged with rInstaller"
license = "MIT"
homepage = "https://github.com/owner/repo"
release_channel = "stable"

[package]
source_dir = "./dist"
entrypoint = "myapp"                # Relative path inside source_dir
icon = "assets/icon.png"            # Optional in-app UI & shortcut icon (PNG/SVG); defaults to assets/rInstaller_Logo.png
setup_icon = "assets/setup.ico"     # Optional Windows -setup.exe file icon (.ico); defaults to assets/rInstaller_Logo.ico
lib_dirs = ["lib"]                  # Shared library directories for delta classification
compression_level = 6               # Zstd compression level (1..=22)

[install]
default_scope = "user"              # "user" or "machine"
add_to_path = true
create_desktop_shortcut = true
create_menu_shortcut = true
preserve_user_data_on_uninstall = true
keep_rollback_snapshot = true

[updater]
provider = "github"
repo = "owner/repo"
# Only channels listed here appear in the Control Utility UI.
# If omitted, only "stable" is enabled.
channels = ["stable", "beta"]
include_prereleases = false
# public_key = "<hex-ed25519-public-key>"
changelog_file = "CHANGELOG.md"

[legal]
require_acceptance = true
terms_file = "TERMS.md"
terms_effective_date = "Effective January 1, 2027"
privacy_file = "PRIVACY.md"
privacy_updated_date = "Last Updated January 1, 2027"
privacy_contact = "privacy@example.com"

[[highlights]]
category = "Performance"
badge = "Fast"
title = "Incremental Delta Updates"
description = "Only changed binary chunks are downloaded over HTTP Range requests."
meta_tag = "Updater"

[uninstall_feedback]
enabled = true
reasons = [
  "Switching to another tool",
  "Performance or stability",
  "Disk or memory usage",
  "Temporary or test install",
]
```

### Markdown Formats for `CHANGELOG.md`, `TERMS.md`, and `PRIVACY.md`
- **`CHANGELOG.md`**: Uses Keep-a-Changelog headings (`## [1.0.0]`, `### Perf` / `### Security` / `### Fix` with `- bullet` items). `rpack` extracts the notes for `[app].version` automatically.
- **`TERMS.md` / `PRIVACY.md`**: Uses `## Section Title` headings followed by body paragraphs. `rpack` hashes them with SHA-256 and embeds the sections into the installer.

---

## 4. (Optional) Generate Ed25519 Signing Keys

To cryptographically sign `rinstaller-release.json` for update verification:

```bash
rpack keygen
```

- Put the printed **public key** in `[updater].public_key` inside `rinstaller.toml`.
- Keep the **private key** secret (for example, in `RINSTALLER_SIGNING_KEY` in CI).

---

## 5. Build the Package & SFX Installer

Run `rpack build`:

```bash
rpack build \
  --manifest rinstaller.toml \
  --target x86_64-unknown-linux-gnu \
  --stub target/release/rinstaller-stub \
  --control target/release/rinstaller-control \
  --out-dir dist-rinstaller
```

> If `--control` is omitted, `rpack` automatically looks for `rinstaller-control` (or `rinstaller-control.exe` for Windows targets) next to `--stub` or `rpack`. Both short `<arch>-<os>` keys (e.g. `x86_64-linux`, `x86_64-windows`) and full Rust target triples (e.g. `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`) are resolved by the updater and repair engine.

### Generated Output (`dist-rinstaller/`)
1. **`MyApp-1.0.0-<target>.rpkg`** — Indexed, Zstd-compressed, SHA-256-verified archive containing your app files, `rinstaller-agent` (the Control Utility executable), and the embedded manifest.
2. **`MyApp-1.0.0-<target>-setup` (`.exe` on Windows)** — Self-extracting Installer executable. Clicking it launches the **Installer** workflow (`Welcome` → `Terms` → `Privacy` → `Install Setup` → `Install Progress` → `Install Complete`).
3. **`rinstaller-release.json`** — Signed release metadata used by the Control Utility for incremental GitHub Releases updates.

---

## 6. Publish to GitHub Releases

Upload all generated files in `dist-rinstaller/` to a GitHub Release tagged `v1.0.0`:
- `rinstaller-release.json`
- `MyApp-1.0.0-<target>.rpkg`
- `MyApp-1.0.0-<target>-setup` (or `.exe`)

### Multi-Channel Releases
- **`stable`**: Fetched from `releases/latest/download/rinstaller-release.json`.
- **Additional configured channels** (e.g. `beta`, `nightly`): Fetched from `releases/download/<channel>-latest/rinstaller-release.json` (or the latest GitHub release whose tag contains the channel name).

---

## 7. Installed Layout & Control Utility

After installation, the app root directory contains:

```text
<install_dir>/
├── myapp (or myapp.exe)
├── rinstaller-agent (or rinstaller-agent.exe)   # Standalone Control Utility
└── .rinstaller/
    ├── install-receipt.rdat                     # Encoded, integrity-verified receipt
    └── icon.png                                 # Fallback icon if package.icon is omitted
```

- **Windows Settings (Apps & Features)**:
  - **Uninstall** invokes `rinstaller-agent.exe --open-uninstall`.
  - **Modify / Repair** invokes `rinstaller-agent.exe --tab integrity`.
  - **Quiet Uninstall** invokes `rinstaller-agent.exe --silent uninstall`.
- **Linux Desktop Integration (XDG `.desktop`)**:
  - Creates `<app_id>.desktop` with `[Desktop Action Repair]` (`rinstaller-agent --tab integrity`) and `[Desktop Action Uninstall]` (`rinstaller-agent --open-uninstall`).
  - Creates `<app_id>-control.desktop` (`<AppName> Control Utility`) in the application menu (`~/.local/share/applications` or `/usr/share/applications`).
  - Uses `package.icon` or falls back to `.rinstaller/icon.png` (`assets/rInstaller_Logo.png`) for both `.desktop` entries and the runtime GUI window/taskbar icon.
- **Headless / Silent CLI**:
  - Installer: `<setup> --silent --accept-terms install [--system]`
  - Control Utility: `rinstaller-agent [--silent] <verify|repair|check-update|update|rollback|uninstall>`
---

## 8. Automatic Packaging in Other GitHub Repositories

Any other GitHub repository can automatically package and publish its releases using the **rInstaller GitHub Action** (`action.yml` in this repo).

Add a workflow file `.github/workflows/release.yml` in your application's repository:

```yaml
name: Release

on:
  push:
    tags:
      - 'v*'

permissions:
  contents: write

jobs:
  package:
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4

      # 1. Build your app into source_dir (e.g. ./dist) using any language/toolchain
      - name: Build my app
        run: ./build-my-app.sh

      # 2. Package & upload .rpkg, -setup(.exe), and rinstaller-release.json automatically
      - uses: joshuavarughese/rInstaller@main
        with:
          manifest: rinstaller.toml
          signing-key: ${{ secrets.RINSTALLER_SIGNING_KEY }}
          upload-release: true
```

The action automatically:
1. Downloads prebuilt `rpack`, `rinstaller-stub`, and `rinstaller-control` binaries for the runner OS (`ubuntu-latest` / `windows-latest`), or builds from source if needed.
2. Runs `rpack build` to generate `.rpkg`, `-setup(.exe)`, and signed `rinstaller-release.json`.
3. Uploads all generated assets to the GitHub Release for that tag (`v*`).
