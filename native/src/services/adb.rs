// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// ADB groundwork for the Android bridge: locate adb, list devices, connect wirelessly.
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub struct AdbDevice {
    pub serial: String,
    pub state: String,
    pub model: String,
}

/// Find an adb executable: TDN_ADB, PATH, the installed TwinDesk bundle, or the repo vendor folder.
pub fn find_adb() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("TDN_ADB") {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    if Command::new("adb").arg("version").output().map(|o| o.status.success()).unwrap_or(false) {
        return Some(PathBuf::from("adb"));
    }
    let mut candidates: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Program Files\TwinDesk\resources\app\windows\vendor\adb\adb.exe"),
        PathBuf::from(r"C:\Program Files\TwinDesk\resources\app\windows\vendor\adb\adb.exe"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..6 {
            if let Some(d) = dir {
                candidates.push(d.join("upstream").join("windows").join("vendor").join("adb").join("adb.exe"));
                candidates.push(d.join("vendor").join("adb").join("adb.exe"));
                dir = d.parent().map(|p| p.to_path_buf());
            } else {
                break;
            }
        }
    }
    candidates.into_iter().find(|p| p.exists())
}

pub fn version(adb: &Path) -> String {
    match Command::new(adb).arg("version").output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or("adb").trim().to_string(),
        Ok(o) => format!("adb error: {}", String::from_utf8_lossy(&o.stderr).trim()),
        Err(e) => format!("adb could not run: {e}"),
    }
}

/// Parse `adb devices -l` output.
pub fn parse_devices(text: &str) -> Vec<AdbDevice> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("List of devices") || line.starts_with('*') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let serial = match parts.next() { Some(s) => s.to_string(), None => continue };
        let state = match parts.next() { Some(s) => s.to_string(), None => continue };
        let mut model = String::new();
        for p in parts {
            if let Some(m) = p.strip_prefix("model:") {
                model = m.replace('_', " ");
            }
        }
        out.push(AdbDevice { serial, state, model });
    }
    out
}

pub fn list_devices(adb: &Path) -> Result<Vec<AdbDevice>, String> {
    let out = Command::new(adb).args(["devices", "-l"]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        return Err(format!("adb devices failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(parse_devices(&text))
}

/// `adb connect <ip:port>` for wireless debugging.
pub fn connect(adb: &Path, address: &str) -> Result<String, String> {
    let addr = address.trim();
    if addr.is_empty() || !addr.contains(':') {
        return Err("Enter the phone's wireless debugging address as ip:port (e.g. 192.168.1.40:37123)".into());
    }
    let out = Command::new(adb).args(["connect", addr]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() {
        Ok(text)
    } else {
        Err(if text.is_empty() { "adb connect failed".into() } else { text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_adb_devices_output() {
        let text = "* daemon not running; starting now at tcp:5037\n* daemon started successfully\nList of devices attached\n192.168.1.40:37123   device product:panther model:Pixel_7 device:panther transport_id:1\nemulator-5554\toffline\n\n";
        let d = parse_devices(text);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].serial, "192.168.1.40:37123");
        assert_eq!(d[0].state, "device");
        assert_eq!(d[0].model, "Pixel 7");
        assert_eq!(d[1].serial, "emulator-5554");
        assert_eq!(d[1].state, "offline");
        assert_eq!(d[1].model, "");
        assert!(parse_devices("List of devices attached\n\n").is_empty());
    }
}
