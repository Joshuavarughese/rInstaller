use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use rinstaller_core::crypto::sha256_file;
use rinstaller_core::manifest::{
    AppManifest, EMBEDDED_MANIFEST_REL_PATH, InstallScope, validate_relative_path,
};
use rinstaller_core::receipt::{
    InstallReceipt, InstalledFile, RECEIPT_FILENAME, RECEIPT_SCHEMA_VERSION,
};
use rinstaller_core::rpkg::{
    SfxFooter, decompress_and_verify_chunk, extract_rpkg_all, read_rpkg_index,
};
use rinstaller_platform::{
    AppRegistration, RegistrationArtifacts, register_app, remove_install_dir, replace_binary,
    resolve_paths, unregister_app,
};
use rinstaller_ui::{
    FileTransferState, FileTransferStatus, UiBackend, UiLogLine, UiProgressDetail, UiStage,
};

pub fn receipt_path(install_dir: &Path) -> PathBuf {
    install_dir.join(".rinstaller").join(RECEIPT_FILENAME)
}

pub fn journal_path(install_dir: &Path) -> PathBuf {
    install_dir.join(".rinstaller").join("install.journal")
}

struct InstallJournal {
    file: File,
}

impl InstallJournal {
    fn create(install_dir: &Path) -> std::io::Result<Self> {
        let path = journal_path(install_dir);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = File::create(path)?;
        Ok(Self { file })
    }

    fn append_pending(&mut self, rel_path: &str, existed_before: bool) -> std::io::Result<()> {
        let flag = if existed_before { 1 } else { 0 };
        writeln!(self.file, "PENDING\t{rel_path}\t{flag}")?;
        self.file.flush()
    }

    fn append_done(&mut self, rel_path: &str) -> std::io::Result<()> {
        writeln!(self.file, "DONE\t{rel_path}")?;
        self.file.flush()
    }
}

/// If a previous installation crashed or was killed mid-way, `.rinstaller/install.journal`
/// records every touched file and whether a backup existed in `.staging/.backup/`.
/// Restores any backed-up files, removes newly created files, and clears the journal.
pub fn recover_interrupted_install(install_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let j_path = journal_path(install_dir);
    if !j_path.exists() {
        return Ok(());
    }
    let content = fs::read_to_string(&j_path)?;
    let staging_dir = install_dir.join(".staging");
    let backup_dir = staging_dir.join(".backup");

    let mut entries: Vec<(String, bool)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in content.lines() {
        let mut parts = line.split('\t');
        if parts.next() != Some("PENDING") {
            continue;
        }
        let Some(rel) = parts.next() else {
            continue;
        };
        let existed = parts.next() == Some("1");
        if validate_relative_path(rel).is_ok() && seen.insert(rel.to_string()) {
            entries.push((rel.to_string(), existed));
        }
    }

    let copied: Vec<(PathBuf, Option<PathBuf>)> = entries
        .into_iter()
        .map(|(rel, existed)| {
            let dst = install_dir.join(&rel);
            let bak = if existed {
                Some(backup_dir.join(&rel))
            } else {
                None
            };
            (dst, bak)
        })
        .collect();

    cleanup_partial_install(install_dir, &staging_dir, &copied);
    let _ = fs::remove_file(&j_path);
    let _ = fs::remove_dir(install_dir.join(".rinstaller"));
    let _ = fs::remove_dir(install_dir);
    Ok(())
}

pub fn agent_binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "rinstaller-agent.exe"
    } else {
        "rinstaller-agent"
    }
}

#[derive(Debug, Clone, Default)]
pub struct InstallOptions {
    pub scope_override: Option<InstallScope>,
    pub install_dir_override: Option<PathBuf>,
    pub desktop_shortcut: Option<bool>,
    pub menu_shortcut: Option<bool>,
    pub add_to_path: Option<bool>,
    pub accept_terms: bool,
    pub silent: bool,
    pub cancel_flag: Option<Arc<AtomicBool>>,
}

fn is_cancelled(flag: &Option<Arc<AtomicBool>>) -> bool {
    flag.as_ref().is_some_and(|f| f.load(Ordering::Relaxed))
}

fn cleanup_partial_install(
    install_dir: &Path,
    staging_dir: &Path,
    copied_paths: &[(PathBuf, Option<PathBuf>)],
) {
    for (path, backup) in copied_paths.iter().rev() {
        if let Some(bak) = backup {
            if bak.exists() && replace_binary(path, bak).is_err() {
                let _ = fs::copy(bak, path);
                let _ = fs::remove_file(bak);
            }
            continue;
        }
        let _ = fs::remove_file(path);
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if dir == install_dir || !dir.starts_with(install_dir) {
                break;
            }
            if fs::remove_dir(dir).is_err() {
                break;
            }
            parent = dir.parent();
        }
    }
    if staging_dir.exists() {
        let _ = fs::remove_dir_all(staging_dir);
    }
    let _ = fs::remove_dir(install_dir);
}

pub fn install_from_sfx(
    sfx_exe: &Path,
    footer: &SfxFooter,
    scope_override: Option<InstallScope>,
    accept_terms: bool,
    silent: bool,
    ui: &dyn UiBackend,
) -> Result<(), Box<dyn std::error::Error>> {
    install_from_sfx_with_options(
        sfx_exe,
        footer,
        InstallOptions {
            scope_override,
            accept_terms,
            silent,
            ..Default::default()
        },
        ui,
    )
}

pub fn install_from_sfx_with_options(
    sfx_exe: &Path,
    footer: &SfxFooter,
    opts: InstallOptions,
    ui: &dyn UiBackend,
) -> Result<(), Box<dyn std::error::Error>> {
    let scope_override = opts.scope_override;
    let accept_terms = opts.accept_terms;
    let silent = opts.silent;
    ui.on_stage(UiStage::Preflight, "Reading embedded application manifest");

    let mut sfx_file = BufReader::new(File::open(sfx_exe)?);
    let (_, entries) = read_rpkg_index(&mut sfx_file, footer.payload_offset)?;

    let manifest_entry = entries
        .iter()
        .find(|e| e.path == EMBEDDED_MANIFEST_REL_PATH)
        .ok_or("SFX payload is missing embedded app-manifest.json")?
        .clone();

    // Decompress & verify the embedded manifest in memory via a temp file
    let tmp_manifest =
        std::env::temp_dir().join(format!("rinst_manifest_{}.json", std::process::id()));
    sfx_file.seek(SeekFrom::Start(manifest_entry.offset))?;
    let mut chunk = vec![0u8; manifest_entry.compressed_size as usize];
    sfx_file.read_exact(&mut chunk)?;
    decompress_and_verify_chunk(&chunk, &manifest_entry, &tmp_manifest)?;
    let manifest_json = fs::read_to_string(&tmp_manifest)?;
    let _ = fs::remove_file(&tmp_manifest);
    let app_manifest: AppManifest = serde_json::from_str(&manifest_json)?;

    let scope = scope_override.unwrap_or(app_manifest.install.default_scope);
    let mut paths = resolve_paths(&app_manifest.app.id, &app_manifest.app.name, scope)?;
    if let Some(custom_dir) = opts.install_dir_override {
        paths.install_dir = custom_dir;
    }

    let (legal_accepted_at, terms_sha256, privacy_sha256) = if let Some(legal) = &app_manifest.legal
    {
        if legal.require_acceptance && !accept_terms {
            if silent {
                return Err(
                    "terms and privacy policy acceptance required (pass --accept-terms)".into(),
                );
            }
            if !ui.confirm(&format!(
                "Do you accept the {} Terms & Conditions and Privacy Policy?",
                app_manifest.app.name
            )) {
                return Err("terms and privacy policy declined by user".into());
            }
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        (
            Some(now),
            legal.terms_sha256.clone(),
            legal.privacy_sha256.clone(),
        )
    } else {
        (None, None, None)
    };

    if !ui.confirm(&format!(
        "Install {} v{} to {}?",
        app_manifest.app.name,
        app_manifest.app.version,
        paths.install_dir.display()
    )) {
        return Err("installation cancelled by user".into());
    }

    recover_interrupted_install(&paths.install_dir)?;

    let staging_dir = paths.install_dir.join(".staging");
    if is_cancelled(&opts.cancel_flag) {
        return Err("installation cancelled by user".into());
    }
    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)?;
    }
    fs::create_dir_all(&staging_dir)?;

    ui.on_stage(
        UiStage::Extracting,
        &format!(
            "Extracting {} files with SHA-256 verification",
            entries.len()
        ),
    );
    let extracted = extract_rpkg_all(&mut sfx_file, footer.payload_offset, &staging_dir)?;
    if is_cancelled(&opts.cancel_flag) {
        cleanup_partial_install(&paths.install_dir, &staging_dir, &[]);
        return Err("installation cancelled by user".into());
    }

    ui.on_stage(
        UiStage::Installing,
        &paths.install_dir.display().to_string(),
    );
    let total = extracted.len() as u64;
    let mut installed_files = Vec::with_capacity(extracted.len());
    let mut copied_paths: Vec<(PathBuf, Option<PathBuf>)> = Vec::with_capacity(extracted.len() + 1);
    let backup_dir = staging_dir.join(".backup");
    let mut journal = InstallJournal::create(&paths.install_dir)?;

    let agent_name = agent_binary_name();
    let agent_path = paths.install_dir.join(agent_name);
    let install_result: Result<(), Box<dyn std::error::Error>> = (|| {
        for (idx, entry) in extracted.iter().enumerate() {
            if is_cancelled(&opts.cancel_flag) {
                return Err("installation cancelled by user".into());
            }
            ui.on_progress((idx + 1) as u64, total, &entry.path);
            let src = staging_dir.join(&entry.path);
            let dst = paths.install_dir.join(&entry.path);
            let backup = if dst.exists() {
                let bak = backup_dir.join(&entry.path);
                if let Some(parent) = bak.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&dst, &bak)?;
                Some(bak)
            } else {
                None
            };
            journal.append_pending(&entry.path, backup.is_some())?;
            copied_paths.push((dst.clone(), backup));
            replace_binary(&dst, &src)?;
            journal.append_done(&entry.path)?;
            installed_files.push(InstalledFile {
                path: entry.path.clone(),
                sha256: entry.sha256.clone(),
                size: entry.size,
                executable: entry.executable,
                kind: entry.kind,
            });
        }

        // Keep packed Control Utility exe in app root if present; fallback to stub prefix only if missing
        if !agent_path.exists() {
            journal.append_pending(agent_name, false)?;
            copied_paths.push((agent_path.clone(), None));
            copy_stub_prefix(sfx_exe, footer.payload_offset, &agent_path)?;
            journal.append_done(agent_name)?;
        }
        if is_cancelled(&opts.cancel_flag) {
            return Err("installation cancelled by user".into());
        }
        Ok(())
    })();

    if let Err(err) = install_result {
        drop(journal);
        cleanup_partial_install(&paths.install_dir, &staging_dir, &copied_paths);
        let _ = fs::remove_file(journal_path(&paths.install_dir));
        return Err(err);
    }
    drop(journal);

    ui.on_stage(UiStage::Registering, "Creating shortcuts and OS entries");
    let entrypoint_path = paths.install_dir.join(&app_manifest.package.entrypoint);
    let custom_icon = app_manifest
        .package
        .icon
        .as_ref()
        .map(|i| paths.install_dir.join(i))
        .filter(|p| p.exists());
    let icon_path = if let Some(p) = custom_icon {
        Some(p)
    } else {
        let fallback = paths.install_dir.join(".rinstaller").join("icon.png");
        if let Some(parent) = fallback.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(
            &fallback,
            include_bytes!("../../../assets/rInstaller_Logo.png"),
        );
        Some(fallback)
    };

    let reg = AppRegistration {
        app_id: app_manifest.app.id.clone(),
        app_name: app_manifest.app.name.clone(),
        version: app_manifest.app.version.to_string(),
        publisher: app_manifest.app.publisher.clone(),
        install_dir: paths.install_dir.clone(),
        entrypoint_path,
        uninstaller_path: agent_path,
        icon_path,
        scope,
        add_to_path: opts.add_to_path.unwrap_or(app_manifest.install.add_to_path),
        create_desktop_shortcut: opts
            .desktop_shortcut
            .unwrap_or(app_manifest.install.create_desktop_shortcut),
        create_menu_shortcut: opts
            .menu_shortcut
            .unwrap_or(app_manifest.install.create_menu_shortcut),
    };
    let artifacts = register_app(&reg, &paths)?;

    let installed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let feedback_enabled = app_manifest
        .uninstall_feedback
        .as_ref()
        .is_some_and(|f| f.enabled);
    let feedback_reasons = app_manifest
        .uninstall_feedback
        .as_ref()
        .map(|f| f.reasons.clone())
        .unwrap_or_default();
    let feedback_submit_url = app_manifest
        .uninstall_feedback
        .as_ref()
        .filter(|f| f.enabled)
        .and_then(|f| f.submit_url.clone())
        .filter(|u| u.starts_with("https://"));

    let receipt = InstallReceipt {
        schema_version: RECEIPT_SCHEMA_VERSION,
        app_id: app_manifest.app.id,
        app_name: app_manifest.app.name.clone(),
        version: app_manifest.app.version.clone(),
        publisher: app_manifest.app.publisher,
        license: app_manifest.app.license,
        homepage: app_manifest.app.homepage.or(app_manifest.app.support_url),
        bundle_size_bytes: Some(footer.payload_len),
        scope,
        install_dir: paths.install_dir.to_string_lossy().into_owned(),
        entrypoint: app_manifest.package.entrypoint,
        installed_at,
        channel: app_manifest.app.release_channel,
        last_verified_at: Some(installed_at),
        last_verify_ok: Some(true),
        rollback: None,
        legal_accepted_at,
        terms_sha256,
        privacy_sha256,
        files: installed_files,
        shortcuts: artifacts.shortcuts,
        symlinks: artifacts.symlinks,
        registry_keys: artifacts.registry_keys,
        path_entries: artifacts.path_entries,
        updater: app_manifest.updater,
        highlights: app_manifest.highlights,
        feedback_enabled,
        feedback_reasons,
        feedback_submit_url,
    };
    receipt.save(&receipt_path(&paths.install_dir))?;
    let _ = fs::remove_file(journal_path(&paths.install_dir));
    let _ = fs::remove_dir_all(&staging_dir);

    ui.on_stage(UiStage::Complete, "");
    ui.on_complete(&format!(
        "{} v{} installed to {}",
        app_manifest.app.name,
        app_manifest.app.version,
        paths.install_dir.display()
    ));
    Ok(())
}

fn copy_stub_prefix(sfx_exe: &Path, stub_len: u64, dest: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(File::open(sfx_exe)?);
    let tmp_dest = dest.with_extension("agent.tmp");
    {
        let mut writer = File::create(&tmp_dest)?;
        let mut remaining = stub_len;
        let mut buf = [0u8; 64 * 1024];
        while remaining > 0 {
            let to_read = remaining.min(buf.len() as u64) as usize;
            let n = reader.read(&mut buf[..to_read])?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
            remaining -= n as u64;
        }
        writer.flush()?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&tmp_dest)?.permissions();
        perms.set_mode(perms.mode() | 0o755);
        fs::set_permissions(&tmp_dest, perms)?;
    }
    let _ = replace_binary(dest, &tmp_dest);
    Ok(())
}

pub fn uninstall(install_dir: &Path, ui: &dyn UiBackend) -> Result<(), Box<dyn std::error::Error>> {
    let r_path = receipt_path(install_dir);
    let receipt = InstallReceipt::load(&r_path)?;

    if !ui.confirm(&format!(
        "Uninstall {} v{} from {}?",
        receipt.app_name,
        receipt.version,
        install_dir.display()
    )) {
        return Err("uninstallation cancelled by user".into());
    }

    ui.on_stage(UiStage::Uninstalling, "Removing shortcuts and OS entries");
    let artifacts = RegistrationArtifacts {
        shortcuts: receipt.shortcuts.clone(),
        symlinks: receipt.symlinks.clone(),
        registry_keys: receipt.registry_keys.clone(),
        path_entries: receipt.path_entries.clone(),
    };
    unregister_app(&artifacts, receipt.scope)?;

    let total = receipt.files.len() as u64;
    let mut candidate_dirs: std::collections::BTreeSet<PathBuf> = std::collections::BTreeSet::new();
    for (idx, file) in receipt.files.iter().enumerate() {
        validate_relative_path(&file.path)?;
        ui.on_progress((idx + 1) as u64, total, &file.path);
        let target = install_dir.join(&file.path);
        if target.exists() {
            let _ = fs::remove_file(&target);
        }
        if file.executable {
            let old_sibling = rinstaller_platform::windows::rinst_old_path(&target);
            if old_sibling.exists() {
                let _ = fs::remove_file(&old_sibling);
            }
        }
        let mut cur = target.parent();
        while let Some(dir) = cur {
            if dir == install_dir {
                break;
            }
            candidate_dirs.insert(dir.to_path_buf());
            cur = dir.parent();
        }
    }

    // Remove rInstaller-owned metadata files without deleting unrelated user files
    let _ = fs::remove_file(&r_path);
    let _ = fs::remove_file(install_dir.join(EMBEDDED_MANIFEST_REL_PATH));
    let _ = fs::remove_file(install_dir.join(".rinstaller").join("icon.png"));
    let rollback_dir = install_dir.join(".rinstaller-rollback");
    if rollback_dir.exists() {
        let _ = fs::remove_dir_all(&rollback_dir);
    }

    // Remove subdirectories deepest-first, only if empty
    let mut dirs_by_depth: Vec<PathBuf> = candidate_dirs.into_iter().collect();
    dirs_by_depth.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in dirs_by_depth {
        let _ = fs::remove_dir(&dir);
    }

    let agent_exe = install_dir.join(agent_binary_name());
    let agent_old = rinstaller_platform::windows::rinst_old_path(&agent_exe);
    if agent_old.exists() {
        let _ = fs::remove_file(&agent_old);
    }
    remove_install_dir(install_dir, &agent_exe)?;

    ui.on_stage(UiStage::Complete, "");
    ui.on_complete(&format!("{} has been uninstalled", receipt.app_name));
    Ok(())
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Best-effort, HTTPS-only submission of optional uninstall feedback (no PII, 3s timeout).
pub fn submit_uninstall_feedback(install_dir: &Path, reason: Option<&str>, note: &str) {
    let reason_clean = reason.map(str::trim).filter(|s| !s.is_empty());
    let note_clean = note.trim();
    if reason_clean.is_none() && note_clean.is_empty() {
        return;
    }

    let Ok(receipt) = InstallReceipt::load(&receipt_path(install_dir)) else {
        return;
    };
    let Some(url) = receipt.feedback_submit_url.as_deref() else {
        return;
    };
    if !url.starts_with("https://") {
        return;
    }

    let reason_bounded: String = reason_clean.unwrap_or("").chars().take(120).collect();
    let note_bounded: String = note_clean.chars().take(1000).collect();
    let version_str = receipt.version.to_string();

    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(3))
        .build();

    if url.contains("docs.google.com/forms") {
        // Supports template placeholders like ?entry.111={reason}&entry.222={note}
        let filled = url
            .replace("{reason}", &percent_encode(&reason_bounded))
            .replace("{note}", &percent_encode(&note_bounded))
            .replace("{version}", &percent_encode(&version_str))
            .replace("{os}", std::env::consts::OS);
        let (base, query) = filled.split_once('?').unwrap_or((&filled, ""));
        if query.is_empty() {
            let _ = agent
                .post(base)
                .set("User-Agent", "rInstaller/0.1")
                .send_form(&[
                    ("reason", reason_bounded.as_str()),
                    ("note", note_bounded.as_str()),
                    ("version", version_str.as_str()),
                    ("os", std::env::consts::OS),
                ]);
        } else {
            let _ = agent
                .post(base)
                .set("User-Agent", "rInstaller/0.1")
                .set("Content-Type", "application/x-www-form-urlencoded")
                .send_string(query);
        }
    } else {
        let payload = serde_json::json!({
            "app_id": receipt.app_id,
            "app_name": receipt.app_name,
            "version": version_str,
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "reason": reason_bounded,
            "note": note_bounded,
        });
        let _ = agent
            .post(url)
            .set("User-Agent", "rInstaller/0.1")
            .set("Content-Type", "application/json")
            .send_string(&payload.to_string());
    }
}

#[derive(Debug)]
pub struct VerifyReport {
    pub total: usize,
    pub ok: usize,
    pub missing: Vec<InstalledFile>,
    pub corrupted: Vec<InstalledFile>,
    pub corrupted_hashes: Vec<(String, String, String)>,
}

pub fn verify_installation(
    install_dir: &Path,
    ui: &dyn UiBackend,
) -> Result<VerifyReport, Box<dyn std::error::Error>> {
    let r_path = receipt_path(install_dir);
    let mut receipt = InstallReceipt::load(&r_path)?;
    ui.on_stage(
        UiStage::Verifying,
        "Checking installed file SHA-256 checksums",
    );

    let mut report = VerifyReport {
        total: receipt.files.len(),
        ok: 0,
        missing: Vec::new(),
        corrupted: Vec::new(),
        corrupted_hashes: Vec::new(),
    };

    let total_bytes: u64 = receipt.files.iter().map(|f| f.size).sum();
    let mut bytes_done = 0u64;
    let started = Instant::now();

    for (idx, file) in receipt.files.iter().enumerate() {
        validate_relative_path(&file.path)?;
        ui.on_progress((idx + 1) as u64, receipt.files.len() as u64, &file.path);
        let disk_path = install_dir.join(&file.path);
        let state = if !disk_path.exists() {
            report.missing.push(file.clone());
            ui.on_log(&UiLogLine {
                stage: UiStage::Verifying,
                message: format!("MISSING {}", file.path),
            });
            FileTransferState::Mismatch
        } else {
            let (actual_sha, actual_size) = sha256_file(&disk_path)?;
            bytes_done = bytes_done.saturating_add(actual_size);
            if actual_sha == file.sha256 {
                report.ok += 1;
                FileTransferState::Verified
            } else {
                report.corrupted.push(file.clone());
                report
                    .corrupted_hashes
                    .push((file.path.clone(), file.sha256.clone(), actual_sha));
                ui.on_log(&UiLogLine {
                    stage: UiStage::Verifying,
                    message: format!("MISMATCH {} (expected {})", file.path, &file.sha256[..8]),
                });
                FileTransferState::Mismatch
            }
        };

        let elapsed = started.elapsed().as_secs_f64().max(0.001);
        let speed = bytes_done as f64 / elapsed;
        let eta = if speed > 0.0 && total_bytes > bytes_done {
            Some(((total_bytes - bytes_done) as f64 / speed) as u64)
        } else {
            Some(0)
        };
        ui.on_progress_detail(&UiProgressDetail {
            current_bytes: bytes_done,
            total_bytes,
            files_done: idx + 1,
            total_files: receipt.files.len(),
            speed_bytes_per_sec: speed,
            eta_seconds: eta,
            active_items: vec![FileTransferStatus {
                path: file.path.clone(),
                bytes_done: file.size,
                bytes_total: file.size,
                state,
            }],
        });
    }

    receipt.last_verified_at = Some(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    );
    receipt.last_verify_ok = Some(report.missing.is_empty() && report.corrupted.is_empty());
    let _ = receipt.save(&r_path);

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_recovers_interrupted_reinstall_without_touching_user_files() {
        let base = std::env::temp_dir().join(format!("rinst_journal_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join(".staging/.backup")).unwrap();

        // Pre-existing user file & old app file
        fs::write(base.join("user_notes.txt"), "keep me").unwrap();
        fs::write(base.join("app.exe"), "new-corrupted-partial").unwrap();
        fs::write(base.join(".staging/.backup/app.exe"), "old-working-v1").unwrap();
        // Newly added file during interrupted install
        fs::create_dir_all(base.join("sub")).unwrap();
        fs::write(base.join("sub/extra.dll"), "partial-new").unwrap();

        let mut j = InstallJournal::create(&base).unwrap();
        j.append_pending("app.exe", true).unwrap();
        j.append_done("app.exe").unwrap();
        j.append_pending("sub/extra.dll", false).unwrap();
        drop(j);

        recover_interrupted_install(&base).unwrap();

        assert_eq!(
            fs::read_to_string(base.join("app.exe")).unwrap(),
            "old-working-v1"
        );
        assert_eq!(
            fs::read_to_string(base.join("user_notes.txt")).unwrap(),
            "keep me"
        );
        assert!(!base.join("sub/extra.dll").exists());
        assert!(!base.join("sub").exists());
        assert!(!journal_path(&base).exists());
        assert!(!base.join(".staging").exists());

        let _ = fs::remove_dir_all(&base);
    }
}
