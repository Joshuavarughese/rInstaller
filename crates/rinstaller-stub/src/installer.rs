use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rinstaller_core::crypto::sha256_file;
use rinstaller_core::manifest::{AppManifest, EMBEDDED_MANIFEST_REL_PATH, InstallScope};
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
use rinstaller_ui::{UiBackend, UiStage};

pub fn receipt_path(install_dir: &Path) -> PathBuf {
    install_dir.join(".rinstaller").join(RECEIPT_FILENAME)
}

pub fn agent_binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "rinstaller-agent.exe"
    } else {
        "rinstaller-agent"
    }
}

pub fn install_from_sfx(
    sfx_exe: &Path,
    footer: &SfxFooter,
    scope_override: Option<InstallScope>,
    ui: &dyn UiBackend,
) -> Result<(), Box<dyn std::error::Error>> {
    ui.on_stage(UiStage::Preflight, "Reading embedded application manifest");

    let mut sfx_file = BufReader::new(File::open(sfx_exe)?);
    let (_, entries) = read_rpkg_index(&mut sfx_file, footer.payload_offset)?;

    let manifest_entry = entries
        .iter()
        .find(|e| e.path == EMBEDDED_MANIFEST_REL_PATH)
        .ok_or("SFX payload is missing embedded app-manifest.json")?
        .clone();

    // Decompress & verify the embedded manifest in memory via a temp file
    let tmp_manifest = std::env::temp_dir().join(format!("rinst_manifest_{}.json", std::process::id()));
    sfx_file.seek(SeekFrom::Start(manifest_entry.offset))?;
    let mut chunk = vec![0u8; manifest_entry.compressed_size as usize];
    sfx_file.read_exact(&mut chunk)?;
    decompress_and_verify_chunk(&chunk, &manifest_entry, &tmp_manifest)?;
    let manifest_json = fs::read_to_string(&tmp_manifest)?;
    let _ = fs::remove_file(&tmp_manifest);
    let app_manifest: AppManifest = serde_json::from_str(&manifest_json)?;

    let scope = scope_override.unwrap_or(app_manifest.install.default_scope);
    let paths = resolve_paths(&app_manifest.app.id, &app_manifest.app.name, scope)?;

    if !ui.confirm(&format!(
        "Install {} v{} to {}?",
        app_manifest.app.name,
        app_manifest.app.version,
        paths.install_dir.display()
    )) {
        return Err("installation cancelled by user".into());
    }

    let staging_dir = paths.install_dir.join(".staging");
    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)?;
    }
    fs::create_dir_all(&staging_dir)?;

    ui.on_stage(
        UiStage::Extracting,
        &format!("Extracting {} files with SHA-256 verification", entries.len()),
    );
    let extracted = extract_rpkg_all(&mut sfx_file, footer.payload_offset, &staging_dir)?;

    ui.on_stage(UiStage::Installing, &paths.install_dir.display().to_string());
    let total = extracted.len() as u64;
    let mut installed_files = Vec::with_capacity(extracted.len());

    for (idx, entry) in extracted.iter().enumerate() {
        ui.on_progress((idx + 1) as u64, total, &entry.path);
        let src = staging_dir.join(&entry.path);
        let dst = paths.install_dir.join(&entry.path);
        replace_binary(&dst, &src)?;
        installed_files.push(InstalledFile {
            path: entry.path.clone(),
            sha256: entry.sha256.clone(),
            size: entry.size,
            executable: entry.executable,
        });
    }
    let _ = fs::remove_dir_all(&staging_dir);

    // Install standalone rinstaller-agent by copying the stub prefix (without SFX payload)
    let agent_path = paths.install_dir.join(agent_binary_name());
    copy_stub_prefix(sfx_exe, footer.payload_offset, &agent_path)?;

    ui.on_stage(UiStage::Registering, "Creating shortcuts and OS entries");
    let entrypoint_path = paths.install_dir.join(&app_manifest.package.entrypoint);
    let icon_path = app_manifest
        .package
        .icon
        .as_ref()
        .map(|i| paths.install_dir.join(i))
        .filter(|p| p.exists());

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
        add_to_path: app_manifest.install.add_to_path,
        create_desktop_shortcut: app_manifest.install.create_desktop_shortcut,
        create_menu_shortcut: app_manifest.install.create_menu_shortcut,
    };
    let artifacts = register_app(&reg, &paths)?;

    let installed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let receipt = InstallReceipt {
        schema_version: RECEIPT_SCHEMA_VERSION,
        app_id: app_manifest.app.id,
        app_name: app_manifest.app.name.clone(),
        version: app_manifest.app.version.clone(),
        scope,
        install_dir: paths.install_dir.to_string_lossy().into_owned(),
        entrypoint: app_manifest.package.entrypoint,
        installed_at,
        files: installed_files,
        shortcuts: artifacts.shortcuts,
        symlinks: artifacts.symlinks,
        registry_keys: artifacts.registry_keys,
        path_entries: artifacts.path_entries,
        updater: app_manifest.updater,
    };
    receipt.save(&receipt_path(&paths.install_dir))?;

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
    for (idx, file) in receipt.files.iter().enumerate() {
        ui.on_progress((idx + 1) as u64, total, &file.path);
        let target = install_dir.join(&file.path);
        if target.exists() {
            let _ = fs::remove_file(&target);
        }
    }

    let _ = fs::remove_file(&r_path);
    remove_install_dir(install_dir)?;

    ui.on_stage(UiStage::Complete, "");
    ui.on_complete(&format!("{} has been uninstalled", receipt.app_name));
    Ok(())
}

#[derive(Debug)]
pub struct VerifyReport {
    pub total: usize,
    pub ok: usize,
    pub missing: Vec<InstalledFile>,
    pub corrupted: Vec<InstalledFile>,
}

pub fn verify_installation(
    install_dir: &Path,
    ui: &dyn UiBackend,
) -> Result<VerifyReport, Box<dyn std::error::Error>> {
    let receipt = InstallReceipt::load(&receipt_path(install_dir))?;
    ui.on_stage(UiStage::Verifying, "Checking installed file SHA-256 checksums");

    let mut report = VerifyReport {
        total: receipt.files.len(),
        ok: 0,
        missing: Vec::new(),
        corrupted: Vec::new(),
    };

    for (idx, file) in receipt.files.iter().enumerate() {
        ui.on_progress((idx + 1) as u64, receipt.files.len() as u64, &file.path);
        let disk_path = install_dir.join(&file.path);
        if !disk_path.exists() {
            report.missing.push(file.clone());
            continue;
        }
        let (actual_sha, _) = sha256_file(&disk_path)?;
        if actual_sha == file.sha256 {
            report.ok += 1;
        } else {
            report.corrupted.push(file.clone());
        }
    }

    Ok(report)
}
