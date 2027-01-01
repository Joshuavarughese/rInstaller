use std::fs;
use std::path::{Path, PathBuf};

use rinstaller_core::manifest::InstallScope;

use crate::error::{PlatformError, Result};
use crate::{AppRegistration, PlatformPaths, RegistrationArtifacts};

/// Generates XDG `.desktop` entry content for a Linux application (with Control Utility actions).
pub fn format_desktop_entry(reg: &AppRegistration) -> String {
    let mut out = String::new();
    out.push_str("[Desktop Entry]\n");
    out.push_str("Type=Application\n");
    out.push_str(&format!("Name={}\n", reg.app_name));
    out.push_str(&format!("Exec=\"{}\"\n", reg.entrypoint_path.display()));
    if let Some(icon) = &reg.icon_path {
        out.push_str(&format!("Icon={}\n", icon.display()));
    }
    out.push_str(&format!("Path={}\n", reg.install_dir.display()));
    out.push_str("Terminal=false\n");
    out.push_str("Categories=Utility;\n");
    out.push_str("Actions=Repair;Uninstall;\n\n");
    out.push_str("[Desktop Action Repair]\n");
    out.push_str("Name=Repair / Verify Integrity\n");
    out.push_str(&format!(
        "Exec=\"{}\" --tab integrity\n\n",
        reg.uninstaller_path.display()
    ));
    out.push_str("[Desktop Action Uninstall]\n");
    out.push_str("Name=Uninstall\n");
    out.push_str(&format!(
        "Exec=\"{}\" --open-uninstall\n",
        reg.uninstaller_path.display()
    ));
    out
}

fn format_control_desktop_entry(reg: &AppRegistration) -> String {
    let mut out = String::new();
    out.push_str("[Desktop Entry]\n");
    out.push_str("Type=Application\n");
    out.push_str(&format!("Name={} Control Utility\n", reg.app_name));
    out.push_str(&format!("Exec=\"{}\"\n", reg.uninstaller_path.display()));
    if let Some(icon) = &reg.icon_path {
        out.push_str(&format!("Icon={}\n", icon.display()));
    }
    out.push_str(&format!("Path={}\n", reg.install_dir.display()));
    out.push_str("Terminal=false\n");
    out.push_str("Categories=Settings;System;\n");
    out
}

pub fn resolve_paths(app_id: &str, scope: InstallScope) -> Result<PlatformPaths> {
    match scope {
        InstallScope::User => {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .ok_or_else(|| PlatformError::MissingEnv("HOME".into()))?;
            let data_home = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/share"));
            let config_home = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".config"));
            let desktop_dir = std::env::var_os("XDG_DESKTOP_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join("Desktop"));

            Ok(PlatformPaths {
                install_dir: data_home.join("rinstaller").join(app_id),
                bin_dir: home.join(".local/bin"),
                config_dir: config_home.join(app_id),
                data_dir: data_home.join(app_id),
                desktop_dir,
                menu_dir: data_home.join("applications"),
            })
        }
        InstallScope::Machine => Ok(PlatformPaths {
            install_dir: PathBuf::from("/opt").join(app_id),
            bin_dir: PathBuf::from("/usr/local/bin"),
            config_dir: PathBuf::from("/etc").join(app_id),
            data_dir: PathBuf::from("/usr/local/share").join(app_id),
            desktop_dir: PathBuf::from("/usr/share/applications"),
            menu_dir: PathBuf::from("/usr/share/applications"),
        }),
    }
}

pub fn register_app(reg: &AppRegistration, paths: &PlatformPaths) -> Result<RegistrationArtifacts> {
    let mut artifacts = RegistrationArtifacts::default();

    if reg.add_to_path
        && let Some(bin_name) = reg.entrypoint_path.file_name()
    {
        fs::create_dir_all(&paths.bin_dir)?;
        let link_path = paths.bin_dir.join(bin_name);
        #[cfg(unix)]
        {
            if link_path.exists() || link_path.symlink_metadata().is_ok() {
                let _ = fs::remove_file(&link_path);
            }
            std::os::unix::fs::symlink(&reg.entrypoint_path, &link_path)?;
            artifacts
                .symlinks
                .push(link_path.to_string_lossy().into_owned());
        }
        #[cfg(not(unix))]
        let _ = link_path;
    }

    let desktop_content = format_desktop_entry(reg);
    let desktop_filename = format!("{}.desktop", reg.app_id);

    if reg.create_menu_shortcut {
        fs::create_dir_all(&paths.menu_dir)?;
        let menu_file = paths.menu_dir.join(&desktop_filename);
        fs::write(&menu_file, &desktop_content)?;
        artifacts
            .shortcuts
            .push(menu_file.to_string_lossy().into_owned());

        let control_file = paths
            .menu_dir
            .join(format!("{}-control.desktop", reg.app_id));
        fs::write(&control_file, format_control_desktop_entry(reg))?;
        artifacts
            .shortcuts
            .push(control_file.to_string_lossy().into_owned());
    }

    if reg.create_desktop_shortcut
        && paths.desktop_dir.is_dir()
        && paths.desktop_dir != paths.menu_dir
    {
        let desktop_file = paths.desktop_dir.join(&desktop_filename);
        fs::write(&desktop_file, &desktop_content)?;
        artifacts
            .shortcuts
            .push(desktop_file.to_string_lossy().into_owned());
    }

    Ok(artifacts)
}

pub fn unregister_app(artifacts: &RegistrationArtifacts) -> Result<()> {
    for shortcut in &artifacts.shortcuts {
        let p = Path::new(shortcut);
        if p.exists() {
            let _ = fs::remove_file(p);
        }
    }
    for link in &artifacts.symlinks {
        let p = Path::new(link);
        if p.symlink_metadata().is_ok() {
            let _ = fs::remove_file(p);
        }
    }
    Ok(())
}

/// Returns true if the current Linux process is running as root (UID 0).
pub fn is_elevated() -> bool {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "0")
}

/// Runs `exe` with Polkit GUI elevation (`pkexec`) on Linux and waits for completion.
pub fn run_elevated_and_wait(exe: &Path, args: &[&str]) -> Result<()> {
    let out = std::process::Command::new("pkexec")
        .arg(exe)
        .args(args)
        .output()?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if matches!(out.status.code(), Some(126 | 127)) {
            return Err(PlatformError::ElevationDenied(if msg.is_empty() {
                "Administrator authentication was cancelled or denied".into()
            } else {
                msg
            }));
        }
        return Err(PlatformError::CommandFailed {
            command: "pkexec".into(),
            message: if msg.is_empty() {
                "Elevated process failed".into()
            } else {
                msg
            },
        });
    }
    Ok(())
}
