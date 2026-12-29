use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const APP_NAME: &str = "Open Browser";
pub const COMPANY_NAME: &str = "Open Soft";
pub const APP_VERSION: &str = "1.0.0";
pub const EXE_NAME: &str = "open-browser.exe";
pub const UNINSTALLER_NAME: &str = "uninstall.exe";
pub const ICON_NAME: &str = "open-browser.ico";
pub const UNINSTALL_REG_KEY: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenBrowser";

// Embedded release payload
pub const APP_EXE_BYTES: &[u8] = include_bytes!("../../target/release/open-browser.exe");
pub const APP_ICO_BYTES: &[u8] = include_bytes!("../../assets/open-browser.ico");

#[derive(Debug, Clone, Deserialize)]
pub struct InstallOptions {
    pub install_dir: String,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub launch_after: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProgressEvent {
    pub percent: u8,
    pub message: String,
    pub done: bool,
    pub error: Option<String>,
    pub exe_path: Option<String>,
}

pub fn default_install_dir() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("OpenSoft").join("OpenBrowser")
}

pub fn run_install<F: Fn(ProgressEvent)>(opts: &InstallOptions, emit: F) {
    let dir = PathBuf::from(opts.install_dir.trim());
    let exe_path = dir.join(EXE_NAME);
    let ico_path = dir.join(ICON_NAME);
    let uninst_path = dir.join(UNINSTALLER_NAME);

    emit(ProgressEvent {
        percent: 10,
        message: "Checking running instances...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    stop_running_browser();

    emit(ProgressEvent {
        percent: 25,
        message: "Creating installation folder...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    if let Err(err) = fs::create_dir_all(&dir) {
        emit(ProgressEvent {
            percent: 0,
            message: "Installation failed".to_string(),
            done: true,
            error: Some(format!("Could not create folder: {err}")),
            exe_path: None,
        });
        return;
    }

    emit(ProgressEvent {
        percent: 48,
        message: "Installing Open Browser executable...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    if let Err(err) = fs::write(&exe_path, APP_EXE_BYTES) {
        emit(ProgressEvent {
            percent: 0,
            message: "Installation failed".to_string(),
            done: true,
            error: Some(format!("Failed to write {EXE_NAME}: {err}")),
            exe_path: None,
        });
        return;
    }

    let _ = fs::write(&ico_path, APP_ICO_BYTES);

    // Copy this installer binary as uninstall.exe for Windows Settings -> Installed Apps
    if let Ok(self_exe) = std::env::current_exe() {
        let _ = fs::copy(&self_exe, &uninst_path);
    }

    emit(ProgressEvent {
        percent: 72,
        message: "Creating shortcuts...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    if opts.desktop_shortcut {
        if let Some(desktop) = dirs::desktop_dir() {
            let lnk = desktop.join(format!("{APP_NAME}.lnk"));
            let _ = create_shortcut(&lnk, &exe_path, &dir, &ico_path, "Open Browser — Browse Beyond Limits");
        }
    }
    if opts.start_menu_shortcut {
        if let Some(start_menu) = start_menu_programs_dir() {
            let group = start_menu.join(COMPANY_NAME);
            let _ = fs::create_dir_all(&group);
            let lnk = group.join(format!("{APP_NAME}.lnk"));
            let _ = create_shortcut(&lnk, &exe_path, &dir, &ico_path, "Open Browser — Browse Beyond Limits");
        }
    }

    emit(ProgressEvent {
        percent: 88,
        message: "Registering with Windows...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    register_uninstall_entry(&dir, &exe_path, &ico_path, &uninst_path);

    emit(ProgressEvent {
        percent: 100,
        message: "Open Browser is ready!".to_string(),
        done: true,
        error: None,
        exe_path: Some(exe_path.to_string_lossy().to_string()),
    });
}

pub fn run_uninstall<F: Fn(ProgressEvent)>(install_dir: &Path, emit: F) {
    emit(ProgressEvent {
        percent: 15,
        message: "Closing running Open Browser windows...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    stop_running_browser();

    emit(ProgressEvent {
        percent: 40,
        message: "Removing shortcuts...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    if let Some(desktop) = dirs::desktop_dir() {
        let _ = fs::remove_file(desktop.join(format!("{APP_NAME}.lnk")));
    }
    if let Some(start_menu) = start_menu_programs_dir() {
        let group = start_menu.join(COMPANY_NAME);
        let _ = fs::remove_file(group.join(format!("{APP_NAME}.lnk")));
        let _ = fs::remove_dir(&group);
    }

    emit(ProgressEvent {
        percent: 65,
        message: "Removing Windows registration...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    let _ = Command::new("reg")
        .args(["delete", UNINSTALL_REG_KEY, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();

    emit(ProgressEvent {
        percent: 85,
        message: "Removing application files...".to_string(),
        done: false,
        error: None,
        exe_path: None,
    });
    let _ = fs::remove_file(install_dir.join(EXE_NAME));
    let _ = fs::remove_file(install_dir.join(ICON_NAME));

    // Schedule removal of uninstall.exe and the folder after this process exits
    let dir_str = install_dir.to_string_lossy().replace('\'', "''");
    let cleanup = format!(
        "Start-Sleep -Seconds 2; Remove-Item -LiteralPath '{dir_str}' -Recurse -Force -ErrorAction SilentlyContinue"
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &cleanup])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();

    emit(ProgressEvent {
        percent: 100,
        message: "Open Browser has been uninstalled.".to_string(),
        done: true,
        error: None,
        exe_path: None,
    });
}

pub fn launch_browser(exe_path: &str) {
    let _ = Command::new(exe_path).spawn();
}

fn stop_running_browser() {
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", EXE_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

fn start_menu_programs_dir() -> Option<PathBuf> {
    let appdata = dirs::data_dir()?;
    Some(
        appdata
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs"),
    )
}

fn create_shortcut(
    lnk_path: &Path,
    target: &Path,
    work_dir: &Path,
    icon_path: &Path,
    description: &str,
) -> Result<(), std::io::Error> {
    let esc = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let desc_esc = description.replace('\'', "''");
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $sc = $ws.CreateShortcut('{}'); \
         $sc.TargetPath = '{}'; \
         $sc.WorkingDirectory = '{}'; \
         $sc.IconLocation = '{},0'; \
         $sc.Description = '{}'; \
         $sc.Save()",
        esc(lnk_path),
        esc(target),
        esc(work_dir),
        esc(icon_path),
        desc_esc
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    Ok(())
}

fn register_uninstall_entry(dir: &Path, exe: &Path, ico: &Path, uninst: &Path) {
    let size_kb = (APP_EXE_BYTES.len() as u64 / 1024).max(1);
    let uninstall_cmd = format!("\"{}\" --uninstall", uninst.to_string_lossy());
    let entries: &[(&str, &str, String)] = &[
        ("DisplayName", "REG_SZ", APP_NAME.to_string()),
        ("DisplayVersion", "REG_SZ", APP_VERSION.to_string()),
        ("Publisher", "REG_SZ", COMPANY_NAME.to_string()),
        ("DisplayIcon", "REG_SZ", format!("{},0", ico.to_string_lossy())),
        ("InstallLocation", "REG_SZ", dir.to_string_lossy().to_string()),
        ("UninstallString", "REG_SZ", uninstall_cmd),
        ("NoModify", "REG_DWORD", "1".to_string()),
        ("NoRepair", "REG_DWORD", "1".to_string()),
        ("EstimatedSize", "REG_DWORD", size_kb.to_string()),
        ("Comments", "REG_SZ", format!("{} — {}", APP_NAME, exe.to_string_lossy())),
    ];
    for (name, typ, val) in entries {
        let _ = Command::new("reg")
            .args(["add", UNINSTALL_REG_KEY, "/v", name, "/t", typ, "/d", val, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
}
