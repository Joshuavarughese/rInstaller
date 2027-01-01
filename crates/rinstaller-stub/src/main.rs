#![cfg_attr(
    all(not(debug_assertions), feature = "gui"),
    windows_subsystem = "windows"
)]

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use rinstaller_core::manifest::InstallScope;
use rinstaller_core::rpkg::read_sfx_footer;
use rinstaller_stub::installer::{InstallOptions, install_from_sfx, install_from_sfx_with_options};
use rinstaller_ui::{CliUi, UiBackend};

#[derive(Parser)]
#[command(
    name = "rinstaller-stub",
    version,
    about = "Self-extracting GUI/CLI installer for rInstaller packages"
)]
struct Cli {
    /// Run non-interactively without prompts.
    #[arg(long, global = true)]
    silent: bool,

    /// Accept Terms & Conditions and Privacy Policy non-interactively.
    #[arg(long, global = true)]
    accept_terms: bool,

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
        /// Override installation directory.
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Create desktop shortcut (true/false).
        #[arg(long)]
        desktop: Option<bool>,
        /// Create menu shortcut (true/false).
        #[arg(long)]
        menu: Option<bool>,
        /// Add install/bin directory to PATH (true/false).
        #[arg(long)]
        path: Option<bool>,
    },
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
    let footer = read_sfx_footer(&exe)?
        .ok_or("no embedded SFX payload found in this installer executable")?;

    match cli.command {
        None => {
            #[cfg(feature = "gui")]
            if !cli.silent {
                let ctx = rinstaller_stub::gui_bridge::build_context_from_sfx(&exe, &footer)?;
                return rinstaller_stub::gui_bridge::launch_installer_gui(ctx, exe, footer);
            }
            install_from_sfx(&exe, &footer, None, cli.accept_terms, cli.silent, ui)?;
        }
        Some(Commands::Install {
            system,
            dir,
            desktop,
            menu,
            path,
        }) => {
            let scope = if system {
                Some(InstallScope::Machine)
            } else {
                None
            };
            install_from_sfx_with_options(
                &exe,
                &footer,
                InstallOptions {
                    scope_override: scope,
                    install_dir_override: dir,
                    desktop_shortcut: desktop,
                    menu_shortcut: menu,
                    add_to_path: path,
                    accept_terms: cli.accept_terms,
                    silent: cli.silent,
                    cancel_flag: None,
                },
                ui,
            )?;
        }
    }

    Ok(())
}
