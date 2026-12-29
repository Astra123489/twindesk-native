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
#[derive(Clone, Debug, PartialEq)]
pub struct PhoneNotification {
    pub package: String,
    pub title: String,
    pub text: String,
}

fn dumpsys_value(v: &str) -> Option<String> {
    let v = v.trim();
    if v.is_empty() || v == "null" {
        return None;
    }
    // Typical form: String (Alice) or SpannableString (text)
    if let Some(start) = v.find('(') {
        if v.ends_with(')') {
            let inner = v[start + 1..v.len() - 1].trim();
            return if inner.is_empty() { None } else { Some(inner.to_string()) };
        }
    }
    Some(v.to_string())
}

/// Parse `adb shell dumpsys notification --noredact` output into active notifications
/// (package, title, text). Best-effort: Android's dumpsys format is not a stable API.
pub fn parse_dumpsys_notifications(text: &str) -> Vec<PhoneNotification> {
    let mut out: Vec<PhoneNotification> = Vec::new();
    let mut pkg = String::new();
    let mut title: Option<String> = None;
    let mut body: Option<String> = None;
    let mut in_extras = false;
    let flush = |pkg: &str, title: &Option<String>, body: &Option<String>, out: &mut Vec<PhoneNotification>| {
        if pkg.is_empty() {
            return;
        }
        let t = title.clone().unwrap_or_default();
        let b = body.clone().unwrap_or_default();
        if t.is_empty() && b.is_empty() {
            return;
        }
        let short = pkg.rsplit('.').next().unwrap_or(pkg).to_string();
        out.push(PhoneNotification {
            package: pkg.to_string(),
            title: if t.is_empty() { short } else { t },
            text: b,
        });
    };
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.contains("NotificationRecord(") {
            flush(&pkg, &title, &body, &mut out);
            title = None;
            body = None;
            in_extras = false;
            pkg = trimmed.split("pkg=").nth(1).and_then(|s| s.split_whitespace().next()).unwrap_or("").to_string();
            continue;
        }
        if trimmed.starts_with("extras={") {
            in_extras = true;
            continue;
        }
        if in_extras {
            if trimmed.starts_with('}') {
                in_extras = false;
                continue;
            }
            if let Some(v) = trimmed.strip_prefix("android.title=") {
                title = dumpsys_value(v);
            } else if let Some(v) = trimmed.strip_prefix("android.text=") {
                body = dumpsys_value(v);
            }
        }
    }
    flush(&pkg, &title, &body, &mut out);
    out
}

/// Read the active notifications from the phone over ADB.
pub fn notifications(adb: &Path, serial: &str) -> Result<Vec<PhoneNotification>, String> {
    let out = Command::new(adb)
        .args(["-s", serial, "shell", "dumpsys", "notification", "--noredact"])
        .output()
        .map_err(|e| format!("adb could not run: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    if text.trim().is_empty() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "adb returned no notification data".into() } else { err });
    }
    Ok(parse_dumpsys_notifications(&text))
}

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

/// Shell steps used by "Unlock": wake, swipe up from the bottom, then the menu key (dismisses the swipe lock).
pub fn unlock_steps() -> Vec<String> {
    vec![
        "input keyevent 224".to_string(),
        "input swipe 540 1900 540 700 220".to_string(),
        "input keyevent 82".to_string(),
    ]
}

/// Try to wake and swipe-unlock the phone (works when no PIN/pattern is set; PIN entry still needs Type text).
pub fn unlock_phone(adb: &Path, serial: &str) -> Result<String, String> {
    let mut last = String::new();
    for step in unlock_steps() {
        last = shell(adb, serial, &step)?;
    }
    Ok(if last.trim().is_empty() { "Unlock gesture sent".to_string() } else { last })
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

/// Valid Android package name (letters, digits, dots and underscores; at least one dot).
pub fn valid_package(pkg: &str) -> bool {
    let p = pkg.trim();
    !p.is_empty()
        && p.len() <= 120
        && p.contains('.')
        && !p.starts_with('.')
        && !p.ends_with('.')
        && !p.contains("..")
        && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

/// Parse `pm list packages -3` output ("package:com.example.app" per line) into sorted, unique package names.
pub fn parse_packages(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(pkg) = t.strip_prefix("package:") {
            let pkg = pkg.trim();
            if valid_package(pkg) {
                out.push(pkg.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// List third-party (user-installed) apps on the phone.
pub fn list_apps(adb: &Path, serial: &str) -> Result<Vec<String>, String> {
    let text = shell(adb, serial, "pm list packages -3")?;
    Ok(parse_packages(&text))
}

/// Launch an app's launcher activity with monkey (validated package name only).
pub fn launch_app(adb: &Path, serial: &str, pkg: &str) -> Result<String, String> {
    if !valid_package(pkg) {
        return Err(format!("Not a valid package name: {pkg}"));
    }
    shell(adb, serial, &format!("monkey -p {pkg} -c android.intent.category.LAUNCHER 1"))
}

/// Stop a running app on the phone (am force-stop). Package name is validated first.
pub fn force_stop(adb: &Path, serial: &str, pkg: &str) -> Result<String, String> {
    if !valid_package(pkg) {
        return Err(format!("Not a valid package name: {pkg}"));
    }
    shell(adb, serial, &format!("am force-stop {pkg}"))
}

/// True for http/https URLs that are safe to hand to the phone's browser.
pub fn valid_url(url: &str) -> bool {
    let u = url.trim();
    (u.starts_with("http://") || u.starts_with("https://"))
        && u.len() <= 2000
        && !u.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Uninstall an app from the phone (adb uninstall). Package name is validated first.
pub fn uninstall_app(adb: &Path, serial: &str, pkg: &str) -> Result<String, String> {
    if !valid_package(pkg) {
        return Err(format!("Not a valid package name: {pkg}"));
    }
    let out = Command::new(adb).args(["-s", serial, "uninstall", pkg]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() && text.to_lowercase().contains("success") {
        Ok(if text.is_empty() { "Uninstalled".into() } else { text })
    } else if text.to_lowercase().contains("failure") || !out.status.success() {
        Err(if text.is_empty() { "adb uninstall failed".into() } else { text })
    } else {
        Ok(text)
    }
}

/// Reboot the phone (adb reboot). The device disconnects for a minute or two.
pub fn reboot(adb: &Path, serial: &str) -> Result<String, String> {
    shell(adb, serial, "reboot")
}

/// Open a link in the phone's default browser (am start VIEW with the URL shell-quoted).
pub fn open_url(adb: &Path, serial: &str, url: &str) -> Result<String, String> {
    let u = url.trim();
    if !valid_url(u) {
        return Err("Enter an http:// or https:// link without spaces".into());
    }
    shell(adb, serial, &format!("am start -a android.intent.action.VIEW -d {}", shell_quote(u)))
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
    fn parses_dumpsys_notifications() {
        let sample = "  NotificationRecord(0x0d2a: pkg=com.whatsapp user=UserHandle{0} id=123 tag=null importance=3 key=0|com.whatsapp|123|null|10234: Notification(channel=msgs))\n    uid=10234 userId=0\n    extras={\n      android.title=String (Alice)\n      android.text=String (Hey, are you there?)\n      android.subText=null\n    }\n  NotificationRecord(0x1b2c: pkg=com.android.systemui user=UserHandle{0} id=7 importance=2 key=0|sys|7)\n    extras={\n      android.title=String (2 new messages)\n      android.text=null\n    }\n  NotificationRecord(0x3c4d: pkg=com.example.quiet id=1)\n    extras={\n      android.title=null\n      android.text=null\n    }\n";
        let list = parse_dumpsys_notifications(sample);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].package, "com.whatsapp");
        assert_eq!(list[0].title, "Alice");
        assert_eq!(list[0].text, "Hey, are you there?");
        assert_eq!(list[1].package, "com.android.systemui");
        assert_eq!(list[1].title, "2 new messages");
        assert_eq!(list[1].text, "");
        // Title-only record falls back to the short package name.
        let only_text = "NotificationRecord(0x1: pkg=com.example.app id=1)\n extras={\n  android.text=String (Hello)\n }\n";
        let l2 = parse_dumpsys_notifications(only_text);
        assert_eq!(l2.len(), 1);
        assert_eq!(l2[0].title, "app");
        assert_eq!(l2[0].text, "Hello");
        assert!(parse_dumpsys_notifications("").is_empty());
    }

    #[test]
    fn unlock_steps_cover_wake_swipe_menu() {
        let steps = unlock_steps();
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0], "input keyevent 224");
        assert!(steps[1].starts_with("input swipe "));
        assert_eq!(steps[2], "input keyevent 82");
    }

    #[test]
    fn parses_package_list_and_validates_names() {
        let text = "package:com.whatsapp\npackage:com.example.notes\npackage:com.whatsapp\npackage:bad name!\npackage:.leading\nrandom line\npackage:org.mozilla.firefox\n";
        let list = parse_packages(text);
        assert_eq!(list, vec!["com.example.notes".to_string(), "com.whatsapp".to_string(), "org.mozilla.firefox".to_string()]);
        assert!(parse_packages("").is_empty());
        assert!(valid_package("com.example.app"));
        assert!(valid_package("a.b_c.d1"));
        assert!(!valid_package("nodot"));
        assert!(!valid_package("com.example;rm -rf /"));
        assert!(!valid_package("com..bad"));
        assert!(!valid_package(""));
    }

    #[test]
    fn validates_urls_and_force_stop_rejects_bad_packages() {
        assert!(valid_url("https://example.com/page?a=1&b=2"));
        assert!(valid_url("http://192.168.1.5:8080"));
        assert!(!valid_url("ftp://example.com"));
        assert!(!valid_url("javascript:alert(1)"));
        assert!(!valid_url("https://example.com/a b"));
        assert!(!valid_url(""));
        // force_stop validates before touching adb, so a bogus package fails without spawning anything.
        assert!(force_stop(Path::new("adb-does-not-exist"), "S", "bad pkg; rm -rf /").unwrap_err().contains("Not a valid package"));
        assert!(uninstall_app(Path::new("adb-does-not-exist"), "S", "nodot").unwrap_err().contains("Not a valid package"));
        assert!(launch_app(Path::new("adb-does-not-exist"), "S", "nodot").is_err());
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
