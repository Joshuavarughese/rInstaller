use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use rinstaller_core::crypto::{sha256_file, verify_signature};
use rinstaller_core::diff::UpdatePlan;
use rinstaller_core::manifest::{
    FileEntry, ReleaseManifest, ReleaseNoteItem, TargetRelease, UpdaterConfig,
    validate_relative_path,
};
use rinstaller_core::receipt::{InstallReceipt, InstalledFile, RollbackSnapshot};
use rinstaller_core::rpkg::decompress_and_verify_chunk;
use rinstaller_platform::replace_binary;
use rinstaller_ui::{
    FileTransferState, FileTransferStatus, UiBackend, UiLogLine, UiProgressDetail, UiStage,
};
use serde::Serialize;

use crate::installer::{receipt_path, verify_installation};

#[derive(Debug, Serialize)]
pub struct UpdateCheckJson {
    pub update_available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub download_bytes: u64,
    pub total_bytes: u64,
    pub changed_files: usize,
    pub unchanged_files: usize,
    pub release_notes: Vec<ReleaseNoteItem>,
}

pub struct UpdateCheckResult {
    pub receipt: InstallReceipt,
    pub release: ReleaseManifest,
    pub target: TargetRelease,
    pub plan: UpdatePlan,
    pub update_available: bool,
}

pub use rinstaller_core::default_target;

fn manifest_url(cfg: &UpdaterConfig, channel: &str) -> String {
    if channel.is_empty() || channel == "stable" {
        format!(
            "https://github.com/{}/releases/latest/download/rinstaller-release.json",
            cfg.repo
        )
    } else {
        format!(
            "https://github.com/{}/releases/download/{}-latest/rinstaller-release.json",
            cfg.repo, channel
        )
    }
}

fn asset_download_url(cfg: &UpdaterConfig, version: &semver::Version, asset: &str) -> String {
    format!(
        "https://github.com/{}/releases/download/v{}/{}",
        cfg.repo, version, asset
    )
}

#[derive(serde::Deserialize)]
struct GitHubReleaseApi {
    tag_name: String,
    prerelease: bool,
    assets: Vec<GitHubAssetApi>,
}

#[derive(serde::Deserialize)]
struct GitHubAssetApi {
    name: String,
    browser_download_url: String,
}

pub fn fetch_release_manifest(
    cfg: &UpdaterConfig,
) -> Result<ReleaseManifest, Box<dyn std::error::Error>> {
    fetch_release_manifest_for_channel(cfg, "stable")
}

pub fn fetch_release_manifest_for_channel(
    cfg: &UpdaterConfig,
    channel: &str,
) -> Result<ReleaseManifest, Box<dyn std::error::Error>> {
    if cfg.provider != "github" {
        return Err(format!("unsupported updater provider '{}'", cfg.provider).into());
    }

    let url = manifest_url(cfg, channel);
    let body = match ureq::get(&url)
        .set("User-Agent", "rInstaller-Updater/0.1")
        .call()
    {
        Ok(resp) => resp.into_string()?,
        Err(_) if !channel.is_empty() && channel != "stable" => {
            let api_url = format!(
                "https://api.github.com/repos/{}/releases?per_page=10",
                cfg.repo
            );
            let api_resp = ureq::get(&api_url)
                .set("User-Agent", "rInstaller-Updater/0.1")
                .set("Accept", "application/vnd.github+json")
                .call()?;
            let releases: Vec<GitHubReleaseApi> = serde_json::from_str(&api_resp.into_string()?)?;
            let ch_lower = channel.to_lowercase();
            let asset_url = releases
                .into_iter()
                .filter(|r| {
                    r.tag_name.to_lowercase().contains(&ch_lower)
                        || (r.prerelease && (ch_lower == "beta" || ch_lower == "nightly"))
                })
                .find_map(|r| {
                    r.assets
                        .into_iter()
                        .find(|a| a.name == "rinstaller-release.json")
                        .map(|a| a.browser_download_url)
                })
                .ok_or_else(|| format!("no release manifest found for channel '{channel}'"))?;
            ureq::get(&asset_url)
                .set("User-Agent", "rInstaller-Updater/0.1")
                .call()?
                .into_string()?
        }
        Err(e) => return Err(e.into()),
    };

    let manifest: ReleaseManifest = serde_json::from_str(&body)?;

    if let Some(pub_key) = &cfg.public_key {
        let sig = manifest
            .signature
            .as_deref()
            .ok_or("updater requires signed release, but release has no signature")?;
        let canonical = manifest.canonical_signing_bytes()?;
        verify_signature(pub_key, &canonical, sig)?;
    }

    Ok(manifest)
}

pub fn check_update(
    install_dir: &Path,
    target_override: Option<&str>,
) -> Result<UpdateCheckResult, Box<dyn std::error::Error>> {
    let receipt = InstallReceipt::load(&receipt_path(install_dir))?;
    let updater = receipt
        .updater
        .as_ref()
        .ok_or("no [updater] configuration recorded in install-receipt.json")?;

    let release = fetch_release_manifest_for_channel(updater, &receipt.channel)?;
    if release.app_id != receipt.app_id {
        return Err(format!(
            "release app_id '{}' does not match installed app_id '{}'",
            release.app_id, receipt.app_id
        )
        .into());
    }
    let target_key = target_override
        .map(str::to_string)
        .unwrap_or_else(default_target);

    let (_, target_ref) = rinstaller_core::resolve_release_target(&release.targets, &target_key)
        .ok_or_else(|| format!("release does not contain target '{target_key}'"))?;
    let target = target_ref.clone();
    for f in &target.files {
        validate_relative_path(&f.path)?;
    }

    let update_available = release.version > receipt.version;
    let plan = UpdatePlan::compute(&receipt.files, &target.files);

    Ok(UpdateCheckResult {
        receipt,
        release,
        target,
        plan,
        update_available,
    })
}

/// Downloads only the needed files from `.rpkg` using parallel HTTP `Range` requests
/// (up to 4 concurrent streams), decompressing and verifying each file's SHA-256 into `staging_dir`.
fn download_entries_incremental(
    asset_url: &str,
    entries: &[FileEntry],
    coalesced_ranges: &[(u64, u64)],
    staging_dir: &Path,
    ui: &dyn UiBackend,
) -> Result<(), Box<dyn std::error::Error>> {
    if entries.is_empty() {
        return Ok(());
    }

    let total_bytes: u64 = coalesced_ranges.iter().map(|(s, e)| e - s + 1).sum();
    let total_ranges = coalesced_ranges.len();
    let worker_count = total_ranges.clamp(1, 4);
    let started = Instant::now();

    ui.on_log(&UiLogLine {
        stage: UiStage::Downloading,
        message: format!(
            "Opening {worker_count} parallel HTTP streams for {total_ranges} byte ranges ({total_bytes} B)"
        ),
    });

    type RangeChunks = Arc<Mutex<Vec<(u64, Vec<u8>)>>>;
    let queue = Arc::new(Mutex::new(coalesced_ranges.to_vec()));
    let results: RangeChunks = Arc::new(Mutex::new(Vec::with_capacity(total_ranges)));
    let bytes_done = Arc::new(Mutex::new(0u64));
    let completed_ranges = Arc::new(Mutex::new(0usize));
    let first_err: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let queue = Arc::clone(&queue);
            let results = Arc::clone(&results);
            let bytes_done = Arc::clone(&bytes_done);
            let completed_ranges = Arc::clone(&completed_ranges);
            let first_err = Arc::clone(&first_err);

            scope.spawn(move || {
                loop {
                    if first_err.lock().unwrap().is_some() {
                        break;
                    }
                    let next = queue.lock().unwrap().pop();
                    let Some((start, end)) = next else {
                        break;
                    };

                    let range_header = format!("bytes={start}-{end}");
                    let resp = match ureq::get(asset_url)
                        .set("User-Agent", "rInstaller-Updater/0.1")
                        .set("Range", &range_header)
                        .call()
                    {
                        Ok(r) => r,
                        Err(e) => {
                            *first_err.lock().unwrap() = Some(e.to_string());
                            break;
                        }
                    };

                    let status = resp.status();
                    let mut bytes = Vec::new();
                    if let Err(e) = resp.into_reader().read_to_end(&mut bytes) {
                        *first_err.lock().unwrap() = Some(e.to_string());
                        break;
                    }

                    let len = bytes.len() as u64;
                    let mut done = bytes_done.lock().unwrap();
                    *done += len;
                    let cur_bytes = *done;
                    drop(done);

                    let mut done_ranges = completed_ranges.lock().unwrap();
                    *done_ranges += 1;
                    let cur_ranges = *done_ranges;
                    drop(done_ranges);

                    ui.on_progress(
                        cur_ranges as u64,
                        total_ranges as u64,
                        &format!("Fetched bytes={start}-{end}"),
                    );

                    let elapsed = started.elapsed().as_secs_f64().max(0.001);
                    let speed = cur_bytes as f64 / elapsed;
                    let eta = if speed > 0.0 && total_bytes > cur_bytes {
                        Some(((total_bytes - cur_bytes) as f64 / speed) as u64)
                    } else {
                        Some(0)
                    };
                    ui.on_progress_detail(&UiProgressDetail {
                        current_bytes: cur_bytes,
                        total_bytes,
                        files_done: cur_ranges,
                        total_files: total_ranges,
                        speed_bytes_per_sec: speed,
                        eta_seconds: eta,
                        active_items: vec![FileTransferStatus {
                            path: format!("range {start}..{end}"),
                            bytes_done: len,
                            bytes_total: end - start + 1,
                            state: FileTransferState::Downloading,
                        }],
                    });

                    let mut res = results.lock().unwrap();
                    if status == 200 {
                        // Server returned full bundle; clear partial chunks and store from offset 0.
                        res.clear();
                        res.push((0, bytes));
                        queue.lock().unwrap().clear();
                        break;
                    }
                    res.push((start, bytes));
                }
            });
        }
    });

    if let Some(err) = first_err.lock().unwrap().take() {
        return Err(err.into());
    }

    let range_buffers = Arc::try_unwrap(results).unwrap().into_inner().unwrap();

    ui.on_stage(
        UiStage::Verifying,
        &format!(
            "Verifying SHA-256 checksums for {} downloaded files",
            entries.len()
        ),
    );

    for entry in entries {
        let chunk = extract_slice_from_ranges(&range_buffers, entry.offset, entry.compressed_size)
            .ok_or_else(|| format!("missing downloaded byte range for '{}'", entry.path))?;
        let out_path = staging_dir.join(&entry.path);
        decompress_and_verify_chunk(chunk, entry, &out_path)?;
        ui.on_log(&UiLogLine {
            stage: UiStage::Verifying,
            message: format!("VERIFIED {}", entry.path),
        });
    }

    Ok(())
}

fn extract_slice_from_ranges(ranges: &[(u64, Vec<u8>)], offset: u64, len: u64) -> Option<&[u8]> {
    let end = offset + len;
    for (buf_start, buf) in ranges {
        let buf_end = buf_start + buf.len() as u64;
        if offset >= *buf_start && end <= buf_end {
            let rel_start = (offset - *buf_start) as usize;
            let rel_end = (end - *buf_start) as usize;
            return Some(&buf[rel_start..rel_end]);
        }
    }
    None
}

pub fn apply_update(
    install_dir: &Path,
    target_override: Option<&str>,
    ui: &dyn UiBackend,
) -> Result<(), Box<dyn std::error::Error>> {
    ui.on_stage(UiStage::CheckingUpdate, "Querying GitHub Releases");
    let check = check_update(install_dir, target_override)?;

    if !check.update_available {
        ui.on_complete(&format!(
            "{} is already up to date (v{})",
            check.receipt.app_name, check.receipt.version
        ));
        return Ok(());
    }

    let dl_bytes = check.plan.download_compressed_bytes();
    let total_bytes = check.plan.total_compressed_bytes();
    if !ui.confirm(&format!(
        "Update {} from v{} to v{}? (Downloading {} bytes of {} total; {} unchanged files skipped)",
        check.receipt.app_name,
        check.receipt.version,
        check.release.version,
        dl_bytes,
        total_bytes,
        check.plan.unchanged.len()
    )) {
        return Err("update cancelled by user".into());
    }

    let updater = check.receipt.updater.as_ref().unwrap();
    let asset_url = asset_download_url(updater, &check.release.version, &check.target.bundle_asset);

    let staging_dir = install_dir.join(".staging");
    let backup_dir = install_dir.join(".backup");
    let _ = fs::remove_dir_all(&staging_dir);
    let _ = fs::remove_dir_all(&backup_dir);
    fs::create_dir_all(&staging_dir)?;
    fs::create_dir_all(&backup_dir)?;

    ui.on_stage(
        UiStage::Downloading,
        &format!(
            "Downloading {} changed files ({} bytes)",
            check.plan.download.len(),
            dl_bytes
        ),
    );
    let ranges = check.plan.coalesced_ranges(64 * 1024);
    download_entries_incremental(&asset_url, &check.plan.download, &ranges, &staging_dir, ui)?;

    // Handle moved/renamed files locally (0 bytes downloaded)
    for (old_rel, new_entry) in &check.plan.moved {
        let old_disk = install_dir.join(old_rel);
        let staged = staging_dir.join(&new_entry.path);
        if let Some(parent) = staged.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&old_disk, &staged)?;
        let (sha, _) = sha256_file(&staged)?;
        if sha != new_entry.sha256 {
            return Err(format!(
                "local moved file checksum mismatch for '{}'",
                new_entry.path
            )
            .into());
        }
    }

    ui.on_stage(UiStage::Installing, "Applying staged file swap");
    let mut swapped: Vec<String> = Vec::new();
    let mut added: Vec<String> = Vec::new();
    let mut removed: Vec<String> = Vec::new();
    let swap_result: Result<(), Box<dyn std::error::Error>> = (|| {
        for entry in check
            .plan
            .download
            .iter()
            .chain(check.plan.moved.iter().map(|(_, e)| e))
        {
            validate_relative_path(&entry.path)?;
            let dst = install_dir.join(&entry.path);
            if dst.exists() {
                let bak = backup_dir.join(&entry.path);
                if let Some(parent) = bak.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&dst, &bak)?;
                swapped.push(entry.path.clone());
            } else {
                added.push(entry.path.clone());
            }
            let src = staging_dir.join(&entry.path);
            replace_binary(&dst, &src)?;
        }

        for old_rel in &check.plan.remove {
            validate_relative_path(old_rel)?;
            let old_disk = install_dir.join(old_rel);
            if old_disk.exists() {
                let bak = backup_dir.join(old_rel);
                if let Some(parent) = bak.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&old_disk, &bak)?;
                fs::remove_file(&old_disk)?;
                removed.push(old_rel.clone());
            }
        }
        Ok(())
    })();

    if let Err(err) = swap_result {
        ui.on_stage(UiStage::RollingBack, "Restoring previous files from backup");
        for rel in &added {
            let dst = install_dir.join(rel);
            if dst.exists() {
                let _ = fs::remove_file(&dst);
            }
        }
        for rel in &swapped {
            let bak = backup_dir.join(rel);
            let dst = install_dir.join(rel);
            if bak.exists() {
                let _ = replace_binary(&dst, &bak);
            }
        }
        for rel in &removed {
            let bak = backup_dir.join(rel);
            let dst = install_dir.join(rel);
            if bak.exists() {
                let _ = replace_binary(&dst, &bak);
            }
        }
        let _ = fs::remove_dir_all(&staging_dir);
        let _ = fs::remove_dir_all(&backup_dir);
        return Err(err);
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let rollback_root = install_dir.join(".rinstaller-rollback");
    let rollback_dir = rollback_root.join(format!("v{}", check.receipt.version));
    if rollback_root.exists() {
        let _ = fs::remove_dir_all(&rollback_root);
    }
    fs::create_dir_all(&rollback_dir)?;
    let _ = check
        .receipt
        .save(&rollback_dir.join("install-receipt.rdat"));
    let mut rollback_bytes = 0u64;
    if backup_dir.exists() {
        rollback_bytes = copy_dir_recursive(&backup_dir, &rollback_dir)?;
    }

    let mut updated_receipt = check.receipt.clone();
    updated_receipt.version = check.release.version.clone();
    updated_receipt.entrypoint = check.target.entrypoint;
    updated_receipt.installed_at = now_secs;
    updated_receipt.rollback = Some(RollbackSnapshot {
        version: check.receipt.version.clone(),
        created_at: now_secs,
        size_bytes: rollback_bytes,
        backup_dir: rollback_dir.to_string_lossy().into_owned(),
    });
    updated_receipt.files = check
        .target
        .files
        .into_iter()
        .map(|f| InstalledFile {
            path: f.path,
            sha256: f.sha256,
            size: f.size,
            executable: f.executable,
            kind: f.kind,
        })
        .collect();
    updated_receipt.save(&receipt_path(install_dir))?;

    let _ = fs::remove_dir_all(&staging_dir);
    let _ = fs::remove_dir_all(&backup_dir);

    ui.on_stage(UiStage::Complete, "");
    ui.on_complete(&format!(
        "Updated {} to v{}",
        updated_receipt.app_name, updated_receipt.version
    ));
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<u64> {
    let mut total = 0u64;
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            total += copy_dir_recursive(&entry.path(), &target)?;
        } else if ty.is_file() {
            total += fs::copy(entry.path(), target)?;
        }
    }
    Ok(total)
}

pub fn rollback_installation(
    install_dir: &Path,
    ui: &dyn UiBackend,
) -> Result<(), Box<dyn std::error::Error>> {
    let r_path = receipt_path(install_dir);
    let receipt = InstallReceipt::load(&r_path)?;
    let snapshot = receipt
        .rollback
        .as_ref()
        .ok_or("no rollback snapshot is available for this installation")?;
    let bak_root = PathBuf::from(&snapshot.backup_dir);
    if !bak_root.exists() {
        return Err(format!(
            "rollback snapshot directory missing: {}",
            bak_root.display()
        )
        .into());
    }

    ui.on_stage(
        UiStage::RollingBack,
        &format!("Restoring v{} from local snapshot", snapshot.version),
    );
    let prev_receipt_path = if bak_root.join("install-receipt.rdat").exists() {
        bak_root.join("install-receipt.rdat")
    } else {
        bak_root.join("install-receipt.json")
    };
    let prev_receipt = InstallReceipt::load(&prev_receipt_path)?;

    // Remove files added by the newer version that did not exist in prev_receipt
    let prev_paths: std::collections::HashSet<&str> =
        prev_receipt.files.iter().map(|f| f.path.as_str()).collect();
    for cur_file in &receipt.files {
        if !prev_paths.contains(cur_file.path.as_str()) {
            validate_relative_path(&cur_file.path)?;
            let extra = install_dir.join(&cur_file.path);
            if extra.exists() {
                let _ = fs::remove_file(&extra);
            }
        }
    }

    for (idx, file) in prev_receipt.files.iter().enumerate() {
        validate_relative_path(&file.path)?;
        ui.on_progress(
            (idx + 1) as u64,
            prev_receipt.files.len() as u64,
            &file.path,
        );
        let bak_file = bak_root.join(&file.path);
        if bak_file.exists() {
            let dst = install_dir.join(&file.path);
            replace_binary(&dst, &bak_file)?;
        }
    }

    let mut restored = prev_receipt.clone();
    restored.rollback = None;
    restored.save(&r_path)?;
    let _ = fs::remove_dir_all(&bak_root);

    ui.on_stage(UiStage::Complete, "");
    ui.on_complete(&format!(
        "Rolled back {} to v{}",
        restored.app_name, restored.version
    ));
    Ok(())
}

fn fetch_manifest_for_version(
    cfg: &UpdaterConfig,
    version: &semver::Version,
) -> Result<ReleaseManifest, Box<dyn std::error::Error>> {
    let url = asset_download_url(cfg, version, "rinstaller-release.json");
    let body = ureq::get(&url)
        .set("User-Agent", "rInstaller-Updater/0.1")
        .call()?
        .into_string()?;
    let manifest: ReleaseManifest = serde_json::from_str(&body)?;
    if let Some(pub_key) = &cfg.public_key {
        let sig = manifest
            .signature
            .as_deref()
            .ok_or("updater requires signed release, but release has no signature")?;
        let canonical = manifest.canonical_signing_bytes()?;
        verify_signature(pub_key, &canonical, sig)?;
    }
    Ok(manifest)
}

pub fn repair_installation(
    install_dir: &Path,
    target_override: Option<&str>,
    ui: &dyn UiBackend,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = verify_installation(install_dir, ui)?;
    if report.missing.is_empty() && report.corrupted.is_empty() {
        ui.on_complete(&format!(
            "All {} files passed SHA-256 verification",
            report.total
        ));
        return Ok(());
    }

    let receipt = InstallReceipt::load(&receipt_path(install_dir))?;
    let updater = receipt
        .updater
        .as_ref()
        .ok_or("cannot repair without [updater] configuration")?;

    // Require the exact installed version's release manifest so repair never mixes versions.
    let release = fetch_manifest_for_version(updater, &receipt.version)?;
    if release.app_id != receipt.app_id {
        return Err(format!(
            "release app_id '{}' does not match installed app_id '{}'",
            release.app_id, receipt.app_id
        )
        .into());
    }
    if release.version != receipt.version {
        return Err(format!(
            "release version '{}' does not match installed version '{}'",
            release.version, receipt.version
        )
        .into());
    }
    let target_key = target_override
        .map(str::to_string)
        .unwrap_or_else(default_target);
    let (_, target) = rinstaller_core::resolve_release_target(&release.targets, &target_key)
        .ok_or_else(|| format!("release does not contain target '{target_key}'"))?;

    let by_path: HashMap<&str, &FileEntry> =
        target.files.iter().map(|f| (f.path.as_str(), f)).collect();
    let mut to_repair = Vec::new();
    let mut unrepaired = Vec::new();
    for bad in report.missing.iter().chain(report.corrupted.iter()) {
        if let Some(entry) = by_path.get(bad.path.as_str()) {
            validate_relative_path(&entry.path)?;
            if entry.sha256 == bad.sha256 {
                to_repair.push((*entry).clone());
            } else {
                unrepaired.push(format!("{} (manifest hash mismatch)", bad.path));
            }
        } else {
            unrepaired.push(format!(
                "{} (not found in v{} manifest)",
                bad.path, receipt.version
            ));
        }
    }

    if !to_repair.is_empty() {
        let plan = UpdatePlan {
            download: to_repair.clone(),
            ..Default::default()
        };
        let ranges = plan.coalesced_ranges(64 * 1024);
        let asset_url = asset_download_url(updater, &release.version, &target.bundle_asset);

        let staging_dir = install_dir.join(".staging");
        let _ = fs::remove_dir_all(&staging_dir);
        fs::create_dir_all(&staging_dir)?;

        ui.on_stage(
            UiStage::Downloading,
            &format!("Repairing {} files", to_repair.len()),
        );
        download_entries_incremental(&asset_url, &to_repair, &ranges, &staging_dir, ui)?;

        for entry in &to_repair {
            let src = staging_dir.join(&entry.path);
            let dst = install_dir.join(&entry.path);
            replace_binary(&dst, &src)?;
        }
        let _ = fs::remove_dir_all(&staging_dir);
    }

    if !unrepaired.is_empty() {
        return Err(format!(
            "Repaired {} file(s), but {} file(s) could not be repaired: {}",
            to_repair.len(),
            unrepaired.len(),
            unrepaired.join(", ")
        )
        .into());
    }

    ui.on_complete(&format!("Repaired {} files", to_repair.len()));
    Ok(())
}
