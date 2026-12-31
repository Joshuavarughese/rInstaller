use std::path::Path;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::manifest::{InstallScope, UpdaterConfig};

pub const RECEIPT_SCHEMA_VERSION: u32 = 1;
pub const RECEIPT_FILENAME: &str = "install-receipt.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledFile {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    pub executable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallReceipt {
    pub schema_version: u32,
    pub app_id: String,
    pub app_name: String,
    pub version: Version,
    pub scope: InstallScope,
    pub install_dir: String,
    pub entrypoint: String,
    pub installed_at: u64,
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
