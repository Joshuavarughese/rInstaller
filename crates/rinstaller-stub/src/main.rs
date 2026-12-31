mod installer;
mod updater;

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use rinstaller_core::manifest::InstallScope;
use rinstaller_core::rpkg::read_sfx_footer;
use rinstaller_ui::{CliUi, UiBackend};

use crate::installer::{install_from_sfx, uninstall, verify_installation};
use crate::updater::{UpdateCheckJson, apply_update, check_update, repair_installation};

#[derive(Parser)]
#[command(name = "rinstaller-stub", version, about = "rInstaller runtime (installer, uninstaller, incremental updater)")]
struct Cli {
    /// Run non-interactively without prompts.
    #[arg(long, global = true)]
    silent: bool,

    /// Accept Terms & Conditions and Privacy Policy non-interactively.
    #[arg(long, global = true)]
    accept_terms: bool,

    /// Launch the Bold Modular GUI in interactive preview mode.
    #[arg(long, global = true)]
    demo: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Install from the embedded SFX payload.
    Install {
        /// Install machine-wide (requires elevated privileges).
        #[arg(long)]
        system: bool,
    },
    /// Uninstall the application.
    Uninstall {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Verify installed files against SHA-256 checksums in install-receipt.json.
    Verify {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Repair missing or corrupted files by downloading only those files from GitHub Releases.
    Repair {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        target: Option<String>,
    },
    /// Check GitHub Releases for an available update.
    CheckUpdate {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Incrementally update the application from GitHub Releases.
    Update {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        target: Option<String>,
    },
}

fn default_install_dir(exe: &std::path::Path) -> PathBuf {
    exe.parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn main() {
    let cli = Cli::parse();
    let ui = CliUi::new(cli.silent);

    if let Err(err) = run(cli, &ui) {
        ui.on_error(&err.to_string());
        std::process::exit(1);
    }
}

fn run(cli: Cli, ui: &dyn UiBackend) -> Result<(), Box<dyn std::error::Error>> {
    let exe = std::env::current_exe()?;

    #[cfg(feature = "gui")]
    if cli.demo && !cli.silent {
        return launch_demo_gui();
    }

    match cli.command {
        None => {
            if let Some(footer) = read_sfx_footer(&exe)? {
                #[cfg(feature = "gui")]
                if !cli.silent {
                    let ctx = build_context_from_sfx(&exe, &footer)?;
                    return launch_live_gui(ctx, exe, Some(footer));
                }
                install_from_sfx(&exe, &footer, None, cli.accept_terms, cli.silent, ui)?;
            } else {
                #[cfg(feature = "gui")]
                if !cli.silent {
                    let install_dir = default_install_dir(&exe);
                    if installer::receipt_path(&install_dir).exists() {
                        let ctx = build_context_from_receipt(&install_dir)?;
                        return launch_live_gui(ctx, exe, None);
                    }
                    return launch_demo_gui();
                }
                println!(
                    "rinstaller-agent: no SFX payload attached. Run with --help for subcommands (uninstall, verify, repair, check-update, update)."
                );
            }
        }
        Some(Commands::Install { system }) => {
            let footer = read_sfx_footer(&exe)?
                .ok_or("no embedded SFX payload found in this executable")?;
            let scope = if system {
                Some(InstallScope::Machine)
            } else {
                None
            };
            install_from_sfx(&exe, &footer, scope, cli.accept_terms, cli.silent, ui)?;
        }
        Some(Commands::Uninstall { dir }) => {
            let install_dir = dir.unwrap_or_else(|| default_install_dir(&exe));
            uninstall(&install_dir, ui)?;
        }
        Some(Commands::Verify { dir }) => {
            let install_dir = dir.unwrap_or_else(|| default_install_dir(&exe));
            let report = verify_installation(&install_dir, ui)?;
            println!(
                "Verified {} files: {} OK, {} missing, {} corrupted",
                report.total,
                report.ok,
                report.missing.len(),
                report.corrupted.len()
            );
            if !report.missing.is_empty() || !report.corrupted.is_empty() {
                std::process::exit(2);
            }
        }
        Some(Commands::Repair { dir, target }) => {
            let install_dir = dir.unwrap_or_else(|| default_install_dir(&exe));
            repair_installation(&install_dir, target.as_deref(), ui)?;
        }
        Some(Commands::CheckUpdate { dir, target, json }) => {
            let install_dir = dir.unwrap_or_else(|| default_install_dir(&exe));
            let res = check_update(&install_dir, target.as_deref())?;
            if json {
                let out = UpdateCheckJson {
                    update_available: res.update_available,
                    current_version: res.receipt.version.to_string(),
                    latest_version: res.release.version.to_string(),
                    download_bytes: res.plan.download_compressed_bytes(),
                    total_bytes: res.plan.total_compressed_bytes(),
                    changed_files: res.plan.download.len(),
                    unchanged_files: res.plan.unchanged.len(),
                    release_notes: res.release.release_notes,
                };
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else if res.update_available {
                println!(
                    "Update available: v{} -> v{} ({} changed files, {} bytes to download / {} total)",
                    res.receipt.version,
                    res.release.version,
                    res.plan.download.len(),
                    res.plan.download_compressed_bytes(),
                    res.plan.total_compressed_bytes()
                );
            } else {
                println!("Up to date (v{}).", res.receipt.version);
            }
        }
        Some(Commands::Update { dir, target }) => {
            let install_dir = dir.unwrap_or_else(|| default_install_dir(&exe));
            apply_update(&install_dir, target.as_deref(), ui)?;
        }
    }

    Ok(())
}

#[cfg(feature = "gui")]
fn launch_demo_gui() -> Result<(), Box<dyn std::error::Error>> {
    use rinstaller_core::manifest::{HighlightCard, LegalSection, ReleaseNoteItem};
    use rinstaller_ui::{FileTransferState, UiStage};
    use rinstaller_ui::gui::{FilePreviewItem, GuiAction, GuiAppContext, GuiEvent, InstallerWizard};

    let ctx = GuiAppContext {
        app_name: "MyApp".into(),
        app_id: "com.exampledev.myapp".into(),
        app_icon_bytes: None,
        version: "1.2.0".into(),
        latest_version: Some("1.3.0".into()),
        publisher: "Example Dev".into(),
        license: "MIT License".into(),
        repo_url: "github.com/joshuavarughese/rInstaller".into(),
        channel: "stable".into(),
        available_channels: vec!["stable".into()],
        is_installed: false,
        install_dir: "~/.local/share/rinstaller/com.exampledev.myapp".into(),
        entrypoint: "bin/myapp".into(),
        desktop_shortcut: true,
        menu_shortcut: true,
        add_to_path: true,
        bundle_size_label: "18.4 MB".into(),
        extract_size_label: "42.0 MB".into(),
        delta_size_label: "420 KB".into(),
        delta_savings_pct: 97,
        file_count: 16,
        unchanged_count: 14,
        queued_count: 2,
        key_fingerprint: Some("ed25519:9f4a…c21e".into()),
        last_verified_label: "Dec 31, 2026 at 14:00 UTC".into(),
        rollback_version: Some("v1.1.4".into()),
        rollback_summary: Some("Snapshot Dec 04, 2026 • 17.9 MB • Verified".into()),
        mismatch_info: None,
        terms_effective_date: Some("Effective December 31, 2026".into()),
        terms_sections: vec![
            LegalSection {
                title: "1. Grant of License".into(),
                body: "Example Dev grants you a revocable, non-exclusive license to install and operate MyApp v1.2.0 and its rInstaller runtime components.".into(),
            },
            LegalSection {
                title: "2. Integrity & Updates".into(),
                body: "Every staged artifact is verified using SHA-256 checksums and Ed25519 signatures before atomic installation or delta patching.".into(),
            },
        ],
        privacy_updated_date: Some("Last Updated December 31, 2026".into()),
        privacy_contact: Some("privacy@example.dev".into()),
        privacy_sections: vec![
            LegalSection {
                title: "1. Zero Background Telemetry".into(),
                body: "MyApp and rInstaller operate with zero background telemetry by default. No personal identifiers or file paths leave your device.".into(),
            },
            LegalSection {
                title: "2. Local Receipts & Logs".into(),
                body: "Installation receipts, checksums, and terminal logs remain strictly in your local application data directory.".into(),
            },
        ],
        require_legal_acceptance: true,
        release_notes: vec![
            ReleaseNoteItem {
                category: "Perf".into(),
                summary: "Reduced cold-start memory footprint by 18% in the background worker.".into(),
            },
            ReleaseNoteItem {
                category: "Security".into(),
                summary: "Updated bundled TLS certificate store and improved proxy fallback.".into(),
            },
            ReleaseNoteItem {
                category: "Fix".into(),
                summary: "Resolved file-locking race condition when applying patches on Windows.".into(),
            },
        ],
        highlights: vec![
            HighlightCard {
                category: "Performance".into(),
                badge: Some("18% Faster".into()),
                title: "Cold-Start Worker Launch".into(),
                description: "Pre-indexed workspace cache cuts startup memory and opens projects immediately.".into(),
                meta_tag: Some("Core".into()),
            },
            HighlightCard {
                category: "Security".into(),
                badge: Some("Verified".into()),
                title: "SHA-256 + Ed25519 Verification".into(),
                description: "Every downloaded byte range is verified before atomic swap with instant rollback.".into(),
                meta_tag: Some("Crypto".into()),
            },
        ],
        files: vec![
            FilePreviewItem {
                path: "bin/myapp".into(),
                sha256_short: "sha256:9a10…4f21".into(),
                size_label: "6.2 MB".into(),
                kind_label: "BINARY".into(),
                state: FileTransferState::Verified,
            },
            FilePreviewItem {
                path: "bin/myapp-worker".into(),
                sha256_short: "sha256:8c1f…4a90".into(),
                size_label: "2.4 MB".into(),
                kind_label: "BINARY".into(),
                state: FileTransferState::Downloading,
            },
            FilePreviewItem {
                path: "lib/libcore.so".into(),
                sha256_short: "sha256:7d12…88af".into(),
                size_label: "4.8 MB".into(),
                kind_label: "LIBRARY".into(),
                state: FileTransferState::Verified,
            },
            FilePreviewItem {
                path: "resources/ca-bundle.crt".into(),
                sha256_short: "sha256:3e02…9b14".into(),
                size_label: "122 KB".into(),
                kind_label: "RESOURCE".into(),
                state: FileTransferState::Hashing,
            },
        ],
        feedback_reasons: vec![
            "Switching to another tool".into(),
            "Performance or stability".into(),
            "Disk or memory usage".into(),
            "Temporary or test install".into(),
        ],
    };

    InstallerWizard::run(ctx, |action, tx| {
        std::thread::spawn(move || {
            if let GuiAction::CheckUpdates { channel } = action {
                std::thread::sleep(std::time::Duration::from_millis(450));
                let _ = tx.send(GuiEvent::UpdateCheckReady {
                    channel,
                    latest_version: Some("1.3.0".into()),
                    delta_size_label: "420 KB".into(),
                    delta_savings_pct: 97,
                    queued_count: 2,
                    unchanged_count: 14,
                    release_notes: Vec::new(),
                    highlights: Vec::new(),
                    files: Vec::new(),
                });
                return;
            }
            let label = match action {
                GuiAction::Install { .. } => "Install",
                GuiAction::CheckUpdates { .. } => "CheckUpdates",
                GuiAction::Update => "Update",
                GuiAction::Verify => "Verify",
                GuiAction::Repair => "Repair",
                GuiAction::Rollback => "Rollback",
                GuiAction::Uninstall { .. } => "Uninstall",
            };
            let _ = tx.send(GuiEvent::Stage(UiStage::Preflight, format!("Starting {label}...")));
            for step in 1..=5u64 {
                std::thread::sleep(std::time::Duration::from_millis(260));
                let _ = tx.send(GuiEvent::Progress(step, 5, format!("{label} step {step}/5")));
                let _ = tx.send(GuiEvent::Log(format!("[{label}] Processed chunk {step}/5 (SHA-256 OK)")));
            }
            let _ = tx.send(GuiEvent::Complete(format!("{label} completed successfully")));
        });
    })?;
    Ok(())
}

#[cfg(feature = "gui")]
fn format_bytes_label(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{} KB", bytes / 1024)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(feature = "gui")]
fn short_sha_label(sha: &str) -> String {
    if sha.len() >= 12 {
        format!("sha256:{}…{}", &sha[..4], &sha[sha.len() - 4..])
    } else {
        format!("sha256:{sha}")
    }
}

#[cfg(feature = "gui")]
fn file_kind_label(kind: rinstaller_core::manifest::FileKind) -> String {
    match kind {
        rinstaller_core::manifest::FileKind::Binary => "BINARY".into(),
        rinstaller_core::manifest::FileKind::Library => "LIBRARY".into(),
        rinstaller_core::manifest::FileKind::Resource => "RESOURCE".into(),
    }
}

#[cfg(feature = "gui")]
struct GuiUiBackend {
    tx: std::sync::mpsc::Sender<rinstaller_ui::gui::GuiEvent>,
}

#[cfg(feature = "gui")]
impl UiBackend for GuiUiBackend {
    fn on_stage(&self, stage: rinstaller_ui::UiStage, detail: &str) {
        let _ = self.tx.send(rinstaller_ui::gui::GuiEvent::Stage(stage, detail.into()));
    }
    fn on_progress(&self, current: u64, total: u64, item: &str) {
        let _ = self.tx.send(rinstaller_ui::gui::GuiEvent::Progress(current, total, item.into()));
    }
    fn on_progress_detail(&self, detail: &rinstaller_ui::UiProgressDetail) {
        let _ = self.tx.send(rinstaller_ui::gui::GuiEvent::ProgressDetail(detail.clone()));
        for item in &detail.active_items {
            let _ = self.tx.send(rinstaller_ui::gui::GuiEvent::FileState(
                item.path.clone(),
                item.state,
            ));
        }
    }
    fn on_log(&self, line: &rinstaller_ui::UiLogLine) {
        let _ = self.tx.send(rinstaller_ui::gui::GuiEvent::Log(format!(
            "[{}] {}",
            line.stage.label(),
            line.message
        )));
    }
    fn confirm(&self, _prompt: &str) -> bool {
        true
    }
    fn on_complete(&self, summary: &str) {
        let _ = self.tx.send(rinstaller_ui::gui::GuiEvent::Complete(summary.into()));
    }
    fn on_error(&self, err: &str) {
        let _ = self.tx.send(rinstaller_ui::gui::GuiEvent::Error(err.into()));
    }
}

#[cfg(feature = "gui")]
fn build_context_from_sfx(
    exe: &std::path::Path,
    footer: &rinstaller_core::rpkg::SfxFooter,
) -> Result<rinstaller_ui::gui::GuiAppContext, Box<dyn std::error::Error>> {
    use std::fs::File;
    use std::io::{BufReader, Read, Seek, SeekFrom};
    use rinstaller_core::crypto::key_fingerprint;
    use rinstaller_core::manifest::{AppManifest, EMBEDDED_MANIFEST_REL_PATH};
    use rinstaller_core::rpkg::{decompress_and_verify_chunk, read_rpkg_index};
    use rinstaller_platform::resolve_paths;
    use rinstaller_ui::FileTransferState;
    use rinstaller_ui::gui::{FilePreviewItem, GuiAppContext};

    let mut reader = BufReader::new(File::open(exe)?);
    let (_, entries) = read_rpkg_index(&mut reader, footer.payload_offset)?;
    let manifest_entry = entries
        .iter()
        .find(|e| e.path == EMBEDDED_MANIFEST_REL_PATH)
        .ok_or("missing embedded app manifest in SFX payload")?
        .clone();
    let tmp_manifest = std::env::temp_dir().join(format!("rinst_gui_manifest_{}.json", std::process::id()));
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

    let legal = m.legal.unwrap_or_default();
    let feedback_reasons = m
        .uninstall_feedback
        .map(|f| f.reasons)
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| vec![
            "Switching to another tool".into(),
            "Performance or stability".into(),
            "Disk or memory usage".into(),
            "Temporary or test install".into(),
        ]);

    let available_channels = m
        .updater
        .as_ref()
        .map(|u| u.configured_channels())
        .unwrap_or_else(|| vec!["stable".into()]);

    let app_icon_bytes = m.package.icon.as_deref().and_then(|icon_rel| {
        let norm = icon_rel.replace('\\', "/");
        let entry = entries.iter().find(|e| e.path == norm)?.clone();
        let tmp_icon = std::env::temp_dir().join(format!("rinst_gui_icon_{}", std::process::id()));
        reader.seek(SeekFrom::Start(entry.offset)).ok()?;
        let mut buf = vec![0u8; entry.compressed_size as usize];
        reader.read_exact(&mut buf).ok()?;
        decompress_and_verify_chunk(&buf, &entry, &tmp_icon).ok()?;
        let bytes = std::fs::read(&tmp_icon).ok();
        let _ = std::fs::remove_file(&tmp_icon);
        bytes
    });

    Ok(GuiAppContext {
        app_name: m.app.name,
        app_id: m.app.id,
        app_icon_bytes,
        version: m.app.version.to_string(),
        latest_version: None,
        publisher: m.app.publisher.unwrap_or_else(|| "Unknown Publisher".into()),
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
        feedback_reasons,
    })
}

#[cfg(feature = "gui")]
fn build_context_from_receipt(
    install_dir: &std::path::Path,
) -> Result<rinstaller_ui::gui::GuiAppContext, Box<dyn std::error::Error>> {
    use rinstaller_core::crypto::key_fingerprint;
    use rinstaller_core::receipt::InstallReceipt;
    use rinstaller_ui::FileTransferState;
    use rinstaller_ui::gui::{FilePreviewItem, GuiAppContext};

    let receipt = InstallReceipt::load(&installer::receipt_path(install_dir))?;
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

    let feedback_reasons = if receipt.feedback_reasons.is_empty() {
        vec![
            "Switching to another tool".into(),
            "Performance or stability".into(),
            "Disk or memory usage".into(),
            "Temporary or test install".into(),
        ]
    } else {
        receipt.feedback_reasons.clone()
    };

    let available_channels = receipt
        .updater
        .as_ref()
        .map(|u| u.configured_channels())
        .unwrap_or_else(|| vec!["stable".into()]);

    Ok(GuiAppContext {
        app_name: receipt.app_name,
        app_id: receipt.app_id,
        app_icon_bytes: None,
        version: receipt.version.to_string(),
        latest_version: None,
        publisher: receipt.publisher.unwrap_or_else(|| "Unknown Publisher".into()),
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
        bundle_size_label: format_bytes_label(receipt.bundle_size_bytes.unwrap_or(extract_bytes)),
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
        feedback_reasons,
    })
}

#[cfg(feature = "gui")]
fn launch_live_gui(
    ctx: rinstaller_ui::gui::GuiAppContext,
    exe: PathBuf,
    sfx_footer: Option<rinstaller_core::rpkg::SfxFooter>,
) -> Result<(), Box<dyn std::error::Error>> {
    use rinstaller_core::receipt::InstallReceipt;
    use rinstaller_ui::FileTransferState;
    use rinstaller_ui::gui::{FilePreviewItem, GuiAction, GuiEvent, InstallerWizard};

    let install_dir_default = PathBuf::from(&ctx.install_dir);

    InstallerWizard::run(ctx, move |action, tx| {
        let exe = exe.clone();
        let footer = sfx_footer.clone();
        let install_dir = install_dir_default.clone();
        std::thread::spawn(move || {
            let backend = GuiUiBackend { tx: tx.clone() };
            let res: Result<(), Box<dyn std::error::Error>> = (|| match action {
                GuiAction::Install { scope, .. } => {
                    let f = footer
                        .as_ref()
                        .ok_or("no embedded SFX payload available for installation")?;
                    install_from_sfx(&exe, f, Some(scope), true, true, &backend)
                }
                GuiAction::CheckUpdates { channel } => {
                    let r_path = installer::receipt_path(&install_dir);
                    let mut receipt = InstallReceipt::load(&r_path)?;
                    receipt.channel = channel.clone();
                    let _ = receipt.save(&r_path);

                    let check = check_update(&install_dir, None)?;
                    let total = check.plan.total_compressed_bytes().max(1);
                    let delta = check.plan.download_compressed_bytes();
                    let savings = (((total.saturating_sub(delta)) * 100) / total).min(100) as u8;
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
                GuiAction::Update => apply_update(&install_dir, None, &backend),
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
                GuiAction::Repair => repair_installation(&install_dir, None, &backend),
                GuiAction::Rollback => updater::rollback_installation(&install_dir, &backend),
                GuiAction::Uninstall { .. } => uninstall(&install_dir, &backend),
            })();

            if let Err(err) = res {
                let _ = tx.send(GuiEvent::Error(err.to_string()));
            }
        });
    })?;
    Ok(())
}
