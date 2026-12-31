# `rinstaller.toml` Configuration Reference

Complete, line-by-line reference for every section and field in `rinstaller.toml`, matching the `AppManifest` schema in `crates/rinstaller-core/src/manifest.rs`.

---

## 1. `[app]` — Application Identity & Metadata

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
support_url = "https://github.com/owner/repo/issues"
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `id` | `string` | **Yes** | — | Unique reverse-DNS application identifier (e.g. `com.example.myapp`). Used for install directories on Linux (`~/.local/share/rinstaller/<id>` or `/opt/<id>`), `.desktop` filenames, and Windows Uninstall Registry key (`HKCU\...\Uninstall\<id>`). |
| `name` | `string` | **Yes** | — | Human-readable application name shown across Installer & Control Utility headers, Windows `DisplayName`, Start Menu/Desktop shortcuts, and install folder on Windows (`%LOCALAPPDATA%\Programs\<name>`). |
| `version` | `string` (SemVer) | **Yes** | — | Semantic version (`MAJOR.MINOR.PATCH`, e.g. `1.0.0` or `1.2.0-rc.1`). Used by the updater to detect newer GitHub releases and match `CHANGELOG.md` headings. |
| `publisher` | `string` | No | `None` | Author or organization name displayed in the Welcome screen, Package Details, Current Installation, and Windows Add/Remove Programs (`Publisher`). |
| `description` | `string` | No | `None` | Short summary of your application shown in metadata cards. |
| `license` | `string` | No | `None` | SPDX or license name (e.g. `MIT`, `Apache-2.0`, `Proprietary`) shown in Package Details and Current Installation. |
| `homepage` | `string` | No | `None` | Project or product URL. Displayed on the Install Success footer if `[updater].repo` is not set, and persisted in the install receipt. |
| `release_channel` | `string` | No | `"stable"` | Default release channel for this build (e.g. `"stable"`, `"beta"`, `"nightly"`). Persisted to `install-receipt.rdat`. |
| `support_url` | `string` | No | `None` | Optional fallback support/issues URL used if `homepage` is omitted. |

---

## 2. `[package]` — Payload, Entrypoint, Icons & Libraries

```toml
[package]
source_dir = "./dist"
entrypoint = "myapp"
icon = "assets/icon.png"
setup_icon = "assets/setup.ico"
lib_dirs = ["lib"]
compression_level = 6
build_type = "release"
min_os_version = "Windows 10 / Linux x86_64"
process_names = ["myapp", "myapp-worker"]
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `source_dir` | `string` | **Yes** | — | Directory containing all compiled binaries, shared libraries, and assets to pack (resolved relative to `rinstaller.toml`). Every file inside `source_dir` is archived into `.rpkg` preserving its relative path. |
| `entrypoint` | `string` | **Yes** | — | Main executable path **relative to `source_dir`** (e.g. `"myapp"` or `"bin/myapp.exe"`). Launched by shortcuts, `PATH` symlinks, and the **Launch App** button. |
| `icon` | `string` | No | `None` | Path to a PNG or SVG icon **relative to `source_dir`**. Rendered inside the Installer/Control Utility GUI, used for Linux `.desktop` (`Icon=`), Windows `.lnk` shortcuts, and Windows `DisplayIcon`. If omitted, rInstaller embeds `assets/rInstaller_Logo.png`. |
| `setup_icon` | `string` | No | `None` | Path to a Windows `.ico` file **relative to `rinstaller.toml`**. Injected by `rpack build` as the Windows Explorer PE icon on `<App>-<ver>-<target>-setup.exe`. If omitted, defaults to `assets/rInstaller_Logo.ico`. |
| `lib_dirs` | `string[]` | No | `[]` | Subdirectories inside `source_dir` containing shared libraries (e.g. `["lib"]`). Note: `.dll`, `.so`, and `.dylib` files in the root are automatically classified as `Library` even when `lib_dirs = []`. Do **not** set `lib_dirs = [""]`. |
| `compression_level` | `i32` | No | `6` | Zstd compression level (`1` = fastest, `22` = maximum compression). Each file is compressed as an independent chunk to support HTTP `Range` delta downloads. |
| `build_type` | `string` | No | `"release"` | Informational build flavor label (e.g. `"release"`, `"debug"`). |
| `min_os_version` | `string` | No | `None` | Optional minimum OS requirement string displayed in System Requirements. |
| `process_names` | `string[]` | No | `[]` | Executable/process names associated with the application that should be closed before updating or uninstalling. |

---

## 3. `[install]` — Scope, Shortcuts, PATH & Rollback Behavior

```toml
[install]
default_scope = "user"
add_to_path = true
create_desktop_shortcut = true
create_menu_shortcut = true
preserve_user_data_on_uninstall = true
keep_rollback_snapshot = true
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `default_scope` | `"user"` \| `"machine"` | No | `"user"` | Default installation scope shown in **Install Setup**: `"user"` (no elevation required) or `"machine"` (system-wide: `C:\Program Files\<name>` on Windows, `/opt/<id>` on Linux; triggers UAC/`pkexec`). |
| `add_to_path` | `bool` | No | `true` | Default checkbox state for adding the executable's directory to user/system `PATH` (Windows) or symlinking into `~/.local/bin` / `/usr/local/bin` (Linux). |
| `create_desktop_shortcut` | `bool` | No | `true` | Default checkbox state for creating a Desktop shortcut (`.lnk` on Windows, `.desktop` on Linux). |
| `create_menu_shortcut` | `bool` | No | `true` | Default checkbox state for creating Start Menu (`.lnk`) or XDG Application Menu (`.desktop` + `-control.desktop`) entries. |
| `preserve_user_data_on_uninstall` | `bool` | No | `true` | Whether user config/data directories outside the install root are preserved during uninstall. |
| `keep_rollback_snapshot` | `bool` | No | `false` | Whether local rollback snapshots should be retained across incremental updates. |

---

## 4. `[updater]` — GitHub Releases, Channels & Signing

```toml
[updater]
provider = "github"
repo = "owner/repo"
channels = ["stable", "beta"]
include_prereleases = false
public_key = "<hex-ed25519-public-key>"
changelog_file = "CHANGELOG.md"
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `provider` | `string` | **Yes** | — | Update provider. Must be `"github"` in v1. |
| `repo` | `string` | **Yes** | — | GitHub repository in `"owner/repo"` format. Used to fetch `rinstaller-release.json` and `.rpkg` byte ranges, and displayed as `github.com/<owner>/<repo>`. |
| `channels` | `string[]` | No | `["stable"]` | List of release channels exposed in the **Control Utility → Updates** page and sidebar channel switcher. If omitted, only `"stable"` is enabled and other channels are hidden/disabled. |
| `include_prereleases` | `bool` | No | `false` | Whether pre-release GitHub tags are considered when resolving updates. |
| `public_key` | `string` | No | `None` | Hex-encoded Ed25519 verifying public key (generated by `rpack keygen`). When set, the updater refuses any `rinstaller-release.json` without a valid Ed25519 signature, and its short fingerprint (`ed25519:xxxx…yyyy`) is shown in the UI security badge. |
| `changelog_file` | `string` | No | `None` | Path to a Keep-a-Changelog Markdown file **relative to `rinstaller.toml`**. At pack time, `rpack build` parses the section matching `[app].version` into `release_notes` inside `rinstaller-release.json`. |

---

## 5. `[legal]` — Terms & Conditions and Privacy Policy Gates

```toml
[legal]
require_acceptance = true
terms_file = "TERMS.md"
terms_effective_date = "Effective January 1, 2027"
privacy_file = "PRIVACY.md"
privacy_updated_date = "Last Updated January 1, 2027"
privacy_contact = "privacy@example.com"
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `require_acceptance` | `bool` | No | `false` | When `true`, the Installer wizard enforces **Welcome → Terms & Conditions → Privacy Policy → Install Setup** before installation can begin (and CLI installs require `--accept-terms`). |
| `terms_file` | `string` | No | `None` | Path to Terms & Conditions Markdown file **relative to `rinstaller.toml`**. Parsed by `## Section Title` headings at pack time and SHA-256 hashed into `install-receipt.rdat`. |
| `terms_effective_date` | `string` | No | `None` | Subtitle pill shown on the Terms & Conditions screen (e.g. `"Effective December 31, 2026"`). |
| `terms_sections` | `{ title, body }[]` | No | `[]` | Optional inline array of `{ title = "...", body = "..." }` objects if you prefer writing sections directly in TOML instead of `terms_file`. |
| `privacy_file` | `string` | No | `None` | Path to Privacy Policy Markdown file **relative to `rinstaller.toml`**. Parsed by `## Section Title` headings and SHA-256 hashed into `install-receipt.rdat`. |
| `privacy_updated_date` | `string` | No | `None` | Subtitle pill shown on the Privacy Policy screen. |
| `privacy_contact` | `string` | No | `None` | Contact email/URL displayed on the Privacy Policy screen (e.g. `"privacy@example.com"`). |
| `privacy_sections` | `{ title, body }[]` | No | `[]` | Optional inline array of `{ title = "...", body = "..." }` objects if you prefer not to use `privacy_file`. |

---

## 6. `[[highlights]]` — Feature Carousel Cards

`[[highlights]]` is a TOML **array of tables** (you can repeat `[[highlights]]` as many times as you like). These cards populate the interactive **Feature Carousel** on the **Welcome**, **Install Progress**, and **Update Progress** screens so users see your app's key features while installing or updating.

```toml
[[highlights]]
category = "Performance"
badge = "18% Faster"
title = "Cold-Start Worker Launch"
description = "Pre-indexed workspace cache cuts startup memory and opens projects immediately."
meta_tag = "Core"

[[highlights]]
category = "Security"
badge = "Verified"
title = "Zero-Telemetry Local Storage"
description = "All project receipts and checksums stay encrypted on your local machine."
meta_tag = "Privacy"
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `category` | `string` | **Yes** | — | Top-left category label on the carousel card (e.g. `"Performance"`, `"Security"`, `"Workflow"`). |
| `badge` | `string` | No | `None` | Optional pill badge in the top-right of the card (e.g. `"New"`, `"18% Faster"`, `"Verified"`). |
| `title` | `string` | **Yes** | — | Bold display heading of the highlight card. |
| `description` | `string` | **Yes** | — | 1–2 sentence body copy explaining the feature or improvement. |
| `meta_tag` | `string` | No | `None` | Optional footer tag on the card (e.g. `"Core"`, `"Updater"`, `"v1.2"`). |

---

## 7. `[uninstall_feedback]` — Uninstall Survey Options

Controls the optional feedback reason pills shown in the **Confirm Uninstall** dialog in the Control Utility.

```toml
[uninstall_feedback]
enabled = true
reasons = [
  "Switching to another tool",
  "Performance or stability",
  "Disk or memory usage",
  "Temporary or test install",
]
# submit_url = "https://example.com/feedback"
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `enabled` | `bool` | No | `false` | Enables feedback collection in the Uninstall dialog and `submit_url` submission. Set to `false` (or omit `[uninstall_feedback]`) to turn off feedback completely. |
| `reasons` | `string[]` | No | `[]` | List of selectable reason chips shown in the Uninstall modal. If empty, rInstaller provides 4 built-in default reasons. |
| `submit_url` | `string` | No | `None` | Optional **HTTPS-only** webhook/form endpoint for best-effort uninstall feedback (3s timeout, no PII). Sends JSON (`app_id`, `app_name`, `version`, `os`, `arch`, `reason`, `note`) to any webhook/form platform, or form-encoded `POST` to Google Forms `/formResponse` (supports `{reason}`, `{note}`, `{version}`, `{os}` query placeholders for `entry.<id>` fields). |

---

## 8. `[ui]` — UI Theme Metadata

```toml
[ui]
theme = "dark"
# accent_color = "#F4C430"
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `theme` | `string` | No | `None` | Optional theme hint (Bold Modular uses `"dark"`). |
| `accent_color` | `string` | No | `None` | Optional hex accent color metadata. |
