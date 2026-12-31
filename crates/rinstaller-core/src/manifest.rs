use std::collections::BTreeMap;
use std::path::Path;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};

pub const RELEASE_SCHEMA_VERSION: u32 = 1;
pub const EMBEDDED_MANIFEST_REL_PATH: &str = ".rinstaller/app-manifest.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum InstallScope {
    #[default]
    User,
    Machine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    Binary,
    Library,
    #[default]
    Resource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppManifest {
    pub app: AppInfo,
    pub package: PackageConfig,
    #[serde(default)]
    pub install: InstallConfig,
    #[serde(default)]
    pub updater: Option<UpdaterConfig>,
    #[serde(default)]
    pub ui: UiConfig,
    #[serde(default)]
    pub highlights: Vec<HighlightCard>,
    #[serde(default)]
    pub uninstall_feedback: Option<UninstallFeedbackConfig>,
    #[serde(default)]
    pub legal: Option<LegalConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    pub id: String,
    pub name: String,
    pub version: Version,
    #[serde(default)]
    pub publisher: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default = "default_channel")]
    pub release_channel: String,
    #[serde(default)]
    pub support_url: Option<String>,
}

fn default_channel() -> String {
    "stable".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageConfig {
    pub source_dir: String,
    pub entrypoint: String,
    #[serde(default)]
    pub icon: Option<String>,
    /// Optional `.ico` file for the Windows SFX `-setup.exe` file icon.
    #[serde(default)]
    pub setup_icon: Option<String>,
    /// Relative directories containing shared libraries (.dll / .so) for dynamically linked builds.
    #[serde(default)]
    pub lib_dirs: Vec<String>,
    /// Zstd compression level (1..=22). Defaults to 6.
    #[serde(default)]
    pub compression_level: Option<i32>,
    #[serde(default = "default_build_type")]
    pub build_type: String,
    #[serde(default)]
    pub min_os_version: Option<String>,
    /// Process names to terminate cleanly before update or uninstall.
    #[serde(default)]
    pub process_names: Vec<String>,
}

fn default_build_type() -> String {
    "release".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallConfig {
    #[serde(default)]
    pub default_scope: InstallScope,
    #[serde(default = "default_true")]
    pub add_to_path: bool,
    #[serde(default = "default_true")]
    pub create_desktop_shortcut: bool,
    #[serde(default = "default_true")]
    pub create_menu_shortcut: bool,
    #[serde(default = "default_true")]
    pub preserve_user_data_on_uninstall: bool,
    #[serde(default)]
    pub keep_rollback_snapshot: bool,
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            default_scope: InstallScope::User,
            add_to_path: true,
            create_desktop_shortcut: true,
            create_menu_shortcut: true,
            preserve_user_data_on_uninstall: true,
            keep_rollback_snapshot: false,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdaterConfig {
    pub provider: String,
    pub repo: String,
    #[serde(default)]
    pub include_prereleases: bool,
    /// Configured release channels in `rinstaller.toml` (defaults to `["stable"]`).
    #[serde(default = "default_channels")]
    pub channels: Vec<String>,
    /// Optional hex-encoded Ed25519 verifying public key.
    #[serde(default)]
    pub public_key: Option<String>,
    /// Optional path to a Keep-a-Changelog markdown file parsed at pack time.
    #[serde(default)]
    pub changelog_file: Option<String>,
}

fn default_channels() -> Vec<String> {
    vec!["stable".into()]
}

impl UpdaterConfig {
    /// Returns the normalized, non-empty list of configured release channels.
    pub fn configured_channels(&self) -> Vec<String> {
        let mut out = Vec::new();
        for ch in &self.channels {
            let norm = ch.trim().to_ascii_lowercase();
            if !norm.is_empty() && !out.contains(&norm) {
                out.push(norm);
            }
        }
        if out.is_empty() {
            out.push("stable".into());
        }
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightCard {
    pub category: String,
    #[serde(default)]
    pub badge: Option<String>,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub meta_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallFeedbackConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub reasons: Vec<String>,
    #[serde(default)]
    pub submit_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LegalSection {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LegalConfig {
    #[serde(default)]
    pub require_acceptance: bool,
    #[serde(default)]
    pub terms_file: Option<String>,
    #[serde(default)]
    pub terms_effective_date: Option<String>,
    #[serde(default)]
    pub terms_sections: Vec<LegalSection>,
    #[serde(default)]
    pub terms_sha256: Option<String>,
    #[serde(default)]
    pub privacy_file: Option<String>,
    #[serde(default)]
    pub privacy_updated_date: Option<String>,
    #[serde(default)]
    pub privacy_contact: Option<String>,
    #[serde(default)]
    pub privacy_sections: Vec<LegalSection>,
    #[serde(default)]
    pub privacy_sha256: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub accent_color: Option<String>,
}

/// Validates that `rel` is a safe relative path (no `..`, leading `/`/`\`, drive prefixes, or NUL bytes).
pub fn validate_relative_path(rel: &str) -> Result<()> {
    if rel.is_empty() || rel.contains('\0') {
        return Err(CoreError::Validation(format!(
            "invalid empty or NUL-containing path '{rel}'"
        )));
    }
    if rel.starts_with('/') || rel.starts_with('\\') {
        return Err(CoreError::Validation(format!(
            "absolute path is not allowed: '{rel}'"
        )));
    }
    // Reject Windows drive-letter prefixes (e.g. C:\foo or C:foo) on any OS
    let bytes = rel.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(CoreError::Validation(format!(
            "drive-prefixed path is not allowed: '{rel}'"
        )));
    }
    for segment in rel.split(['/', '\\']) {
        if segment == ".." || segment == "." || segment.is_empty() {
            return Err(CoreError::Validation(format!(
                "unsafe path component in '{rel}'"
            )));
        }
    }
    for comp in Path::new(rel).components() {
        match comp {
            std::path::Component::Normal(_) => {}
            _ => {
                return Err(CoreError::Validation(format!(
                    "unsafe path component in '{rel}'"
                )));
            }
        }
    }
    Ok(())
}

impl AppManifest {
    pub fn from_toml_str(input: &str) -> Result<Self> {
        let manifest: Self = toml::from_str(input)?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::from_toml_str(&content)
    }

    pub fn validate(&self) -> Result<()> {
        if self.app.id.trim().is_empty() {
            return Err(CoreError::Validation("app.id cannot be empty".into()));
        }
        if self.app.name.trim().is_empty() {
            return Err(CoreError::Validation("app.name cannot be empty".into()));
        }
        if self.package.source_dir.trim().is_empty() {
            return Err(CoreError::Validation(
                "package.source_dir cannot be empty".into(),
            ));
        }
        if self.package.entrypoint.trim().is_empty() {
            return Err(CoreError::Validation(
                "package.entrypoint cannot be empty".into(),
            ));
        }
        validate_relative_path(&self.package.entrypoint)?;
        for lib_dir in &self.package.lib_dirs {
            let trimmed = lib_dir.trim_end_matches('/');
            if trimmed.is_empty() {
                return Err(CoreError::Validation(
                    "package.lib_dirs cannot contain empty entries".into(),
                ));
            }
            validate_relative_path(trimmed)?;
        }
        if let Some(updater) = &self.updater
            && updater.provider != "github"
        {
            return Err(CoreError::Validation(format!(
                "unsupported updater provider '{}'; v1 supports 'github'",
                updater.provider
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    /// Forward-slash normalized relative path within the package.
    pub path: String,
    /// Hex-encoded SHA-256 of the uncompressed file contents.
    pub sha256: String,
    /// Uncompressed file size in bytes.
    pub size: u64,
    /// Compressed chunk size in bytes inside the `.rpkg` container.
    pub compressed_size: u64,
    /// Byte offset of the compressed chunk from the start of the `.rpkg` file.
    pub offset: u64,
    /// Whether the file should have executable permissions on POSIX platforms.
    pub executable: bool,
    /// Component classification (binary, library, resource).
    #[serde(default)]
    pub kind: FileKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseNoteItem {
    pub category: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetRelease {
    pub bundle_asset: String,
    pub bundle_sha256: String,
    pub bundle_size: u64,
    #[serde(default)]
    pub total_uncompressed_bytes: u64,
    #[serde(default)]
    pub file_count: usize,
    #[serde(default)]
    pub setup_asset: Option<String>,
    #[serde(default)]
    pub setup_sha256: Option<String>,
    pub entrypoint: String,
    #[serde(default)]
    pub lib_dirs: Vec<String>,
    #[serde(default)]
    pub rinstaller_version: String,
    #[serde(default)]
    pub built_at: u64,
    pub files: Vec<FileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseManifest {
    pub schema_version: u32,
    pub app_id: String,
    pub app_name: String,
    pub version: Version,
    pub published_at: u64,
    #[serde(default)]
    pub release_notes: Vec<ReleaseNoteItem>,
    #[serde(default)]
    pub public_key_fingerprint: Option<String>,
    pub targets: BTreeMap<String, TargetRelease>,
    /// Optional hex-encoded Ed25519 signature over canonical JSON with `signature: None`.
    #[serde(default)]
    pub signature: Option<String>,
}

impl ReleaseManifest {
    pub fn canonical_signing_bytes(&self) -> Result<Vec<u8>> {
        let mut unsigned = self.clone();
        unsigned.signature = None;
        Ok(serde_json::to_vec(&unsigned)?)
    }
}

/// Parses a Keep-a-Changelog style markdown file for entries under `## [version]`.
pub fn parse_changelog_for_version(markdown: &str, version: &Version) -> Vec<ReleaseNoteItem> {
    let target_header = format!("[{version}]");
    let mut in_version = false;
    let mut current_category = "General".to_string();
    let mut items = Vec::new();

    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") {
            if in_version {
                break;
            }
            if trimmed.contains(&target_header) {
                in_version = true;
            }
            continue;
        }
        if !in_version {
            continue;
        }
        if let Some(cat) = trimmed.strip_prefix("### ") {
            current_category = cat.trim().to_string();
        } else if let Some(bullet) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            let summary = bullet.trim();
            if !summary.is_empty() {
                items.push(ReleaseNoteItem {
                    category: current_category.clone(),
                    summary: summary.to_string(),
                });
            }
        }
    }
    items
}

/// Parses a markdown legal document (Terms & Conditions / Privacy Policy) into structured sections
/// split by `#` / `##` / `###` headings.
pub fn parse_legal_markdown(markdown: &str) -> Vec<LegalSection> {
    let mut sections = Vec::new();
    let mut current_title: Option<String> = None;
    let mut current_body = Vec::new();

    for line in markdown.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed
            .strip_prefix("### ")
            .or_else(|| trimmed.strip_prefix("## "))
            .or_else(|| trimmed.strip_prefix("# "))
        {
            if let Some(title) = current_title.take() {
                let body = current_body.join("\n").trim().to_string();
                if !body.is_empty() {
                    sections.push(LegalSection { title, body });
                }
                current_body.clear();
            }
            current_title = Some(heading.trim().to_string());
        } else if current_title.is_some() {
            current_body.push(line);
        }
    }

    if let Some(title) = current_title {
        let body = current_body.join("\n").trim().to_string();
        if !body.is_empty() {
            sections.push(LegalSection { title, body });
        }
    }

    sections
}
