#![cfg_attr(all(not(debug_assertions), feature = "gui"), windows_subsystem = "windows")]

use clap::{Parser, Subcommand};
use rinstaller_core::manifest::InstallScope;
use rinstaller_core::rpkg::read_sfx_footer;
use rinstaller_stub::installer::install_from_sfx;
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
        Some(Commands::Install { system }) => {
            let scope = if system {
                Some(InstallScope::Machine)
            } else {
                None
            };
            install_from_sfx(&exe, &footer, scope, cli.accept_terms, cli.silent, ui)?;
        }
    }

    Ok(())
}
