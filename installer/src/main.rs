// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Per-user installer for TwinDesk Native: copies the embedded app to %LOCALAPPDATA%\Programs\TwinDesk Native,
// creates Desktop + Start Menu shortcuts, registers an "Apps & features" uninstall entry (HKCU) and
// optionally launches the app. `--uninstall` removes everything again. No administrator rights needed.
#![windows_subsystem = "windows"]
use std::path::{Path, PathBuf};
use windows::core::{Interface, PCWSTR};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::{RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_DWORD, REG_SZ};
use windows::Win32::UI::Shell::{IShellLinkW, SHGetKnownFolderPath, ShellLink, FOLDERID_Desktop, FOLDERID_Programs, KF_FLAG_DEFAULT};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const APP_EXE: &[u8] = include_bytes!("../../native/target/release/twindesk-native.exe");
const APP_NAME: &str = "TwinDesk Native";
const REG_UNINSTALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\TwinDeskNative";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok()?;
        CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
        Some(PathBuf::from(s))
    }
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn install_dir() -> PathBuf {
    local_app_data().join("Programs").join(APP_NAME)
}

fn shortcut(lnk: &Path, target: &Path, args: &str, workdir: &Path, desc: &str) -> bool {
    unsafe {
        let link: IShellLinkW = match CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) {
            Ok(l) => l,
            Err(_) => return false,
        };
        let t = wide(&target.to_string_lossy());
        let _ = link.SetPath(PCWSTR(t.as_ptr()));
        let w = wide(&workdir.to_string_lossy());
        let _ = link.SetWorkingDirectory(PCWSTR(w.as_ptr()));
        if !args.is_empty() {
            let a = wide(args);
            let _ = link.SetArguments(PCWSTR(a.as_ptr()));
        }
        let d = wide(desc);
        let _ = link.SetDescription(PCWSTR(d.as_ptr()));
        let _ = link.SetIconLocation(PCWSTR(t.as_ptr()), 0);
        let file: IPersistFile = match link.cast() {
            Ok(f) => f,
            Err(_) => return false,
        };
        let l = wide(&lnk.to_string_lossy());
        file.Save(PCWSTR(l.as_ptr()), true).is_ok()
    }
}

fn reg_set_str(key: HKEY, name: &str, value: &str) {
    let n = wide(name);
    let v = wide(value);
    let bytes: Vec<u8> = v.iter().flat_map(|u| u.to_le_bytes()).collect();
    unsafe {
        let _ = RegSetValueExW(key, PCWSTR(n.as_ptr()), None, REG_SZ, Some(&bytes));
    }
}

fn reg_set_dword(key: HKEY, name: &str, value: u32) {
    let n = wide(name);
    let v = value.to_le_bytes();
    unsafe {
        let _ = RegSetValueExW(key, PCWSTR(n.as_ptr()), None, REG_DWORD, Some(&v));
    }
}

fn register_uninstall(dir: &Path) {
    unsafe {
        let mut key = HKEY::default();
        let path = wide(REG_UNINSTALL);
        if RegCreateKeyExW(HKEY_CURRENT_USER, PCWSTR(path.as_ptr()), None, PCWSTR::null(), Default::default(), KEY_WRITE, None, &mut key, None) != windows::Win32::Foundation::ERROR_SUCCESS {
            return;
        }
        let exe = dir.join("twindesk-native.exe");
        let un = dir.join("Uninstall TwinDesk Native.exe");
        reg_set_str(key, "DisplayName", APP_NAME);
        reg_set_str(key, "DisplayVersion", VERSION);
        reg_set_str(key, "Publisher", "TwinDesk Native contributors");
        reg_set_str(key, "InstallLocation", &dir.to_string_lossy());
        reg_set_str(key, "DisplayIcon", &exe.to_string_lossy());
        reg_set_str(key, "UninstallString", &format!("\"{}\" --uninstall", un.to_string_lossy()));
        reg_set_str(key, "QuietUninstallString", &format!("\"{}\" --uninstall --silent", un.to_string_lossy()));
        reg_set_dword(key, "NoModify", 1);
        reg_set_dword(key, "NoRepair", 1);
        let kb = (APP_EXE.len() / 1024) as u32;
        reg_set_dword(key, "EstimatedSize", kb);
        let _ = RegCloseKey(key);
    }
}

fn shortcut_paths() -> (Option<PathBuf>, Option<PathBuf>) {
    let desktop = known_folder(&FOLDERID_Desktop).map(|d| d.join(format!("{APP_NAME}.lnk")));
    let start = known_folder(&FOLDERID_Programs).map(|d| d.join(format!("{APP_NAME}.lnk")));
    (desktop, start)
}

fn install(silent: bool) -> i32 {
    let dir = install_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("Could not create {}: {e}", dir.display());
        return 1;
    }
    let exe = dir.join("twindesk-native.exe");
    if let Err(e) = std::fs::write(&exe, APP_EXE) {
        eprintln!("Could not write {}: {e}", exe.display());
        return 1;
    }
    let _ = std::fs::write(dir.join("VERSION.txt"), format!("{APP_NAME} {VERSION}\n"));
    // Keep a copy of this installer as the uninstaller.
    if let Ok(me) = std::env::current_exe() {
        let un = dir.join("Uninstall TwinDesk Native.exe");
        if me != un {
            let _ = std::fs::copy(&me, &un);
        }
    }
    let (desktop, start) = shortcut_paths();
    let mut made = 0;
    if let Some(p) = &desktop {
        if shortcut(p, &exe, "", &dir, "TwinDesk Native") {
            made += 1;
        }
    }
    if let Some(p) = &start {
        if shortcut(p, &exe, "", &dir, "TwinDesk Native") {
            made += 1;
        }
    }
    let un = dir.join("Uninstall TwinDesk Native.exe");
    if let Some(p) = &start {
        let _ = shortcut(&p.with_file_name(format!("Uninstall {APP_NAME}.lnk")), &un, "--uninstall", &dir, "Uninstall TwinDesk Native");
    }
    register_uninstall(&dir);
    if !silent {
        let msg = format!("{APP_NAME} {VERSION} was installed for your user:\n{}\n\nShortcuts: Desktop and Start Menu ({made} created).", dir.display());
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::MessageBoxW(None, PCWSTR(wide(&msg).as_ptr()), PCWSTR(wide(APP_NAME).as_ptr()), Default::default());
        }
    }
    0
}

fn uninstall(silent: bool) -> i32 {
    let dir = install_dir();
    let (desktop, start) = shortcut_paths();
    if let Some(p) = &desktop {
        let _ = std::fs::remove_file(p);
    }
    if let Some(p) = &start {
        let _ = std::fs::remove_file(p);
        let _ = std::fs::remove_file(p.with_file_name(format!("Uninstall {APP_NAME}.lnk")));
    }
    unsafe {
        let path = wide(REG_UNINSTALL);
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(path.as_ptr()));
    }
    // Remove the app; the running uninstaller deletes the folder after it exits.
    let exe = dir.join("twindesk-native.exe");
    let _ = std::fs::remove_file(&exe);
    let _ = std::fs::remove_file(dir.join("VERSION.txt"));
    let _ = std::fs::remove_file(dir.join("Uninstall TwinDesk Native.exe"));
    let _ = std::fs::remove_dir_all(&dir);
    if !silent {
        unsafe {
            let msg = format!("{APP_NAME} was removed from:\n{}", dir.display());
            let _ = windows::Win32::UI::WindowsAndMessaging::MessageBoxW(None, PCWSTR(wide(&msg).as_ptr()), PCWSTR(wide(APP_NAME).as_ptr()), Default::default());
        }
    }
    0
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).map(|a| a.to_lowercase()).collect();
    let silent = args.iter().any(|a| a == "--silent" || a == "/s");
    let uninstall_mode = args.iter().any(|a| a == "--uninstall" || a == "/u");
    let no_launch = args.iter().any(|a| a == "--no-launch");
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let code = if uninstall_mode { uninstall(silent) } else { install(silent) };
    if code == 0 && !uninstall_mode && !no_launch && !silent {
        let exe = install_dir().join("twindesk-native.exe");
        let _ = std::process::Command::new(exe).current_dir(install_dir()).spawn();
    }
    std::process::exit(code);
}
