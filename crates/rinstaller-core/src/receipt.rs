use std::path::Path;

use rand_core::{OsRng, RngCore};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{CoreError, Result};
use crate::manifest::{FileKind, HighlightCard, InstallScope, UpdaterConfig};

pub const RECEIPT_SCHEMA_VERSION: u32 = 1;
pub const RECEIPT_FILENAME: &str = "install-receipt.rdat";

const RECEIPT_MAGIC: &[u8; 8] = b"RINST01\0";
const RECEIPT_FORMAT_VER: u8 = 1;
const KEYSTREAM_DOMAIN: &[u8] = b"rInstaller-receipt-stream-v1";
const INTEGRITY_DOMAIN: &[u8] = b"rInstaller-receipt-mac-v1";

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
    pub feedback_enabled: bool,
    #[serde(default)]
    pub feedback_reasons: Vec<String>,
    #[serde(default)]
    pub feedback_submit_url: Option<String>,
}

fn default_channel() -> String {
    "stable".into()
}

impl InstallReceipt {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path)?;
        if bytes.starts_with(RECEIPT_MAGIC) {
            let json = decode_receipt_bytes(&bytes)?;
            return Ok(serde_json::from_slice(&json)?);
        }
        if bytes.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
            return Ok(serde_json::from_slice(&bytes)?);
        }
        Err(CoreError::Validation(
            "unrecognized install receipt format".into(),
        ))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec(self)?;
        let encoded = encode_receipt_bytes(&json)?;
        std::fs::write(path, encoded)?;
        Ok(())
    }
}

fn xor_keystream(data: &mut [u8], salt: &[u8; 16]) {
    for (block_idx, chunk) in data.chunks_mut(32).enumerate() {
        let mut hasher = Sha256::new();
        hasher.update(KEYSTREAM_DOMAIN);
        hasher.update(salt);
        hasher.update((block_idx as u64).to_le_bytes());
        let mask = hasher.finalize();
        for (b, m) in chunk.iter_mut().zip(mask.iter()) {
            *b ^= *m;
        }
    }
}

fn compute_integrity_tag(body: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(INTEGRITY_DOMAIN);
    hasher.update(body);
    hasher.finalize().into()
}

fn encode_receipt_bytes(json: &[u8]) -> Result<Vec<u8>> {
    let mut compressed = zstd::bulk::compress(json, 3)?;
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    xor_keystream(&mut compressed, &salt);

    let len = compressed.len() as u32;
    let mut out = Vec::with_capacity(8 + 2 + 16 + 4 + compressed.len() + 32);
    out.extend_from_slice(RECEIPT_MAGIC);
    out.push(RECEIPT_FORMAT_VER);
    out.push(0x00);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&compressed);

    let tag = compute_integrity_tag(&out);
    out.extend_from_slice(&tag);
    Ok(out)
}

fn decode_receipt_bytes(bytes: &[u8]) -> Result<Vec<u8>> {
    const HEADER_LEN: usize = 8 + 2 + 16 + 4;
    if bytes.len() < HEADER_LEN + 32 {
        return Err(CoreError::Validation("truncated encoded receipt".into()));
    }
    if &bytes[..8] != RECEIPT_MAGIC || bytes[8] != RECEIPT_FORMAT_VER {
        return Err(CoreError::Validation(
            "invalid encoded receipt header".into(),
        ));
    }
    let (body, stored_tag) = bytes.split_at(bytes.len() - 32);
    let expected_tag = compute_integrity_tag(body);
    let diff = stored_tag
        .iter()
        .zip(expected_tag.iter())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b));
    if diff != 0 {
        return Err(CoreError::Validation(
            "receipt integrity check failed (corrupted or modified)".into(),
        ));
    }

    let mut salt = [0u8; 16];
    salt.copy_from_slice(&body[10..26]);
    let payload_len = u32::from_le_bytes([body[26], body[27], body[28], body[29]]) as usize;
    let payload = &body[HEADER_LEN..];
    if payload.len() != payload_len {
        return Err(CoreError::Validation(
            "encoded receipt length mismatch".into(),
        ));
    }

    let mut buf = payload.to_vec();
    xor_keystream(&mut buf, &salt);
    let decompressed = zstd::stream::decode_all(buf.as_slice())?;
    Ok(decompressed)
}
