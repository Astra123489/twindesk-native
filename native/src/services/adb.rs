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


/// Run `adb -s <serial> shell <command>` and return trimmed stdout.
pub fn shell(adb: &Path, serial: &str, command: &str) -> Result<String, String> {
    let out = Command::new(adb).args(["-s", serial, "shell", command]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(format!("adb shell failed: {}", String::from_utf8_lossy(&out.stderr).trim())) }
}

/// Battery level from `dumpsys battery` output.
pub fn parse_battery_level(dumpsys: &str) -> Option<u32> {
    for line in dumpsys.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("level:") {
            if let Ok(n) = rest.trim().parse::<u32>() {
                return Some(n.min(100));
            }
        }
    }
    None
}

pub fn is_png(bytes: &[u8]) -> bool {
    bytes.len() > 8 && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])
}

/// Basic device facts via adb shell: manufacturer, model, Android release, SDK and battery.
pub fn device_info(adb: &Path, serial: &str) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for (label, prop) in [
        ("Manufacturer", "getprop ro.product.manufacturer"),
        ("Model", "getprop ro.product.model"),
        ("Android", "getprop ro.build.version.release"),
        ("SDK", "getprop ro.build.version.sdk"),
    ] {
        let v = shell(adb, serial, prop).unwrap_or_default();
        out.push((label.to_string(), if v.is_empty() { "—".into() } else { v }));
    }
    let battery = shell(adb, serial, "dumpsys battery").ok().and_then(|t| parse_battery_level(&t));
    out.push(("Battery".to_string(), battery.map(|b| format!("{b}%")).unwrap_or_else(|| "—".into())));
    Ok(out)
}

/// Grab a single PNG screenshot from the phone with `adb exec-out screencap -p`.
pub fn screencap(adb: &Path, serial: &str) -> Result<Vec<u8>, String> {
    let out = Command::new(adb).args(["-s", serial, "exec-out", "screencap", "-p"]).output().map_err(|e| format!("adb could not run: {e}"))?;
    if !out.status.success() {
        return Err(format!("screencap failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    if !is_png(&out.stdout) {
        return Err(format!("screencap did not return a PNG ({} bytes). Is the device authorised and unlocked?", out.stdout.len()));
    }
    Ok(out.stdout)
}


#[derive(Clone, Debug, PartialEq)]
pub struct AdbFile {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub perms: String,
}

/// Quote an argument for Android's toybox sh (single quotes, embedded quotes escaped).
pub fn shell_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
}

/// Parse `ls -la` output from Android (toybox). Best-effort across common formats.
pub fn parse_ls(text: &str) -> Vec<AdbFile> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim_end();
        let t = line.trim_start();
        if t.is_empty() || t.starts_with("total ") {
            continue;
        }
        let perms = match t.split_whitespace().next() { Some(p) if p.len() >= 10 => p.to_string(), _ => continue };
        let is_dir = perms.starts_with('d');
        // name is everything after the 7th whitespace-separated field (perms links owner group size date time name)
        let mut idx = 0usize;
        let bytes = t.as_bytes();
        let mut fields = 0;
        while idx < bytes.len() && fields < 7 {
            while idx < bytes.len() && bytes[idx].is_ascii_whitespace() { idx += 1; }
            while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() { idx += 1; }
            fields += 1;
        }
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() { idx += 1; }
        if idx >= bytes.len() { continue; }
        let mut name = t[idx..].to_string();
        if let Some((n, _)) = name.split_once(" -> ") { name = n.to_string(); }
        if name == "." || name == ".." { continue; }
        let size = t.split_whitespace().nth(4).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        out.push(AdbFile { name, is_dir, size, perms });
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

pub fn list_dir(adb: &Path, serial: &str, dir: &str) -> Result<Vec<AdbFile>, String> {
    let cmd = format!("ls -la {}", shell_quote(dir));
    let text = shell(adb, serial, &cmd)?;
    if text.contains("No such file or directory") || text.contains("Permission denied") {
        return Err(text.lines().next().unwrap_or("Cannot list that folder").to_string());
    }
    Ok(parse_ls(&text))
}

/// Pull a remote file into a local folder with `adb pull`. Returns the local path.
pub fn pull(adb: &Path, serial: &str, remote: &str, local_dir: &Path) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(local_dir).map_err(|e| e.to_string())?;
    let name = remote.trim_end_matches('/').rsplit('/').next().unwrap_or("file");
    if name.is_empty() || name == "." || name == ".." {
        return Err("Not a file path".into());
    }
    let target = crate::net::unique_path(local_dir, name);
    let out = Command::new(adb).args(["-s", serial, "pull", remote, &target.to_string_lossy()]).output().map_err(|e| format!("adb could not run: {e}"))?;
    if out.status.success() && target.exists() {
        Ok(target)
    } else {
        Err(format!("adb pull failed: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string())
    }
}


pub fn remote_join(dir: &str, name: &str) -> String {
    if dir.ends_with('/') { format!("{dir}{name}") } else { format!("{dir}/{name}") }
}

/// Refuse obviously catastrophic delete targets.
pub fn is_safe_remote_delete(remote: &str) -> bool {
    let r = remote.trim();
    if !r.starts_with('/') || r.ends_with('/') { return false; }
    let lower = r.to_lowercase();
    let forbidden = ["/", "/sdcard", "/storage", "/storage/emulated", "/storage/emulated/0", "/system", "/data", "/data/media", "/data/media/0", "/mnt", "/vendor", "/proc", "/etc"];
    !forbidden.contains(&lower.as_str())
}

/// Upload a local file into a remote folder with `adb push`.
pub fn push(adb: &Path, serial: &str, local: &Path, remote_dir: &str) -> Result<String, String> {
    if !local.is_file() {
        return Err("Not a file".into());
    }
    let target = if remote_dir.ends_with('/') { remote_dir.to_string() } else { format!("{remote_dir}/") };
    let out = Command::new(adb).args(["-s", serial, "push", &local.to_string_lossy(), &target]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(if text.is_empty() { "adb push failed".into() } else { text }) }
}

/// Delete a remote file/folder with `adb shell rm -rf -- <quoted path>` after safety checks.
pub fn remove(adb: &Path, serial: &str, remote: &str) -> Result<String, String> {
    if !is_safe_remote_delete(remote) {
        return Err("Refusing to delete that path (safety check)".into());
    }
    let cmd = format!("rm -rf -- {}", shell_quote(remote));
    let out = Command::new(adb).args(["-s", serial, "shell", &cmd]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(if text.is_empty() { "adb rm failed".into() } else { text }) }
}


/// Validate inputs for `adb pair <ip:port> <code>`.
pub fn validate_pair_input(addr: &str, code: &str) -> Result<(), String> {
    let a = addr.trim();
    if !a.contains(':') || a.starts_with(':') || a.ends_with(':') {
        return Err("Enter the pairing address as ip:port shown under Pair device with pairing code".into());
    }
    let c = code.trim();
    if c.len() < 4 || c.len() > 12 || !c.chars().all(|ch| ch.is_ascii_digit()) {
        return Err("Enter the numeric pairing code shown on the phone".into());
    }
    Ok(())
}

/// Pair with an Android device using wireless debugging (`adb pair <ip:port> <code>`).
pub fn pair(adb: &Path, addr: &str, code: &str) -> Result<String, String> {
    validate_pair_input(addr, code)?;
    let out = Command::new(adb).args(["pair", addr.trim(), code.trim()]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() && !text.to_lowercase().contains("failed") {
        Ok(if text.is_empty() { "Paired".into() } else { text })
    } else {
        Err(if text.is_empty() { "adb pair failed".into() } else { text })
    }
}


/// Install (or upgrade) an APK on the device with `adb install -r`.
pub fn install_apk(adb: &Path, serial: &str, apk: &Path) -> Result<String, String> {
    if !apk.is_file() {
        return Err("APK file not found".into());
    }
    if apk.extension().map(|e| !e.to_string_lossy().eq_ignore_ascii_case("apk")).unwrap_or(true) {
        return Err("Choose an .apk file".into());
    }
    let out = Command::new(adb).args(["-s", serial, "install", "-r", &apk.to_string_lossy()]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() && text.to_lowercase().contains("success") {
        Ok(if text.is_empty() { "Installed".into() } else { text })
    } else {
        Err(if text.is_empty() { "adb install failed".into() } else { text })
    }
}


/// Tap at phone pixel coordinates with `adb shell input tap`.
pub fn input_tap(adb: &Path, serial: &str, x: u32, y: u32) -> Result<String, String> {
    shell(adb, serial, &format!("input tap {x} {y}"))
}

/// Send an Android key event (3=Home, 4=Back, 187=Recent, 26=Power).
pub fn keyevent(adb: &Path, serial: &str, key: i32) -> Result<String, String> {
    shell(adb, serial, &format!("input keyevent {key}"))
}


/// Escape text for `adb shell input text` (spaces become %s, shell-quoted).
pub fn escape_input_text(text: &str) -> String {
    text.replace(' ', "%s").replace('\n', "")
}

/// Type text into the focused field on the phone with `adb shell input text`.
pub fn input_text(adb: &Path, serial: &str, text: &str) -> Result<String, String> {
    let escaped = escape_input_text(text);
    if escaped.is_empty() {
        return Err("Nothing to type".into());
    }
    shell(adb, serial, &format!("input text {}", shell_quote(&escaped)))
}


/// Swipe between two phone pixel points with `adb shell input swipe`.
pub fn input_swipe(adb: &Path, serial: &str, x1: u32, y1: u32, x2: u32, y2: u32, duration_ms: u32) -> Result<String, String> {
    shell(adb, serial, &format!("input swipe {x1} {y1} {x2} {y2} {duration_ms}"))
}


/// Disconnect a wireless ADB device (`adb disconnect <ip:port>`).
pub fn disconnect(adb: &Path, serial: &str) -> Result<String, String> {
    let out = Command::new(adb).args(["disconnect", serial]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() { Ok(if text.is_empty() { "Disconnected".into() } else { text }) } else { Err(if text.is_empty() { "adb disconnect failed".into() } else { text }) }
}


/// Open the phone's main Settings screen.
pub fn open_settings(adb: &Path, serial: &str) -> Result<String, String> {
    shell(adb, serial, "am start -a android.settings.SETTINGS")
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

    #[test]
    fn parses_battery_and_png_signature() {
        let d = "Current Battery Service state:\n  AC powered: false\n  level: 87\n  scale: 100\n";
        assert_eq!(parse_battery_level(d), Some(87));
        assert_eq!(parse_battery_level("no battery"), None);
        assert!(is_png(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0]));
        assert!(!is_png(b"not a png"));
    }

    #[test]
    fn parse_ls_sorts_dirs_first_and_skips_dot_entries() {
        let text = "total 8\n-rw-rw---- 1 u0_a1 everybody 5 2025-01-01 00:00 b.txt\ndrwxrwx--x 2 root sdcard_rw 4096 2025-01-01 00:00 Zdir\n-rw-rw---- 1 u0_a1 everybody 5 2025-01-01 00:00 a.txt\ndrwxrwx--x 2 root sdcard_rw 4096 2025-01-01 00:00 .\n";
        let f = parse_ls(text);
        assert_eq!(f.len(), 3);
        assert!(f[0].is_dir && f[0].name == "Zdir");
        assert_eq!(f[1].name, "a.txt");
        assert_eq!(f[2].name, "b.txt");
    }

    #[test]
    fn parses_android_ls_and_quotes() {
        let text = "total 24\ndrwxrwx--x 2 root sdcard_rw 4096 2025-12-01 10:00 DCIM\n-rw-rw---- 1 u0_a123 everybody 12345 2025-12-02 08:15 My Photo.jpg\nlrwxrwxrwx 1 root root 21 2025-01-01 00:00 link -> /sdcard/DCIM\n";
        let f = parse_ls(text);
        assert_eq!(f.len(), 3);
        assert!(f[0].is_dir);
        assert_eq!(f[0].name, "DCIM");
        assert!(f.iter().any(|x| x.name == "My Photo.jpg" && x.size == 12345 && !x.is_dir));
        assert!(f.iter().any(|x| x.name == "link"));
        assert_eq!(shell_quote("/sdcard/My Files"), "'/sdcard/My Files'");
        assert_eq!(shell_quote("a'b"), "'a'\\''b'");
        assert_eq!(remote_join("/sdcard/", "a.txt"), "/sdcard/a.txt");
        assert_eq!(remote_join("/sdcard/DCIM", "a.txt"), "/sdcard/DCIM/a.txt");
        assert!(is_safe_remote_delete("/sdcard/DCIM/a.jpg"));
        assert!(!is_safe_remote_delete("/"));
        assert!(!is_safe_remote_delete("/sdcard"));
        assert!(!is_safe_remote_delete("/sdcard/"));
        assert!(!is_safe_remote_delete("/storage/emulated/0"));
        assert!(!is_safe_remote_delete("relative/path"));
        assert!(validate_pair_input("192.168.1.40:37123", "123456").is_ok());
        assert!(validate_pair_input("192.168.1.40", "123456").is_err());
        assert!(validate_pair_input("192.168.1.40:37123", "abc").is_err());
        assert!(validate_pair_input("192.168.1.40:37123", "12").is_err());
        assert_eq!(escape_input_text("hello world"), "hello%sworld");
        assert_eq!(escape_input_text("a\nb"), "ab");
    }
}
