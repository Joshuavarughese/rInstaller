pub mod error;
pub mod linux;
pub mod windows;

use std::path::{Path, PathBuf};

use rinstaller_core::manifest::InstallScope;

pub use error::{PlatformError, Result};

#[derive(Debug, Clone)]
pub struct PlatformPaths {
    pub install_dir: PathBuf,
    pub bin_dir: PathBuf,
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub desktop_dir: PathBuf,
    pub menu_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct AppRegistration {
    pub app_id: String,
    pub app_name: String,
    pub version: String,
    pub publisher: Option<String>,
    pub install_dir: PathBuf,
    pub entrypoint_path: PathBuf,
    pub uninstaller_path: PathBuf,
    pub icon_path: Option<PathBuf>,
    pub scope: InstallScope,
    pub add_to_path: bool,
    pub create_desktop_shortcut: bool,
    pub create_menu_shortcut: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RegistrationArtifacts {
    pub shortcuts: Vec<String>,
    pub symlinks: Vec<String>,
    pub registry_keys: Vec<String>,
    pub path_entries: Vec<String>,
}

/// Resolves OS-standard installation directories for the current platform.
pub fn resolve_paths(app_id: &str, app_name: &str, scope: InstallScope) -> Result<PlatformPaths> {
    if cfg!(target_os = "windows") {
        windows::resolve_paths(app_name, scope)
    } else if cfg!(target_os = "linux") || cfg!(target_os = "macos") {
        // Uses XDG-style layout on Linux (and during macOS dev/testing).
        let _ = app_name;
        linux::resolve_paths(app_id, scope)
    } else {
        Err(PlatformError::UnsupportedOs(std::env::consts::OS.into()))
    }
}

/// Registers shortcuts, PATH entries/symlinks, and OS uninstaller entries for the current platform.
pub fn register_app(reg: &AppRegistration, paths: &PlatformPaths) -> Result<RegistrationArtifacts> {
    if cfg!(target_os = "windows") {
        windows::register_app(reg, paths)
    } else if cfg!(target_os = "linux") || cfg!(target_os = "macos") {
        linux::register_app(reg, paths)
    } else {
        Err(PlatformError::UnsupportedOs(std::env::consts::OS.into()))
    }
}

/// Removes all shortcuts, symlinks, PATH entries, and OS uninstaller entries recorded at install time.
pub fn unregister_app(artifacts: &RegistrationArtifacts, scope: InstallScope) -> Result<()> {
    if cfg!(target_os = "windows") {
        windows::unregister_app(artifacts, scope)
    } else if cfg!(target_os = "linux") || cfg!(target_os = "macos") {
        linux::unregister_app(artifacts)
    } else {
        Err(PlatformError::UnsupportedOs(std::env::consts::OS.into()))
    }
}

/// Returns true if the current process has Administrator/root privileges.
pub fn is_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        windows::is_elevated()
    }
    #[cfg(target_os = "linux")]
    {
        linux::is_elevated()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        true
    }
}

/// Runs `exe` with OS elevation (UAC on Windows, pkexec on Linux) and waits for it to finish.
pub fn run_elevated_and_wait(exe: &Path, args: &[&str]) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        windows::run_elevated_and_wait(exe, args)
    }
    #[cfg(target_os = "linux")]
    {
        linux::run_elevated_and_wait(exe, args)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = (exe, args);
        Err(PlatformError::UnsupportedOs(std::env::consts::OS.into()))
    }
}

/// Opens the native OS folder picker initialized to `default_dir` (or its nearest existing ancestor).
pub fn pick_install_directory(default_dir: &Path) -> Option<PathBuf> {
    let mut start = default_dir;
    while !start.exists() {
        start = start.parent()?;
    }
    let start_str = start.to_string_lossy();

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let esc = start_str.replace('\'', "''");
        let ps = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
             $d.Description = 'Select Installation Directory'; \
             $d.SelectedPath = '{esc}'; \
             $d.ShowNewFolderButton = $true; \
             if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $d.SelectedPath }}"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &ps])
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(PathBuf::from(p));
            }
        }
        None
    }

    #[cfg(target_os = "macos")]
    {
        let esc = start_str.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!(
            "POSIX path of (choose folder with prompt \"Select Installation Directory\" default location POSIX file \"{esc}\")"
        );
        let out = std::process::Command::new("osascript")
            .args(["-e", &script])
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(PathBuf::from(p));
            }
        }
        None
    }

    #[cfg(target_os = "linux")]
    {
        let with_slash = format!("{}/", start_str.trim_end_matches('/'));
        if let Ok(out) = std::process::Command::new("zenity")
            .args([
                "--file-selection",
                "--directory",
                "--title=Select Installation Directory",
                &format!("--filename={with_slash}"),
            ])
            .output()
            && out.status.success()
        {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(PathBuf::from(p));
            }
        }
        if let Ok(out) = std::process::Command::new("kdialog")
            .args(["--getexistingdirectory", &start_str])
            .output()
            && out.status.success()
        {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(PathBuf::from(p));
            }
        }
        None
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = start_str;
        None
    }
}

/// Replaces a binary file at `target` with `replacement`, handling Windows file locking.
pub fn replace_binary(target: &Path, replacement: &Path) -> Result<()> {
    if cfg!(target_os = "windows") {
        windows::replace_locked_binary(target, replacement)
    } else {
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(replacement, target)?;
        Ok(())
    }
}

/// Removes `agent_exe` and removes `install_dir` only if it is empty.
pub fn remove_install_dir(install_dir: &Path, agent_exe: &Path) -> Result<()> {
    if cfg!(target_os = "windows") {
        windows::schedule_self_delete(agent_exe, install_dir)
    } else {
        if agent_exe.exists() {
            let _ = std::fs::remove_file(agent_exe);
        }
        let rinst_dir = install_dir.join(".rinstaller");
        if rinst_dir.exists() {
            let _ = std::fs::remove_dir(&rinst_dir);
        }
        if install_dir.exists() {
            // Only removes install_dir when empty; non-empty user directories are left intact.
            let _ = std::fs::remove_dir(install_dir);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_formatting() {
        let reg = AppRegistration {
            app_id: "com.example.test".into(),
            app_name: "TestApp".into(),
            version: "1.0.0".into(),
            publisher: Some("Example".into()),
            install_dir: PathBuf::from("/opt/com.example.test"),
            entrypoint_path: PathBuf::from("/opt/com.example.test/bin/testapp"),
            uninstaller_path: PathBuf::from("/opt/com.example.test/rinstaller-agent"),
            icon_path: Some(PathBuf::from("/opt/com.example.test/icon.png")),
            scope: InstallScope::Machine,
            add_to_path: true,
            create_desktop_shortcut: true,
            create_menu_shortcut: true,
        };
        let entry = linux::format_desktop_entry(&reg);
        assert!(entry.contains("Name=TestApp"));
        assert!(entry.contains("Exec=\"/opt/com.example.test/bin/testapp\""));
        assert!(entry.contains("Icon=/opt/com.example.test/icon.png"));
    }

    #[test]
    fn windows_shortcut_ps_escapes_quotes() {
        let ps = windows::format_shortcut_ps(
            Path::new(r"C:\Users\O'Brien\Desktop\App.lnk"),
            Path::new(r"C:\Programs\App\app.exe"),
            Path::new(r"C:\Programs\App"),
            None,
        );
        assert!(ps.contains("O''Brien"));
        assert!(ps.contains("WScript.Shell"));
        assert!(ps.contains("$s.Save()"));
    }

    #[test]
    fn linux_machine_paths() {
        let paths = linux::resolve_paths("com.example.app", InstallScope::Machine).unwrap();
        assert_eq!(paths.install_dir, PathBuf::from("/opt/com.example.app"));
        assert_eq!(paths.bin_dir, PathBuf::from("/usr/local/bin"));
    }

    #[test]
    fn windows_self_delete_raw_arg_handles_spaces_and_ping_delay() {
        let install_dir = Path::new(r"C:\Program Files\My App");
        let agent_exe = Path::new(r"C:\Program Files\My App\rinstaller-agent.exe");
        let raw = windows::format_self_delete_raw_arg(agent_exe, install_dir);
        let expected_rinst = format!("\"{}\"", install_dir.join(".rinstaller").display());
        assert!(raw.starts_with("/C \"for /L %i in (1,1,30) do ("));
        assert!(raw.contains(r#""C:\Program Files\My App\rinstaller-agent.exe""#));
        assert!(raw.contains(r#""C:\Program Files\My App\rinstaller-agent.exe.rinst-old""#));
        assert!(raw.contains(&expected_rinst));
        assert!(raw.contains("ping -n 3 127.0.0.1 > nul"));
        assert!(!raw.contains(r#"\""#));
        assert!(!raw.contains("timeout"));
    }

    #[test]
    fn windows_elevated_arg_quoting_handles_spaces() {
        assert_eq!(windows::quote_win_arg("--dir"), "--dir");
        assert_eq!(
            windows::quote_win_arg(r"C:\Program Files\My App"),
            r#""C:\Program Files\My App""#
        );
        assert_eq!(windows::quote_win_arg(r#"say "hi""#), r#""say \"hi\"""#);
    }
}
