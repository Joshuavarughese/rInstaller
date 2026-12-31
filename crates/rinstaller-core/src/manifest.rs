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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageConfig {
    pub source_dir: String,
    pub entrypoint: String,
    #[serde(default)]
    pub icon: Option<String>,
    /// Relative directories containing shared libraries (.dll / .so) for dynamically linked builds.
    #[serde(default)]
    pub lib_dirs: Vec<String>,
    /// Zstd compression level (1..=22). Defaults to 6.
    #[serde(default)]
    pub compression_level: Option<i32>,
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
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            default_scope: InstallScope::User,
            add_to_path: true,
            create_desktop_shortcut: true,
            create_menu_shortcut: true,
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
    /// Optional hex-encoded Ed25519 verifying public key.
    #[serde(default)]
    pub public_key: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub accent_color: Option<String>,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetRelease {
    pub bundle_asset: String,
    pub bundle_sha256: String,
    pub bundle_size: u64,
    #[serde(default)]
    pub setup_asset: Option<String>,
    #[serde(default)]
    pub setup_sha256: Option<String>,
    pub entrypoint: String,
    #[serde(default)]
    pub lib_dirs: Vec<String>,
    pub files: Vec<FileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseManifest {
    pub schema_version: u32,
    pub app_id: String,
    pub app_name: String,
    pub version: Version,
    pub published_at: u64,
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
