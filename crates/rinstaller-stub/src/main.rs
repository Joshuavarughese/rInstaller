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
                install_from_sfx(&exe, &footer, None, cli.accept_terms, cli.silent, ui)?;
            } else {
                #[cfg(feature = "gui")]
                if !cli.silent {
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
        version: "1.2.0".into(),
        latest_version: Some("1.3.0".into()),
        publisher: "Example Dev".into(),
        license: "MIT License".into(),
        channel: "stable".into(),
        install_dir: "~/.local/share/rinstaller/com.exampledev.myapp".into(),
        entrypoint: "bin/myapp".into(),
        bundle_size_label: "18.4 MB".into(),
        extract_size_label: "42.0 MB".into(),
        delta_size_label: "420 KB".into(),
        delta_savings_pct: 97,
        file_count: 16,
        unchanged_count: 14,
        queued_count: 2,
        key_fingerprint: Some("ed25519:9f4a…c21e".into()),
        last_verified_label: "Dec 31, 2026 at 14:00 UTC".into(),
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
            let label = match action {
                GuiAction::Install { .. } => "Install",
                GuiAction::Update => "Update",
                GuiAction::Verify => "Verify",
                GuiAction::Repair => "Repair",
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
