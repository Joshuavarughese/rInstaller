---
name: rinstaller-packaging
description: Package any cross-language application (Rust, C/C++, Go, Python, Node.js, Qt) with rInstaller to produce a self-extracting GUI/CLI installer, standalone Control Utility, and GitHub Releases incremental delta updates. Use when a user asks to package, ship, distribute, or add an installer/updater/uninstaller to their application using rInstaller.
---

# rInstaller Application Packaging Skill

Follow this workflow when integrating **rInstaller** into a target application repository.

## 1. Prerequisites & Toolchain Build
Verify or build the three rInstaller release binaries from the `rInstaller` repository root:

```bash
make build
```

This produces:
- `target/release/rpack` (`rpack.exe` on Windows) — Packager CLI
- `target/release/rinstaller-stub` — Self-extracting GUI/CLI Installer
- `target/release/rinstaller-control` — Standalone Control Utility (packed into the installed app root as `rinstaller-agent`)

For headless-only environments without GUI dependencies, run `make build-cli`.

## 2. Inspect the Target Application Layout
Before writing `rinstaller.toml`, determine:
1. **Build output directory** (`source_dir`, e.g. `./dist`, `./target/release`, `./build/bin`).
2. **Main executable** (`entrypoint`, relative to `source_dir`, e.g. `myapp` or `bin/myapp.exe`).
3. **Shared libraries** (`lib_dirs`, e.g. `["lib"]`) so dynamic-link `.dll` / `.so` files are classified as `library` and skipped during incremental updates when unchanged.
4. **Optional app & installer icons**:
   - `package.icon` (PNG or SVG relative to `source_dir`): Used in the in-app UI, desktop/Start Menu shortcuts, and Windows Add/Remove Programs. Defaults to `assets/rInstaller_Logo.png` if omitted.
   - `package.setup_icon` (`.ico` relative to `rinstaller.toml`, or `--icon <path.ico>` to `rpack build`): Sets the Windows `-setup.exe` file icon in Windows Explorer. Defaults to `assets/rInstaller_Logo.ico` if omitted.
5. **App metadata**: `id` (reverse-DNS, e.g. `com.example.myapp`), `name`, `version` (SemVer), `publisher`, `license`, `homepage`.
6. **GitHub Releases repository** (`updater.repo`, e.g. `owner/repo`) and desired `updater.channels` (defaults to `["stable"]` if omitted; only configured channels are shown in the Control Utility UI).

## 3. Generate & Configure `rinstaller.toml`
Run `rpack init` in the target app's root (or write `rinstaller.toml` directly):

```toml
[app]
id = "com.example.myapp"
name = "MyApp"
version = "1.0.0"
publisher = "Example Dev"
description = "Application packaged with rInstaller"
license = "MIT"
homepage = "https://github.com/owner/repo"
release_channel = "stable"

[package]
source_dir = "./dist"
entrypoint = "myapp"
# icon = "assets/icon.png"
lib_dirs = ["lib"]
compression_level = 6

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
channels = ["stable"]               # Add "beta", "nightly", etc. only if publishing those channels
# public_key = "<hex-ed25519-public-key>"
# changelog_file = "CHANGELOG.md"

# Optional legal gates:
# [legal]
# require_acceptance = true
# terms_file = "TERMS.md"
# terms_effective_date = "Effective 2027-01-01"
# privacy_file = "PRIVACY.md"
# privacy_updated_date = "Last Updated 2027-01-01"
# privacy_contact = "privacy@example.com"
```

### Rules & Gotchas
- **Do not hardcode unused channels**: If the user only publishes stable releases, omit `channels` or set `channels = ["stable"]`.
- **Keep `source_dir` clean**: Every file inside `source_dir` is packaged into `.rpkg`; do not put temporary build artifacts or `dist-rinstaller/` inside `source_dir`.
- **Legal & Changelog Markdown**: Use `## Section Title` headings in `TERMS.md` / `PRIVACY.md`, and Keep-a-Changelog `## [<version>]` headings in `CHANGELOG.md`.

## 4. (Optional) Configure Ed25519 Release Signing
If the user wants signed updates:
1. Run `./target/release/rpack keygen`.
2. Place the **public key** in `[updater].public_key` in `rinstaller.toml`.
3. Pass the **private key** via `RINSTALLER_SIGNING_KEY` env var or `--signing-key` during packaging (never commit private keys to git).

## 5. Package the Application
Run the packaging script or `Makefile` from the `rInstaller` directory (or invoke `rpack build` directly):

- **Linux / macOS**:
  ```bash
  ./scripts/package.sh /path/to/rinstaller.toml /path/to/dist-rinstaller
  ```
- **Windows (CMD / PowerShell)**:
  ```bat
  .\scripts\package.cmd -Manifest C:\path\to\rinstaller.toml -OutDir C:\path\to\dist-rinstaller
  ```
  *(Or `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\package.ps1 ...`)*
- **Make**:
  ```bash
  make package MANIFEST=/path/to/rinstaller.toml OUT_DIR=/path/to/dist-rinstaller
  ```

Verify that `dist-rinstaller/` contains:
1. `<App>-<version>-<target>.rpkg`
2. `<App>-<version>-<target>-setup` (or `.exe` on Windows)
3. `rinstaller-release.json`

## 6. Release & End-User Verification
- **GitHub Releases**: Upload `rinstaller-release.json`, the `.rpkg` bundle, and the `-setup` executable to the GitHub Release tag `v<version>`.
- **Installed layout**: Installing places the app files, `rinstaller-agent(.exe)` (the Control Utility), `.rinstaller/install-receipt.rdat` (encoded, integrity-checked receipt), and `.rinstaller/icon.png` (fallback icon if `package.icon` is omitted) in the chosen install root.
- **Windows Settings**: Apps & Features **Uninstall** launches `rinstaller-agent.exe --open-uninstall` and **Modify/Repair** launches `rinstaller-agent.exe --tab integrity`.
- **Linux Desktop (XDG)**: Creates `<app_id>.desktop` (with `Repair` and `Uninstall` desktop actions) plus `<app_id>-control.desktop` in the applications menu, using `package.icon` or `.rinstaller/icon.png` (and sets the GUI window/taskbar icon at runtime).
