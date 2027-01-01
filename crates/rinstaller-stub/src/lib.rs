pub mod installer;
pub mod updater;

#[cfg(feature = "gui")]
pub mod gui_bridge {
    use std::fs::File;
    use std::io::{BufReader, Read, Seek, SeekFrom};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, mpsc::Sender};

    use rinstaller_core::crypto::key_fingerprint;
    use rinstaller_core::manifest::{
        AppManifest, EMBEDDED_MANIFEST_REL_PATH, FileKind, InstallScope,
    };
    use rinstaller_core::receipt::InstallReceipt;
    use rinstaller_core::rpkg::{SfxFooter, decompress_and_verify_chunk, read_rpkg_index};
    use rinstaller_platform::{
        PlatformError, is_elevated, pick_install_directory, resolve_paths, run_elevated_and_wait,
    };
    use rinstaller_ui::gui::{
        AppMode, FilePreviewItem, GuiAction, GuiAppContext, GuiEvent, InstallerWizard,
    };
    use rinstaller_ui::{FileTransferState, UiBackend, UiLogLine, UiProgressDetail, UiStage};

    use crate::installer::{
        InstallOptions, install_from_sfx_with_options, receipt_path, submit_uninstall_feedback,
        uninstall, verify_installation,
    };
    use crate::updater::{apply_update, check_update, repair_installation, rollback_installation};

    pub fn format_bytes_label(bytes: u64) -> String {
        if bytes >= 1024 * 1024 {
            format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
        } else if bytes >= 1024 {
            format!("{} KB", bytes / 1024)
        } else {
            format!("{bytes} B")
        }
    }

    pub fn short_sha_label(sha: &str) -> String {
        if sha.len() >= 12 {
            format!("sha256:{}…{}", &sha[..4], &sha[sha.len() - 4..])
        } else {
            format!("sha256:{sha}")
        }
    }

    pub fn file_kind_label(kind: FileKind) -> String {
        match kind {
            FileKind::Binary => "BINARY".into(),
            FileKind::Library => "LIBRARY".into(),
            FileKind::Resource => "RESOURCE".into(),
        }
    }

    pub struct GuiUiBackend {
        pub tx: Sender<GuiEvent>,
    }

    impl UiBackend for GuiUiBackend {
        fn on_stage(&self, stage: UiStage, detail: &str) {
            let _ = self.tx.send(GuiEvent::Stage(stage, detail.into()));
        }
        fn on_progress(&self, current: u64, total: u64, item: &str) {
            let _ = self
                .tx
                .send(GuiEvent::Progress(current, total, item.into()));
        }
        fn on_progress_detail(&self, detail: &UiProgressDetail) {
            let _ = self.tx.send(GuiEvent::ProgressDetail(detail.clone()));
            for item in &detail.active_items {
                let _ = self
                    .tx
                    .send(GuiEvent::FileState(item.path.clone(), item.state));
            }
        }
        fn on_log(&self, line: &UiLogLine) {
            let _ = self.tx.send(GuiEvent::Log(format!(
                "[{}] {}",
                line.stage.label(),
                line.message
            )));
        }
        fn confirm(&self, _prompt: &str) -> bool {
            true
        }
        fn on_complete(&self, summary: &str) {
            let _ = self.tx.send(GuiEvent::Complete(summary.into()));
        }
        fn on_error(&self, err: &str) {
            let _ = self.tx.send(GuiEvent::Error(err.into()));
        }
    }

    pub fn build_context_from_sfx(
        exe: &Path,
        footer: &SfxFooter,
    ) -> Result<GuiAppContext, Box<dyn std::error::Error>> {
        let mut reader = BufReader::new(File::open(exe)?);
        let (_, entries) = read_rpkg_index(&mut reader, footer.payload_offset)?;
        let manifest_entry = entries
            .iter()
            .find(|e| e.path == EMBEDDED_MANIFEST_REL_PATH)
            .ok_or("missing embedded app manifest in SFX payload")?
            .clone();
        let tmp_manifest =
            std::env::temp_dir().join(format!("rinst_gui_manifest_{}.json", std::process::id()));
        reader.seek(SeekFrom::Start(manifest_entry.offset))?;
        let mut chunk = vec![0u8; manifest_entry.compressed_size as usize];
        reader.read_exact(&mut chunk)?;
        decompress_and_verify_chunk(&chunk, &manifest_entry, &tmp_manifest)?;
        let manifest_json = std::fs::read_to_string(&tmp_manifest)?;
        let _ = std::fs::remove_file(&tmp_manifest);
        let m: AppManifest = serde_json::from_str(&manifest_json)?;

        let paths = resolve_paths(&m.app.id, &m.app.name, m.install.default_scope)?;
        let extract_bytes: u64 = entries.iter().map(|e| e.size).sum();
        let files: Vec<FilePreviewItem> = entries
            .iter()
            .filter(|e| e.path != EMBEDDED_MANIFEST_REL_PATH)
            .map(|e| FilePreviewItem {
                path: e.path.clone(),
                sha256_short: short_sha_label(&e.sha256),
                size_label: format_bytes_label(e.size),
                kind_label: file_kind_label(e.kind),
                state: FileTransferState::Queued,
            })
            .collect();

        let repo_url = m
            .updater
            .as_ref()
            .map(|u| format!("github.com/{}", u.repo))
            .or_else(|| m.app.homepage.clone())
            .unwrap_or_else(|| "github.com".into());

        let key_fp = m
            .updater
            .as_ref()
            .and_then(|u| u.public_key.as_deref())
            .and_then(key_fingerprint);

        let available_channels = m
            .updater
            .as_ref()
            .map(|u| u.configured_channels())
            .unwrap_or_else(|| vec!["stable".into()]);

        let app_icon_bytes = m.package.icon.as_deref().and_then(|icon_rel| {
            let norm = icon_rel.replace('\\', "/");
            let entry = entries.iter().find(|e| e.path == norm)?.clone();
            let tmp_icon =
                std::env::temp_dir().join(format!("rinst_gui_icon_{}", std::process::id()));
            reader.seek(SeekFrom::Start(entry.offset)).ok()?;
            let mut buf = vec![0u8; entry.compressed_size as usize];
            reader.read_exact(&mut buf).ok()?;
            decompress_and_verify_chunk(&buf, &entry, &tmp_icon).ok()?;
            let bytes = std::fs::read(&tmp_icon).ok();
            let _ = std::fs::remove_file(&tmp_icon);
            bytes
        });

        let legal = m.legal.unwrap_or_default();
        let feedback_enabled = m.uninstall_feedback.as_ref().is_some_and(|f| f.enabled);
        let feedback_reasons = if feedback_enabled {
            m.uninstall_feedback
                .map(|f| f.reasons)
                .filter(|r| !r.is_empty())
                .unwrap_or_else(|| {
                    vec![
                        "Switching to another tool".into(),
                        "Performance or stability".into(),
                        "Disk or memory usage".into(),
                        "Temporary or test install".into(),
                    ]
                })
        } else {
            Vec::new()
        };

        Ok(GuiAppContext {
            app_name: m.app.name,
            app_id: m.app.id,
            app_icon_bytes,
            version: m.app.version.to_string(),
            latest_version: None,
            publisher: m
                .app
                .publisher
                .unwrap_or_else(|| "Unknown Publisher".into()),
            license: m.app.license.unwrap_or_else(|| "Proprietary".into()),
            repo_url,
            channel: m.app.release_channel,
            available_channels,
            is_installed: false,
            install_dir: paths.install_dir.to_string_lossy().into_owned(),
            entrypoint: m.package.entrypoint,
            desktop_shortcut: m.install.create_desktop_shortcut,
            menu_shortcut: m.install.create_menu_shortcut,
            add_to_path: m.install.add_to_path,
            bundle_size_label: format_bytes_label(footer.payload_len),
            extract_size_label: format_bytes_label(extract_bytes),
            delta_size_label: "—".into(),
            delta_savings_pct: 0,
            file_count: files.len(),
            unchanged_count: 0,
            queued_count: files.len(),
            key_fingerprint: key_fp,
            last_verified_label: "Not yet installed".into(),
            rollback_version: None,
            rollback_summary: None,
            mismatch_info: None,
            terms_effective_date: legal.terms_effective_date,
            terms_sections: legal.terms_sections,
            privacy_updated_date: legal.privacy_updated_date,
            privacy_contact: legal.privacy_contact,
            privacy_sections: legal.privacy_sections,
            require_legal_acceptance: legal.require_acceptance,
            release_notes: Vec::new(),
            highlights: m.highlights,
            files,
            feedback_enabled,
            feedback_reasons,
            initial_tab: None,
            open_uninstall_on_start: false,
        })
    }

    pub fn build_context_from_receipt(
        install_dir: &Path,
    ) -> Result<GuiAppContext, Box<dyn std::error::Error>> {
        let receipt = InstallReceipt::load(&receipt_path(install_dir))?;
        let extract_bytes: u64 = receipt.files.iter().map(|f| f.size).sum();
        let files: Vec<FilePreviewItem> = receipt
            .files
            .iter()
            .map(|f| FilePreviewItem {
                path: f.path.clone(),
                sha256_short: short_sha_label(&f.sha256),
                size_label: format_bytes_label(f.size),
                kind_label: file_kind_label(f.kind),
                state: if receipt.last_verify_ok == Some(true) {
                    FileTransferState::Verified
                } else {
                    FileTransferState::Queued
                },
            })
            .collect();

        let repo_url = receipt
            .updater
            .as_ref()
            .map(|u| format!("github.com/{}", u.repo))
            .or_else(|| receipt.homepage.clone())
            .unwrap_or_else(|| "github.com".into());

        let key_fp = receipt
            .updater
            .as_ref()
            .and_then(|u| u.public_key.as_deref())
            .and_then(key_fingerprint);

        let available_channels = receipt
            .updater
            .as_ref()
            .map(|u| u.configured_channels())
            .unwrap_or_else(|| vec!["stable".into()]);

        let (rollback_version, rollback_summary) = match &receipt.rollback {
            Some(rb) => (
                Some(format!("v{}", rb.version)),
                Some(format!(
                    "Snapshot • {} • Ready",
                    format_bytes_label(rb.size_bytes)
                )),
            ),
            None => (None, None),
        };

        let last_verified_label = match receipt.last_verified_at {
            Some(ts) => format!("Verified (UNIX {ts})"),
            None => "Not yet verified".into(),
        };

        let feedback_enabled = receipt.feedback_enabled;
        let feedback_reasons = if feedback_enabled {
            if receipt.feedback_reasons.is_empty() {
                vec![
                    "Switching to another tool".into(),
                    "Performance or stability".into(),
                    "Disk or memory usage".into(),
                    "Temporary or test install".into(),
                ]
            } else {
                receipt.feedback_reasons.clone()
            }
        } else {
            Vec::new()
        };

        Ok(GuiAppContext {
            app_name: receipt.app_name,
            app_id: receipt.app_id,
            app_icon_bytes: None,
            version: receipt.version.to_string(),
            latest_version: None,
            publisher: receipt
                .publisher
                .unwrap_or_else(|| "Unknown Publisher".into()),
            license: receipt.license.unwrap_or_else(|| "Proprietary".into()),
            repo_url,
            channel: receipt.channel,
            available_channels,
            is_installed: true,
            install_dir: receipt.install_dir,
            entrypoint: receipt.entrypoint,
            desktop_shortcut: !receipt.shortcuts.is_empty(),
            menu_shortcut: !receipt.shortcuts.is_empty(),
            add_to_path: !receipt.path_entries.is_empty(),
            bundle_size_label: format_bytes_label(
                receipt.bundle_size_bytes.unwrap_or(extract_bytes),
            ),
            extract_size_label: format_bytes_label(extract_bytes),
            delta_size_label: "—".into(),
            delta_savings_pct: 0,
            file_count: files.len(),
            unchanged_count: files.len(),
            queued_count: 0,
            key_fingerprint: key_fp,
            last_verified_label,
            rollback_version,
            rollback_summary,
            mismatch_info: None,
            terms_effective_date: None,
            terms_sections: Vec::new(),
            privacy_updated_date: None,
            privacy_contact: None,
            privacy_sections: Vec::new(),
            require_legal_acceptance: false,
            release_notes: Vec::new(),
            highlights: receipt.highlights,
            files,
            feedback_enabled,
            feedback_reasons,
            initial_tab: None,
            open_uninstall_on_start: false,
        })
    }

    fn spawn_installed_app(dir: &Path, entrypoint: &str) {
        let mut target = dir.join(entrypoint);
        if cfg!(target_os = "windows") && !target.exists() && target.extension().is_none() {
            target = target.with_extension("exe");
        }
        if target.exists() {
            let _ = std::process::Command::new(&target).current_dir(dir).spawn();
        }
    }

    pub fn launch_installer_gui(
        ctx: GuiAppContext,
        exe: PathBuf,
        sfx_footer: SfxFooter,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let app_id = ctx.app_id.clone();
        let app_name = ctx.app_name.clone();
        let entrypoint = ctx.entrypoint.clone();
        let chosen_dir = Arc::new(Mutex::new(PathBuf::from(&ctx.install_dir)));
        let cancel_flag = Arc::new(AtomicBool::new(false));

        InstallerWizard::run(AppMode::Installer, ctx, move |action, tx| {
            if matches!(action, GuiAction::LaunchApp) {
                if let Ok(guard) = chosen_dir.lock() {
                    spawn_installed_app(&guard, &entrypoint);
                }
                return;
            }
            if matches!(action, GuiAction::CancelInstall) {
                cancel_flag.store(true, Ordering::SeqCst);
                return;
            }
            let exe = exe.clone();
            let footer = sfx_footer.clone();
            let app_id = app_id.clone();
            let app_name = app_name.clone();
            let chosen_dir = Arc::clone(&chosen_dir);
            let cancel_flag = Arc::clone(&cancel_flag);
            std::thread::spawn(move || {
                let backend = GuiUiBackend { tx: tx.clone() };
                let res: Result<(), Box<dyn std::error::Error>> = (|| match action {
                    GuiAction::ResolveDefaultDir { scope } => {
                        if let Ok(paths) = resolve_paths(&app_id, &app_name, scope) {
                            let _ = tx.send(GuiEvent::InstallDirSelected(Some(
                                paths.install_dir.to_string_lossy().into_owned(),
                            )));
                        }
                        Ok(())
                    }
                    GuiAction::BrowseInstallDir { current_dir, scope } => {
                        let fallback = resolve_paths(&app_id, &app_name, scope)
                            .map(|p| p.install_dir)
                            .unwrap_or_else(|_| PathBuf::from(&current_dir));
                        let initial = if !current_dir.trim().is_empty() {
                            PathBuf::from(&current_dir)
                        } else {
                            fallback
                        };
                        let picked = pick_install_directory(&initial)
                            .map(|p| p.to_string_lossy().into_owned());
                        let _ = tx.send(GuiEvent::InstallDirSelected(picked));
                        Ok(())
                    }
                    GuiAction::Install {
                        scope,
                        install_dir,
                        desktop_shortcut,
                        menu_shortcut,
                        add_to_path,
                    } => {
                        let dir_path = PathBuf::from(&install_dir);
                        if let Ok(mut guard) = chosen_dir.lock() {
                            *guard = dir_path.clone();
                        }
                        cancel_flag.store(false, Ordering::SeqCst);
                        if (cfg!(target_os = "windows") || cfg!(target_os = "linux"))
                            && scope == InstallScope::Machine
                            && !is_elevated()
                        {
                            backend.on_stage(
                                UiStage::Preflight,
                                "Requesting Administrator privileges...",
                            );
                            let desktop_s = desktop_shortcut.to_string();
                            let menu_s = menu_shortcut.to_string();
                            let path_s = add_to_path.to_string();
                            let _ = tx.send(GuiEvent::ElevationActive(true));
                            let elev_res = run_elevated_and_wait(
                                &exe,
                                &[
                                    "--silent",
                                    "--accept-terms",
                                    "install",
                                    "--system",
                                    "--dir",
                                    &install_dir,
                                    "--desktop",
                                    &desktop_s,
                                    "--menu",
                                    &menu_s,
                                    "--path",
                                    &path_s,
                                ],
                            );
                            let _ = tx.send(GuiEvent::ElevationActive(false));
                            elev_res?;
                            if !receipt_path(&dir_path).exists() {
                                return Err(PlatformError::ElevationDenied(
                                    "Administrator permission (UAC) was denied or installation did not complete."
                                        .into(),
                                )
                                .into());
                            }
                            backend.on_stage(UiStage::Complete, "");
                            backend.on_complete(&format!("{app_name} installed to {install_dir}"));
                            Ok(())
                        } else {
                            install_from_sfx_with_options(
                                &exe,
                                &footer,
                                InstallOptions {
                                    scope_override: Some(scope),
                                    install_dir_override: Some(dir_path),
                                    desktop_shortcut: Some(desktop_shortcut),
                                    menu_shortcut: Some(menu_shortcut),
                                    add_to_path: Some(add_to_path),
                                    accept_terms: true,
                                    silent: true,
                                    cancel_flag: Some(Arc::clone(&cancel_flag)),
                                },
                                &backend,
                            )
                        }
                    }
                    GuiAction::LaunchApp => Ok(()),
                    _ => Err("action not supported in installer mode".into()),
                })();

                if let Err(err) = res {
                    if cancel_flag.load(Ordering::SeqCst) {
                        let _ = tx.send(GuiEvent::Cancelled(
                            "Installation cancelled and partial files removed".into(),
                        ));
                    } else if matches!(
                        err.downcast_ref::<PlatformError>(),
                        Some(PlatformError::ElevationDenied(_))
                    ) {
                        let _ = tx.send(GuiEvent::ElevationDenied(err.to_string()));
                    } else {
                        let _ = tx.send(GuiEvent::Error(err.to_string()));
                    }
                }
            });
        })?;
        Ok(())
    }

    pub fn launch_control_gui(
        ctx: GuiAppContext,
        install_dir: PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let entrypoint = ctx.entrypoint.clone();

        InstallerWizard::run(AppMode::ControlUtility, ctx, move |action, tx| {
            if matches!(action, GuiAction::LaunchApp) {
                spawn_installed_app(&install_dir, &entrypoint);
                return;
            }
            let install_dir = install_dir.clone();
            std::thread::spawn(move || {
                let backend = GuiUiBackend { tx: tx.clone() };
                let needs_uac = || -> bool {
                    (cfg!(target_os = "windows") || cfg!(target_os = "linux"))
                        && !is_elevated()
                        && InstallReceipt::load(&receipt_path(&install_dir))
                            .is_ok_and(|r| r.scope == InstallScope::Machine)
                };
                let run_elevated_subcmd =
                    |subcmd: &str, msg: &str| -> Result<(), Box<dyn std::error::Error>> {
                        backend.on_stage(
                            UiStage::Preflight,
                            "Requesting Administrator privileges (UAC)...",
                        );
                        let exe = std::env::current_exe()?;
                        let dir_str = install_dir.to_string_lossy().into_owned();
                        run_elevated_and_wait(&exe, &["--silent", "--dir", &dir_str, subcmd])?;
                        backend.on_stage(UiStage::Complete, "");
                        backend.on_complete(msg);
                        Ok(())
                    };

                let res: Result<(), Box<dyn std::error::Error>> = (|| match action {
                    GuiAction::CheckUpdates { channel } => {
                        let r_path = receipt_path(&install_dir);
                        let mut receipt = InstallReceipt::load(&r_path)?;
                        receipt.channel = channel.clone();
                        let _ = receipt.save(&r_path);

                        let check = check_update(&install_dir, None)?;
                        let total = check.plan.total_compressed_bytes().max(1);
                        let delta = check.plan.download_compressed_bytes();
                        let savings =
                            (((total.saturating_sub(delta)) * 100) / total).min(100) as u8;
                        let files: Vec<FilePreviewItem> = check
                            .plan
                            .download
                            .iter()
                            .map(|f| FilePreviewItem {
                                path: f.path.clone(),
                                sha256_short: short_sha_label(&f.sha256),
                                size_label: format_bytes_label(f.size),
                                kind_label: file_kind_label(f.kind),
                                state: FileTransferState::Queued,
                            })
                            .collect();
                        let _ = tx.send(GuiEvent::UpdateCheckReady {
                            channel,
                            latest_version: if check.update_available {
                                Some(check.release.version.to_string())
                            } else {
                                None
                            },
                            delta_size_label: format_bytes_label(delta),
                            delta_savings_pct: savings,
                            queued_count: check.plan.download.len(),
                            unchanged_count: check.plan.unchanged.len(),
                            release_notes: check.release.release_notes,
                            highlights: Vec::new(),
                            files,
                        });
                        Ok(())
                    }
                    GuiAction::Update => {
                        if needs_uac() {
                            run_elevated_subcmd("update", "Update completed")
                        } else {
                            apply_update(&install_dir, None, &backend)
                        }
                    }
                    GuiAction::Verify => {
                        let report = verify_installation(&install_dir, &backend)?;
                        if let Some((p, exp, act)) = report.corrupted_hashes.first() {
                            let _ = tx.send(GuiEvent::Mismatch {
                                path: p.clone(),
                                expected: short_sha_label(exp),
                                actual: short_sha_label(act),
                            });
                        }
                        let _ = tx.send(GuiEvent::Complete(format!(
                            "Verified {} files: {} OK, {} missing, {} corrupted",
                            report.total,
                            report.ok,
                            report.missing.len(),
                            report.corrupted.len()
                        )));
                        Ok(())
                    }
                    GuiAction::Repair => {
                        if needs_uac() {
                            run_elevated_subcmd("repair", "Repair completed")
                        } else {
                            repair_installation(&install_dir, None, &backend)
                        }
                    }
                    GuiAction::Rollback => {
                        if needs_uac() {
                            run_elevated_subcmd("rollback", "Rollback completed")
                        } else {
                            rollback_installation(&install_dir, &backend)
                        }
                    }
                    GuiAction::Uninstall {
                        feedback_reason,
                        feedback_note,
                    } => {
                        submit_uninstall_feedback(
                            &install_dir,
                            feedback_reason.as_deref(),
                            &feedback_note,
                        );
                        if needs_uac() {
                            run_elevated_subcmd("uninstall", "Uninstall completed")
                        } else {
                            uninstall(&install_dir, &backend)
                        }
                    }
                    GuiAction::LaunchApp => Ok(()),
                    GuiAction::Install { .. }
                    | GuiAction::BrowseInstallDir { .. }
                    | GuiAction::ResolveDefaultDir { .. }
                    | GuiAction::CancelInstall => {
                        Err("install action not supported in control utility mode".into())
                    }
                })();

                if let Err(err) = res {
                    let _ = tx.send(GuiEvent::Error(err.to_string()));
                }
            });
        })?;
        Ok(())
    }
}
