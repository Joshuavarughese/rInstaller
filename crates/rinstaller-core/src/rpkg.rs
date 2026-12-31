use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::crypto::{sha256_bytes, sha256_file};
use crate::error::{CoreError, Result};
use crate::manifest::{FileEntry, FileKind, validate_relative_path};

pub const RPKG_MAGIC: &[u8; 4] = b"RPKG";
pub const RPKG_VERSION: u16 = 1;
const RPKG_HEADER_SIZE: u64 = 16;

pub const SFX_MAGIC: &[u8; 4] = b"RINS";
pub const SFX_VERSION: u32 = 1;
pub const SFX_FOOTER_SIZE: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpkgIndex {
    pub files: Vec<FileEntry>,
}

#[derive(Debug, Clone)]
pub struct RpkgBuildInput<'a> {
    pub relative_path: String,
    pub disk_path: &'a Path,
    pub executable: bool,
    pub kind: FileKind,
}

#[derive(Debug, Clone)]
pub struct RpkgBuildResult {
    pub bundle_sha256: String,
    pub bundle_size: u64,
    /// File entries with `offset` set to the absolute byte offset inside the `.rpkg` file.
    pub files: Vec<FileEntry>,
}

/// Builds an indexed `.rpkg` container from `inputs`.
///
/// Each file is individually compressed with `zstd` so the updater can fetch
/// individual byte ranges via HTTP `Range` requests.
pub fn build_rpkg(
    inputs: &[RpkgBuildInput<'_>],
    output_path: &Path,
    compression_level: i32,
) -> Result<RpkgBuildResult> {
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp_data_path = output_path.with_extension("rpkg.tmpdata");
    let mut data_writer = BufWriter::new(File::create(&tmp_data_path)?);
    let mut relative_entries = Vec::with_capacity(inputs.len());
    let mut current_rel_offset = 0u64;

    for input in inputs {
        validate_relative_path(&input.relative_path)?;
        let (sha256, size) = sha256_file(input.disk_path)?;
        let src_file = File::open(input.disk_path)?;
        let compressed = zstd::encode_all(BufReader::new(src_file), compression_level)?;
        let compressed_size = compressed.len() as u64;

        data_writer.write_all(&compressed)?;

        relative_entries.push(FileEntry {
            path: input.relative_path.clone(),
            sha256,
            size,
            compressed_size,
            offset: current_rel_offset,
            executable: input.executable,
            kind: input.kind,
        });

        current_rel_offset += compressed_size;
    }
    data_writer.flush()?;
    drop(data_writer);

    let index = RpkgIndex {
        files: relative_entries,
    };
    let index_bytes = serde_json::to_vec(&index)?;
    let index_len = index_bytes.len() as u64;
    let data_start = RPKG_HEADER_SIZE + index_len;

    {
        let mut out = BufWriter::new(File::create(output_path)?);
        out.write_all(RPKG_MAGIC)?;
        out.write_all(&RPKG_VERSION.to_le_bytes())?;
        out.write_all(&0u16.to_le_bytes())?;
        out.write_all(&index_len.to_le_bytes())?;
        out.write_all(&index_bytes)?;

        let mut tmp_reader = BufReader::new(File::open(&tmp_data_path)?);
        std::io::copy(&mut tmp_reader, &mut out)?;
        out.flush()?;
    }

    let _ = fs::remove_file(&tmp_data_path);

    let (bundle_sha256, bundle_size) = sha256_file(output_path)?;
    let files = index
        .files
        .into_iter()
        .map(|mut f| {
            f.offset += data_start;
            f
        })
        .collect();

    Ok(RpkgBuildResult {
        bundle_sha256,
        bundle_size,
        files,
    })
}

/// Reads the header and file index from an `.rpkg` stream starting at `base_offset`.
pub fn read_rpkg_index<R: Read + Seek>(
    reader: &mut R,
    base_offset: u64,
) -> Result<(u64, Vec<FileEntry>)> {
    reader.seek(SeekFrom::Start(base_offset))?;
    let mut header = [0u8; 16];
    reader.read_exact(&mut header)?;

    if &header[0..4] != RPKG_MAGIC {
        return Err(CoreError::InvalidFormat("missing RPKG magic header".into()));
    }
    let version = u16::from_le_bytes([header[4], header[5]]);
    if version != RPKG_VERSION {
        return Err(CoreError::InvalidFormat(format!(
            "unsupported RPKG version {version}"
        )));
    }
    let index_len = u64::from_le_bytes(header[8..16].try_into().unwrap());
    let mut index_buf = vec![0u8; index_len as usize];
    reader.read_exact(&mut index_buf)?;

    let index: RpkgIndex = serde_json::from_slice(&index_buf)?;
    for f in &index.files {
        validate_relative_path(&f.path)?;
    }
    let data_start = base_offset + RPKG_HEADER_SIZE + index_len;
    let entries = index
        .files
        .into_iter()
        .map(|mut f| {
            f.offset += data_start;
            f
        })
        .collect();

    Ok((data_start, entries))
}

/// Decompresses a single zstd chunk, verifies its SHA-256 checksum, and writes it to `dest_path`.
pub fn decompress_and_verify_chunk(
    compressed_chunk: &[u8],
    entry: &FileEntry,
    dest_path: &Path,
) -> Result<()> {
    let decompressed = zstd::decode_all(compressed_chunk)?;
    let actual_sha256 = sha256_bytes(&decompressed);
    if actual_sha256 != entry.sha256 {
        return Err(CoreError::ChecksumMismatch {
            path: entry.path.clone(),
            expected: entry.sha256.clone(),
            actual: actual_sha256,
        });
    }

    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(dest_path, &decompressed)?;
    set_executable_flag(dest_path, entry.executable)?;
    Ok(())
}

/// Extracts all files from an `.rpkg` stream starting at `base_offset` into `dest_dir`,
/// verifying every file's SHA-256 checksum.
pub fn extract_rpkg_all<R: Read + Seek>(
    reader: &mut R,
    base_offset: u64,
    dest_dir: &Path,
) -> Result<Vec<FileEntry>> {
    let (_, entries) = read_rpkg_index(reader, base_offset)?;
    for entry in &entries {
        validate_relative_path(&entry.path)?;
        reader.seek(SeekFrom::Start(entry.offset))?;
        let mut chunk = vec![0u8; entry.compressed_size as usize];
        reader.read_exact(&mut chunk)?;
        let out_path = dest_dir.join(&entry.path);
        decompress_and_verify_chunk(&chunk, entry, &out_path)?;
    }
    Ok(entries)
}

#[cfg(unix)]
fn set_executable_flag(path: &Path, executable: bool) -> Result<()> {
    if executable {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(path)?.permissions();
        perms.set_mode(perms.mode() | 0o755);
        fs::set_permissions(path, perms)?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn set_executable_flag(_path: &Path, _executable: bool) -> Result<()> {
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfxFooter {
    pub format_version: u32,
    pub payload_offset: u64,
    pub payload_len: u64,
    pub sha256_prefix: [u8; 8],
}

impl SfxFooter {
    pub fn to_bytes(&self) -> [u8; SFX_FOOTER_SIZE] {
        let mut buf = [0u8; SFX_FOOTER_SIZE];
        buf[0..4].copy_from_slice(SFX_MAGIC);
        buf[4..8].copy_from_slice(&self.format_version.to_le_bytes());
        buf[8..16].copy_from_slice(&self.payload_offset.to_le_bytes());
        buf[16..24].copy_from_slice(&self.payload_len.to_le_bytes());
        buf[24..32].copy_from_slice(&self.sha256_prefix);
        buf
    }

    pub fn from_bytes(buf: &[u8; SFX_FOOTER_SIZE]) -> Option<Self> {
        if &buf[0..4] != SFX_MAGIC {
            return None;
        }
        Some(Self {
            format_version: u32::from_le_bytes(buf[4..8].try_into().unwrap()),
            payload_offset: u64::from_le_bytes(buf[8..16].try_into().unwrap()),
            payload_len: u64::from_le_bytes(buf[16..24].try_into().unwrap()),
            sha256_prefix: buf[24..32].try_into().unwrap(),
        })
    }
}

/// Assembles a self-extracting installer binary by appending `rpkg_path` and an `SfxFooter`
/// to `stub_path`.
pub fn assemble_sfx(stub_path: &Path, rpkg_path: &Path, output_path: &Path) -> Result<()> {
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let stub_len = fs::metadata(stub_path)?.len();
    let (rpkg_sha, rpkg_len) = sha256_file(rpkg_path)?;
    let sha_bytes = hex::decode(&rpkg_sha)?;
    let mut prefix = [0u8; 8];
    prefix.copy_from_slice(&sha_bytes[..8]);

    let footer = SfxFooter {
        format_version: SFX_VERSION,
        payload_offset: stub_len,
        payload_len: rpkg_len,
        sha256_prefix: prefix,
    };

    let mut out = BufWriter::new(File::create(output_path)?);
    std::io::copy(&mut BufReader::new(File::open(stub_path)?), &mut out)?;
    std::io::copy(&mut BufReader::new(File::open(rpkg_path)?), &mut out)?;
    out.write_all(&footer.to_bytes())?;
    out.flush()?;

    set_executable_flag(output_path, true)?;
    Ok(())
}

/// Checks whether `exe_path` has an appended SFX payload and returns its footer if present.
pub fn read_sfx_footer(exe_path: &Path) -> Result<Option<SfxFooter>> {
    let mut file = File::open(exe_path)?;
    let len = file.metadata()?.len();
    if len < SFX_FOOTER_SIZE as u64 {
        return Ok(None);
    }
    file.seek(SeekFrom::End(-(SFX_FOOTER_SIZE as i64)))?;
    let mut buf = [0u8; SFX_FOOTER_SIZE];
    file.read_exact(&mut buf)?;
    Ok(SfxFooter::from_bytes(&buf))
}
