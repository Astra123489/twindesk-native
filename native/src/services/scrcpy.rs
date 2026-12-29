// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// scrcpy bridge: if the user has scrcpy installed (a separate open-source tool), launch it for the
// selected Android device to get live H.264 mirroring + mouse/keyboard control in its own window.
// In-app H.264 decoding/mirroring is still planned; nothing is bundled or downloaded here.
use std::path::PathBuf;

/// Look for scrcpy.exe in the given directories (in order).
pub fn find_in_dirs(dirs: &[PathBuf]) -> Option<PathBuf> {
    for d in dirs {
        for name in ["scrcpy.exe", "scrcpy"] {
            let c = d.join(name);
            if c.is_file() {
                return Some(c);
            }
        }
    }
    None
}

/// Find scrcpy: TDN_SCRCPY env override, PATH, TwinDesk's vendor folder and common install locations.
pub fn find_scrcpy() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("TDN_SCRCPY") {
        let pb = PathBuf::from(p.trim());
        if pb.is_file() {
            return Some(pb);
        }
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    dirs.push(PathBuf::from(r"C://Program Files//TwinDesk//resources//app//windows//vendor//scrcpy"));
    dirs.push(PathBuf::from(r"C://Program Files//TwinDesk//resources//app//windows//vendor"));
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(PathBuf::from(&local).join("Microsoft\\WinGet\\Links"));
        dirs.push(PathBuf::from(&local).join("Programs\\scrcpy"));
    }
    if let Ok(pd) = std::env::var("ProgramData") {
        dirs.push(PathBuf::from(&pd).join("chocolatey\\bin"));
    }
    find_in_dirs(&dirs)
}

/// Arguments passed to scrcpy for a device.
pub fn scrcpy_args(serial: &str) -> Vec<String> {
    vec![
        "-s".into(),
        serial.to_string(),
        "--stay-awake".into(),
        "--window-title".into(),
        format!("TwinDesk Mirror - {serial}"),
    ]
}

/// Launch scrcpy for `serial`. Returns the scrcpy path used, or a clear error when it is missing.
pub fn launch(serial: &str) -> Result<PathBuf, String> {
    let exe = find_scrcpy().ok_or_else(|| {
        "scrcpy was not found. Install it (for example: winget install Genymobile.scrcpy) or set TDN_SCRCPY to scrcpy.exe, then try again. In-app H.264 mirroring is still planned.".to_string()
    })?;
    let mut cmd = std::process::Command::new(&exe);
    cmd.args(scrcpy_args(serial));
    cmd.spawn().map_err(|e| format!("Could not start scrcpy: {e}"))?;
    Ok(exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_scrcpy_in_dirs_and_builds_args() {
        let dir = std::env::temp_dir().join(format!("tdn-scrcpy-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let empty = dir.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(find_in_dirs(&[empty.clone()]), None);
        let fake = dir.join("scrcpy.exe");
        std::fs::write(&fake, b"MZ fake").unwrap();
        assert_eq!(find_in_dirs(&[empty.clone(), dir.clone()]), Some(fake));
        let args = scrcpy_args("192.168.1.40:37123");
        assert_eq!(args[0], "-s");
        assert_eq!(args[1], "192.168.1.40:37123");
        assert!(args.contains(&"--stay-awake".to_string()));
        assert!(args.contains(&"TwinDesk Mirror - 192.168.1.40:37123".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
