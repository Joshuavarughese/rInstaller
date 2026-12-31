#![cfg_attr(
    all(not(debug_assertions), feature = "gui"),
    windows_subsystem = "windows"
)]

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use rinstaller_stub::installer::{receipt_path, uninstall, verify_installation};
use rinstaller_stub::updater::{
    UpdateCheckJson, apply_update, check_update, repair_installation, rollback_installation,
};
use rinstaller_ui::{CliUi, UiBackend};

#[derive(Parser)]
#[command(
    name = "rinstaller-control",
    version,
    about = "rInstaller Control Utility (updates, integrity verification, rollback, uninstaller)"
)]
struct Cli {
    /// Run non-interactively without prompts.
    #[arg(long, global = true)]
    silent: bool,

    /// Path to the application installation root directory (defaults to executable directory).
    #[arg(long, global = true)]
    dir: Option<PathBuf>,

    /// Initial Control Utility tab when launched (current, updates, integrity, about).
    #[arg(long, global = true)]
    tab: Option<String>,

    /// Open directly on the Integrity page with the Uninstall confirmation dialog.
    #[arg(long, global = true)]
    open_uninstall: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Uninstall the application.
    Uninstall,
    /// Verify installed files against SHA-256 checksums in install-receipt.json.
    Verify,
    /// Repair missing or corrupted files from GitHub Releases.
    Repair {
        #[arg(long)]
        target: Option<String>,
    },
    /// Check GitHub Releases for an available update.
    CheckUpdate {
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Incrementally update the application from GitHub Releases.
    Update {
        #[arg(long)]
        target: Option<String>,
    },
    /// Roll back to the previous local snapshot if available.
    Rollback,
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
    let install_dir = cli.dir.unwrap_or_else(|| default_install_dir(&exe));

    match cli.command {
        None => {
            if !receipt_path(&install_dir).exists() {
                return Err(format!(
                    "no install-receipt.json found in '{}'",
                    install_dir.display()
                )
                .into());
            }
            #[cfg(feature = "gui")]
            if !cli.silent {
                let mut ctx =
                    rinstaller_stub::gui_bridge::build_context_from_receipt(&install_dir)?;
                ctx.open_uninstall_on_start = cli.open_uninstall;
                ctx.initial_tab =
                    cli.tab
                        .as_deref()
                        .and_then(|t| match t.to_ascii_lowercase().as_str() {
                            "current" | "installation" => {
                                Some(rinstaller_ui::gui::ScreenTab::CurrentInstallation)
                            }
                            "updates" | "update" => Some(rinstaller_ui::gui::ScreenTab::Updates),
                            "integrity" | "repair" => {
                                Some(rinstaller_ui::gui::ScreenTab::Integrity)
                            }
                            "about" => Some(rinstaller_ui::gui::ScreenTab::About),
                            _ => None,
                        });
                return rinstaller_stub::gui_bridge::launch_control_gui(ctx, install_dir);
            }
            let report = verify_installation(&install_dir, ui)?;
            println!(
                "Verified {} files: {} OK, {} missing, {} corrupted",
                report.total,
                report.ok,
                report.missing.len(),
                report.corrupted.len()
            );
        }
        Some(Commands::Uninstall) => uninstall(&install_dir, ui)?,
        Some(Commands::Verify) => {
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
        Some(Commands::Repair { target }) => {
            repair_installation(&install_dir, target.as_deref(), ui)?;
        }
        Some(Commands::CheckUpdate { target, json }) => {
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
        Some(Commands::Update { target }) => {
            apply_update(&install_dir, target.as_deref(), ui)?;
        }
        Some(Commands::Rollback) => {
            rollback_installation(&install_dir, ui)?;
        }
    }

    Ok(())
}
