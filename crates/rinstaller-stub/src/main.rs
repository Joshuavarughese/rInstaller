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

    match cli.command {
        None => {
            if let Some(footer) = read_sfx_footer(&exe)? {
                install_from_sfx(&exe, &footer, None, ui)?;
            } else {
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
            install_from_sfx(&exe, &footer, scope, ui)?;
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
