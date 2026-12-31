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

/// Removes `install_dir`, deferring deletion on Windows if the running uninstaller resides inside it.
pub fn remove_install_dir(install_dir: &Path) -> Result<()> {
    if cfg!(target_os = "windows") {
        windows::schedule_self_delete(install_dir)
    } else {
        if install_dir.exists() {
            std::fs::remove_dir_all(install_dir)?;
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
}
