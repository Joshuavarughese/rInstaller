use std::path::{Path, PathBuf};
use std::process::Command;

use rinstaller_core::manifest::InstallScope;

use crate::error::{PlatformError, Result};
use crate::{AppRegistration, PlatformPaths, RegistrationArtifacts};

pub fn resolve_paths(app_name: &str, scope: InstallScope) -> Result<PlatformPaths> {
    match scope {
        InstallScope::User => {
            let local_app_data = std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .ok_or_else(|| PlatformError::MissingEnv("LOCALAPPDATA".into()))?;
            let app_data = std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .ok_or_else(|| PlatformError::MissingEnv("APPDATA".into()))?;
            let user_profile = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .ok_or_else(|| PlatformError::MissingEnv("USERPROFILE".into()))?;

            let install_dir = local_app_data.join("Programs").join(app_name);
            Ok(PlatformPaths {
                bin_dir: install_dir.clone(),
                install_dir,
                config_dir: app_data.join(app_name),
                data_dir: local_app_data.join(app_name),
                desktop_dir: user_profile.join("Desktop"),
                menu_dir: app_data.join("Microsoft/Windows/Start Menu/Programs"),
            })
        }
        InstallScope::Machine => {
            let program_files = std::env::var_os("ProgramFiles")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
            let program_data = std::env::var_os("ProgramData")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
            let public_dir = std::env::var_os("PUBLIC")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"));

            let install_dir = program_files.join(app_name);
            Ok(PlatformPaths {
                bin_dir: install_dir.clone(),
                install_dir,
                config_dir: program_data.join(app_name),
                data_dir: program_data.join(app_name),
                desktop_dir: public_dir.join("Desktop"),
                menu_dir: program_data.join("Microsoft/Windows/Start Menu/Programs"),
            })
        }
    }
}

/// Builds the PowerShell script used to create a Windows `.lnk` shortcut.
pub fn format_shortcut_ps(
    lnk_path: &Path,
    target_path: &Path,
    working_dir: &Path,
    icon_path: Option<&Path>,
) -> String {
    let lnk = escape_ps(&lnk_path.to_string_lossy());
    let target = escape_ps(&target_path.to_string_lossy());
    let work = escape_ps(&working_dir.to_string_lossy());
    let mut script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{lnk}'); \
         $s.TargetPath = '{target}'; \
         $s.WorkingDirectory = '{work}'; "
    );
    if let Some(icon) = icon_path {
        let icon_esc = escape_ps(&icon.to_string_lossy());
        script.push_str(&format!("$s.IconLocation = '{icon_esc}'; "));
    }
    script.push_str("$s.Save()");
    script
}

fn escape_ps(input: &str) -> String {
    input.replace('\'', "''")
}

/// Returns true if the current Windows process has Administrator privileges.
pub fn is_elevated() -> bool {
    let mut cmd = Command::new("net");
    cmd.arg("session");
    configure_hidden_window(&mut cmd);
    cmd.output().is_ok_and(|o| o.status.success())
}

/// Quotes a single argument for Windows `CommandLineToArgvW` (used inside `Start-Process -ArgumentList`).
pub(crate) fn quote_win_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                if backslashes > 0 {
                    out.push_str(&"\\".repeat(backslashes));
                    backslashes = 0;
                }
                out.push(ch);
            }
        }
    }
    if backslashes > 0 {
        out.push_str(&"\\".repeat(backslashes * 2));
    }
    out.push('"');
    out
}

/// Relaunches `exe` with Windows UAC elevation (`RunAs`) and waits for completion.
pub fn run_elevated_and_wait(exe: &Path, args: &[&str]) -> Result<()> {
    let exe_esc = escape_ps(&exe.to_string_lossy());
    let arg_list = args
        .iter()
        .map(|a| format!("'{}'", escape_ps(&quote_win_arg(a))))
        .collect::<Vec<_>>()
        .join(", ");
    let ps = if arg_list.is_empty() {
        format!(
            "$ErrorActionPreference = 'Stop'; \
             try {{ \
               $p = Start-Process -FilePath '{exe_esc}' -Verb RunAs -Wait -PassThru -ErrorAction Stop; \
               if ($null -eq $p) {{ exit 1223 }}; \
               exit $p.ExitCode \
             }} catch {{ \
               [Console]::Error.WriteLine($_.Exception.Message); \
               exit 1223 \
             }}"
        )
    } else {
        format!(
            "$ErrorActionPreference = 'Stop'; \
             try {{ \
               $p = Start-Process -FilePath '{exe_esc}' -ArgumentList @({arg_list}) -Verb RunAs -Wait -PassThru -ErrorAction Stop; \
               if ($null -eq $p) {{ exit 1223 }}; \
               exit $p.ExitCode \
             }} catch {{ \
               [Console]::Error.WriteLine($_.Exception.Message); \
               exit 1223 \
             }}"
        )
    };
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &ps]);
    configure_hidden_window(&mut cmd);
    let out = cmd.output()?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if out.status.code() == Some(1223) {
            return Err(PlatformError::ElevationDenied(if msg.is_empty() {
                "Administrator permission (UAC) was denied or cancelled".into()
            } else {
                msg
            }));
        }
        return Err(PlatformError::CommandFailed {
            command: "UAC elevation".into(),
            message: if msg.is_empty() {
                "Elevated process failed".into()
            } else {
                msg
            },
        });
    }
    Ok(())
}

fn configure_hidden_window(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let _ = cmd;
}

fn run_powershell(script: &str) -> Result<()> {
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    configure_hidden_window(&mut cmd);
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(PlatformError::CommandFailed {
            command: "powershell".into(),
            message: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    Ok(())
}

fn uninstall_reg_key(app_id: &str, scope: InstallScope) -> String {
    let root = match scope {
        InstallScope::User => "HKCU",
        InstallScope::Machine => "HKLM",
    };
    format!(r"{root}\Software\Microsoft\Windows\CurrentVersion\Uninstall\{app_id}")
}

fn reg_add(key: &str, value_name: &str, data: &str) -> Result<()> {
    let mut cmd = Command::new("reg");
    cmd.args([
        "add", key, "/v", value_name, "/t", "REG_SZ", "/d", data, "/f",
    ]);
    configure_hidden_window(&mut cmd);
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(PlatformError::CommandFailed {
            command: "reg add".into(),
            message: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    Ok(())
}

fn reg_add_dword(key: &str, value_name: &str, data: u32) -> Result<()> {
    let val = data.to_string();
    let mut cmd = Command::new("reg");
    cmd.args([
        "add",
        key,
        "/v",
        value_name,
        "/t",
        "REG_DWORD",
        "/d",
        &val,
        "/f",
    ]);
    configure_hidden_window(&mut cmd);
    let out = cmd.output()?;
    if !out.status.success() {
        return Err(PlatformError::CommandFailed {
            command: "reg add".into(),
            message: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    Ok(())
}

pub fn register_app(reg: &AppRegistration, paths: &PlatformPaths) -> Result<RegistrationArtifacts> {
    let mut artifacts = RegistrationArtifacts::default();

    if reg.create_menu_shortcut {
        std::fs::create_dir_all(&paths.menu_dir)?;
        let lnk = paths.menu_dir.join(format!("{}.lnk", reg.app_name));
        let ps = format_shortcut_ps(
            &lnk,
            &reg.entrypoint_path,
            &reg.install_dir,
            reg.icon_path.as_deref(),
        );
        run_powershell(&ps)?;
        artifacts.shortcuts.push(lnk.to_string_lossy().into_owned());
    }

    if reg.create_desktop_shortcut && paths.desktop_dir.is_dir() {
        let lnk = paths.desktop_dir.join(format!("{}.lnk", reg.app_name));
        let ps = format_shortcut_ps(
            &lnk,
            &reg.entrypoint_path,
            &reg.install_dir,
            reg.icon_path.as_deref(),
        );
        run_powershell(&ps)?;
        artifacts.shortcuts.push(lnk.to_string_lossy().into_owned());
    }

    // Register in Windows Add/Remove Programs
    let reg_key = uninstall_reg_key(&reg.app_id, reg.scope);
    reg_add(&reg_key, "DisplayName", &reg.app_name)?;
    reg_add(&reg_key, "DisplayVersion", &reg.version)?;
    reg_add(
        &reg_key,
        "InstallLocation",
        &reg.install_dir.to_string_lossy(),
    )?;
    reg_add(
        &reg_key,
        "UninstallString",
        &format!("\"{}\" --open-uninstall", reg.uninstaller_path.display()),
    )?;
    reg_add(
        &reg_key,
        "QuietUninstallString",
        &format!("\"{}\" --silent uninstall", reg.uninstaller_path.display()),
    )?;
    reg_add(
        &reg_key,
        "ModifyPath",
        &format!("\"{}\" --tab integrity", reg.uninstaller_path.display()),
    )?;
    reg_add_dword(&reg_key, "NoModify", 0)?;
    reg_add_dword(&reg_key, "NoRepair", 0)?;
    if let Some(pub_name) = &reg.publisher {
        reg_add(&reg_key, "Publisher", pub_name)?;
    }
    if let Some(icon) = &reg.icon_path {
        reg_add(&reg_key, "DisplayIcon", &icon.to_string_lossy())?;
    }
    artifacts.registry_keys.push(reg_key);

    if reg.add_to_path {
        let entry_dir = reg
            .entrypoint_path
            .parent()
            .unwrap_or(&reg.install_dir)
            .to_string_lossy()
            .into_owned();
        let target = match reg.scope {
            InstallScope::User => "User",
            InstallScope::Machine => "Machine",
        };
        let esc = escape_ps(&entry_dir);
        let ps = format!(
            "$p = [Environment]::GetEnvironmentVariable('Path', '{target}'); \
             $parts = ($p -split ';') | Where-Object {{ $_ -ne '' }}; \
             if ($parts -notcontains '{esc}') {{ \
               $newPath = ($parts + '{esc}') -join ';'; \
               [Environment]::SetEnvironmentVariable('Path', $newPath, '{target}') \
             }}"
        );
        run_powershell(&ps)?;
        artifacts.path_entries.push(entry_dir);
    }

    Ok(artifacts)
}

pub fn unregister_app(artifacts: &RegistrationArtifacts, scope: InstallScope) -> Result<()> {
    for shortcut in &artifacts.shortcuts {
        let p = Path::new(shortcut);
        if p.exists() {
            let _ = std::fs::remove_file(p);
        }
    }

    for key in &artifacts.registry_keys {
        let mut cmd = Command::new("reg");
        cmd.args(["delete", key, "/f"]);
        configure_hidden_window(&mut cmd);
        let _ = cmd.output();
    }

    let target = match scope {
        InstallScope::User => "User",
        InstallScope::Machine => "Machine",
    };
    for entry in &artifacts.path_entries {
        let esc = escape_ps(entry);
        let ps = format!(
            "$p = [Environment]::GetEnvironmentVariable('Path', '{target}'); \
             $parts = ($p -split ';') | Where-Object {{ $_ -ne '' -and $_ -ne '{esc}' }}; \
             [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), '{target}')"
        );
        let _ = run_powershell(&ps);
    }

    Ok(())
}

/// Returns the unique rInstaller backup path (`<filename>.rinst-old`) so `app.exe` and
/// `app.dll` never collide and user `*.old` files are never touched.
pub fn rinst_old_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".rinst-old");
    PathBuf::from(os)
}

/// Replaces a potentially running Windows executable by renaming the old file to `.rinst-old`
/// before moving the replacement into place, then immediately removing `.rinst-old` if unlocked.
/// If moving the replacement fails, the original file is restored from `.rinst-old`.
pub fn replace_locked_binary(target: &Path, replacement: &Path) -> Result<()> {
    let mut backup_path: Option<PathBuf> = None;
    if target.exists() {
        let backup = rinst_old_path(target);
        if backup.exists() {
            let _ = std::fs::remove_file(&backup);
        }
        std::fs::rename(target, &backup)?;
        backup_path = Some(backup);
    }
    if let Some(parent) = target.parent()
        && let Err(err) = std::fs::create_dir_all(parent)
    {
        if let Some(ref backup) = backup_path {
            let _ = std::fs::rename(backup, target);
        }
        return Err(err.into());
    }
    if let Err(err) = std::fs::rename(replacement, target) {
        if let Some(ref backup) = backup_path {
            let _ = std::fs::rename(backup, target);
        }
        return Err(err.into());
    }
    if let Some(backup) = backup_path {
        let _ = std::fs::remove_file(backup);
    }
    Ok(())
}

/// Formats the raw `cmd.exe` argument string for `schedule_self_delete`.
pub(crate) fn format_self_delete_raw_arg(agent_exe: &Path, install_dir: &Path) -> String {
    let exe_str = agent_exe.to_string_lossy().replace('"', "");
    let old_str = rinst_old_path(agent_exe).to_string_lossy().replace('"', "");
    let rinst_dir = install_dir
        .join(".rinstaller")
        .to_string_lossy()
        .replace('"', "");
    let dir_str = install_dir.to_string_lossy().replace('"', "");
    format!(
        "/C \"for /L %i in (1,1,30) do (del /f /q \"{old_str}\" 2>nul & del /f /q \"{exe_str}\" 2>nul & if not exist \"{exe_str}\" (rmdir \"{rinst_dir}\" 2>nul & rmdir \"{dir_str}\" 2>nul & exit /b 0) & ping -n 3 127.0.0.1 > nul)\""
    )
}

/// Spawns a detached `cmd` process that waits for the uninstaller to exit (retrying up to ~60s),
/// deletes only the uninstaller executable (and any `.old` copy), and removes `.rinstaller` and
/// `install_dir` **only if they are empty** (never wiping user data).
pub fn schedule_self_delete(agent_exe: &Path, install_dir: &Path) -> Result<()> {
    let raw = format_self_delete_raw_arg(agent_exe, install_dir);
    let mut cmd = Command::new("cmd");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.raw_arg(&raw);
    }
    #[cfg(not(target_os = "windows"))]
    {
        cmd.arg(&raw);
    }
    configure_hidden_window(&mut cmd);
    cmd.spawn()?;
    Ok(())
}
