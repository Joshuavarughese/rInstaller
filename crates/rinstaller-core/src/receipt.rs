use std::path::Path;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::manifest::{FileKind, HighlightCard, InstallScope, UpdaterConfig};

pub const RECEIPT_SCHEMA_VERSION: u32 = 1;
pub const RECEIPT_FILENAME: &str = "install-receipt.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledFile {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    pub executable: bool,
    #[serde(default)]
    pub kind: FileKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackSnapshot {
    pub version: Version,
    pub created_at: u64,
    pub size_bytes: u64,
    pub backup_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallReceipt {
    pub schema_version: u32,
    pub app_id: String,
    pub app_name: String,
    pub version: Version,
    #[serde(default)]
    pub publisher: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub bundle_size_bytes: Option<u64>,
    pub scope: InstallScope,
    pub install_dir: String,
    pub entrypoint: String,
    pub installed_at: u64,
    #[serde(default = "default_channel")]
    pub channel: String,
    #[serde(default)]
    pub last_verified_at: Option<u64>,
    #[serde(default)]
    pub last_verify_ok: Option<bool>,
    #[serde(default)]
    pub rollback: Option<RollbackSnapshot>,
    #[serde(default)]
    pub legal_accepted_at: Option<u64>,
    #[serde(default)]
    pub terms_sha256: Option<String>,
    #[serde(default)]
    pub privacy_sha256: Option<String>,
    pub files: Vec<InstalledFile>,
    #[serde(default)]
    pub shortcuts: Vec<String>,
    #[serde(default)]
    pub symlinks: Vec<String>,
    #[serde(default)]
    pub registry_keys: Vec<String>,
    #[serde(default)]
    pub path_entries: Vec<String>,
    #[serde(default)]
    pub updater: Option<UpdaterConfig>,
    #[serde(default)]
    pub highlights: Vec<HighlightCard>,
    #[serde(default)]
    pub feedback_reasons: Vec<String>,
}

fn default_channel() -> String {
    "stable".into()
}

impl InstallReceipt {
    pub fn load(path: &Path) -> Result<Self> {
        let data = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&data)?)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}
