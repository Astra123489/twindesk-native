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
        // Skip "." / "..", hidden entries (e.g. .trashed-* files in DCIM) and a symlinked folder's own "/sdcard -> ..." line.
        if name.is_empty() || name.starts_with('.') || name.contains('/') { continue; }
        let size = t.split_whitespace().nth(4).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        out.push(AdbFile { name, is_dir, size, perms });
    }
    out.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

pub fn list_dir(adb: &Path, serial: &str, dir: &str) -> Result<Vec<AdbFile>, String> {
    // A trailing slash makes toybox ls follow a symlinked folder such as /sdcard or /storage/emulated/0.
    let base = if dir.ends_with('/') { dir.to_string() } else { format!("{dir}/") };
    let cmd = format!("ls -la {}", shell_quote(&base));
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


/// Validate a single file or folder name typed for the phone (no path separators or traversal).
pub fn valid_entry_name(name: &str) -> bool {
    let n = name.trim();
    if n.is_empty() || n.len() > 128 || n == "." || n == ".." {
        return false;
    }
    !n.chars().any(|c| c == '/' || c == '\\' || c == ':' || c == '*' || c == '?' || c == '"' || c == '<' || c == '>' || c == '|' || (c as u32) < 0x20)
}

/// Only allow writes under the shared storage (/sdcard or /storage/emulated/0) so the helper cannot touch system paths.
pub fn is_writable_remote_dir(remote: &str) -> bool {
    let r = remote.trim();
    if !r.starts_with('/') || r.contains("..") {
        return false;
    }
    let lower = r.to_lowercase();
    lower.starts_with("/sdcard") || lower.starts_with("/storage/emulated/0")
}

/// Create a folder on the phone with `mkdir -p -- <path>` (shared storage only).
pub fn mkdir(adb: &Path, serial: &str, remote: &str) -> Result<String, String> {
    if !is_writable_remote_dir(remote) {
        return Err("Can only create folders in the phone's shared storage".into());
    }
    let cmd = format!("mkdir -p -- {}", shell_quote(remote.trim()));
    let out = Command::new(adb).args(["-s", serial, "shell", &cmd]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(if text.is_empty() { "adb mkdir failed".into() } else { text }) }
}

/// Rename a file or folder on the phone with `mv -- <from> <to>` (shared storage only).
pub fn rename(adb: &Path, serial: &str, from: &str, new_name: &str) -> Result<String, String> {
    let f = from.trim();
    if !is_safe_remote_delete(f) || !is_writable_remote_dir(f) {
        return Err("Refusing to rename that path (safety check)".into());
    }
    if !valid_entry_name(new_name) {
        return Err("Enter a valid name without / \\ : * ? \" < > |".into());
    }
    let dir = f.rsplit_once('/').map(|(d, _)| d).unwrap_or("/sdcard");
    let to = remote_join(dir, new_name.trim());
    if to == f {
        return Ok(String::new());
    }
    let cmd = format!("mv -- {} {}", shell_quote(f), shell_quote(&to));
    let out = Command::new(adb).args(["-s", serial, "shell", &cmd]).output().map_err(|e| format!("adb could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(if text.is_empty() { "adb mv failed".into() } else { text }) }
}

/// Collect files below `dir` recursively (relative paths), capped at `limit`.
pub fn collect_folder_files(dir: &Path, limit: usize) -> Vec<(String, std::path::PathBuf)> {
    fn walk(base: &Path, dir: &Path, rel: &str, limit: usize, out: &mut Vec<(String, std::path::PathBuf)>) {
        let rd = match std::fs::read_dir(dir) { Ok(r) => r, Err(_) => return };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            if out.len() >= limit { return; }
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            let p = e.path();
            let child_rel = if rel.is_empty() { name } else { format!("{rel}/{name}") };
            if p.is_dir() {
                walk(base, &p, &child_rel, limit, out);
            } else if p.is_file() {
                out.push((child_rel, p));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, "", limit, &mut out);
    out
}

/// Push a local folder's files into a phone folder (recursive, up to 200 files). Returns (pushed, first error).
pub fn push_folder(adb: &Path, serial: &str, local_dir: &Path, remote_root: &str) -> Result<(usize, String), String> {
    if !local_dir.is_dir() {
        return Err("Not a folder".into());
    }
    if !is_writable_remote_dir(remote_root) {
        return Err("Can only upload into the phone's shared storage".into());
    }
    let files = collect_folder_files(local_dir, 200);
    if files.is_empty() {
        return Err("That folder has no files to send".into());
    }
    let root_name = local_dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "folder".into());
    let target_root = remote_join(remote_root.trim(), &root_name);
    let mut pushed = 0usize;
    let mut first_err = String::new();
    let mut made: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (rel, path) in &files {
        let (sub, _) = match rel.rsplit_once('/') { Some((d, f)) => (d.to_string(), f.to_string()), None => (String::new(), rel.clone()) };
        let remote_dir = if sub.is_empty() { target_root.clone() } else { format!("{target_root}/{sub}") };
        if made.insert(remote_dir.clone()) {
            if let Err(e) = mkdir(adb, serial, &remote_dir) {
                if first_err.is_empty() { first_err = e; }
                continue;
            }
        }
        match push(adb, serial, path, &remote_dir) {
            Ok(_) => pushed += 1,
            Err(e) => { if first_err.is_empty() { first_err = e; } }
        }
    }
    Ok((pushed, first_err))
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

/// Shell steps used by "Unlock" for a `width`×`height` screen: wake, swipe up from the lower part of the
/// screen to the upper part (proportional, so tablets unlock as well as phones), then the menu key
/// (dismisses the swipe lock).
pub fn unlock_steps_for(width: u32, height: u32) -> Vec<String> {
    let w = width.max(240);
    let h = height.max(480);
    let x = w / 2;
    let from_y = (h as u64 * 87 / 100) as u32;
    let to_y = (h as u64 * 28 / 100) as u32;
    vec![
        "input keyevent 224".to_string(),
        format!("input swipe {x} {from_y} {x} {to_y} 220"),
        "input keyevent 82".to_string(),
    ]
}

/// [`unlock_steps_for`] for the reference 1080×2400 phone screen.
pub fn unlock_steps() -> Vec<String> {
    unlock_steps_for(1080, 2400)
}

/// Try to wake and swipe-unlock the phone (works when no PIN/pattern is set; PIN entry still needs Type text).
/// The swipe is scaled to the device's reported screen size, so it also works on tablets.
pub fn unlock_phone(adb: &Path, serial: &str) -> Result<String, String> {
    let (w, h) = shell(adb, serial, "wm size").ok().and_then(|t| crate::services::phone_stream::parse_wm_size(&t)).unwrap_or((1080, 2400));
    let mut last = String::new();
    for step in unlock_steps_for(w, h) {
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
    fn unlock_swipe_scales_with_the_screen_size() {
        assert_eq!(unlock_steps_for(1080, 2400), vec!["input keyevent 224".to_string(), "input swipe 540 2088 540 672 220".to_string(), "input keyevent 82".to_string()]);
        let tablet = unlock_steps_for(1800, 2880);
        assert_eq!(tablet[1], "input swipe 900 2505 900 806 220");
        // Tiny reported sizes are clamped instead of producing a zero-length swipe.
        let tiny = unlock_steps_for(0, 0);
        assert_eq!(tiny[1], "input swipe 120 417 120 134 220");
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
        // A symlinked folder listed without its trailing slash prints "/sdcard -> /storage/self/primary"; that is not an entry.
        assert!(parse_ls("lrwxrwxrwx 1 root root 21 2023-09-04 12:24 /sdcard -> /storage/self/primary\n").is_empty());
        // Hidden entries (.trashed-* photos, .thumbnails) are left out.
        assert!(parse_ls("-rw-rw---- 1 u0_a1 everybody 10 2025-01-01 00:00 .trashed-123-IMG.jpg\n").is_empty());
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

    #[test]
    fn phone_entry_names_and_writable_paths() {
        assert!(valid_entry_name("Notes"));
        assert!(valid_entry_name("My photo (1).jpg"));
        assert!(!valid_entry_name(""));
        assert!(!valid_entry_name("   "));
        assert!(!valid_entry_name("."));
        assert!(!valid_entry_name(".."));
        assert!(!valid_entry_name("a/b"));
        assert!(!valid_entry_name("a\\b"));
        assert!(!valid_entry_name("bad:name"));
        assert!(!valid_entry_name("line\nbreak"));
        assert!(!valid_entry_name(&"x".repeat(129)));
        assert!(is_writable_remote_dir("/sdcard/"));
        assert!(is_writable_remote_dir("/sdcard/DCIM/Camera"));
        assert!(is_writable_remote_dir("/storage/emulated/0/Download"));
        assert!(!is_writable_remote_dir("/system/app"));
        assert!(!is_writable_remote_dir("/sdcard/../data"));
        assert!(!is_writable_remote_dir("relative/dir"));
    }

    #[test]
    fn collects_folder_files_recursively_with_limit() {
        let dir = std::env::temp_dir().join(format!("tdn-adb-collect-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub/deep")).unwrap();
        std::fs::write(dir.join("a.txt"), b"a").unwrap();
        std::fs::write(dir.join(".hidden"), b"h").unwrap();
        std::fs::write(dir.join("sub/b.txt"), b"b").unwrap();
        std::fs::write(dir.join("sub/deep/c.txt"), b"c").unwrap();
        let all = collect_folder_files(&dir, 200);
        let names: Vec<&str> = all.iter().map(|(r, _)| r.as_str()).collect();
        assert_eq!(names, vec!["a.txt", "sub/b.txt", "sub/deep/c.txt"]);
        let capped = collect_folder_files(&dir, 2);
        assert_eq!(capped.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Live pass against a connected Android device (run with `-- --ignored --nocapture`).
    /// Only touches files it creates under /sdcard/Download and removes them again.
    #[test]
    #[ignore]
    fn adb_live_device_pass() {
        let adb = find_adb().expect("adb not found");
        println!("adb: {} — {}", adb.display(), version(&adb));
        let devs = list_devices(&adb).expect("list_devices");
        for d in &devs { println!("device: {} state={} model={}", d.serial, d.state, d.model); }
        let serial = devs.iter().find(|d| d.state == "device").expect("no authorised device").serial.clone();

        let info = device_info(&adb, &serial).expect("device_info");
        println!("info: {info:?}");
        assert!(info.iter().any(|(k, v)| k == "Model" && v != "—"));
        let wm = shell(&adb, &serial, "wm size").expect("wm size");
        let parsed_wm = crate::services::phone_stream::parse_wm_size(&wm);
        println!("wm size: {:?} -> {:?}", wm.lines().collect::<Vec<_>>(), parsed_wm);
        assert!(parsed_wm.is_some());

        let png = screencap(&adb, &serial).expect("screencap");
        println!("screencap: {} bytes png={}", png.len(), is_png(&png));
        assert!(is_png(&png));

        let root = list_dir(&adb, &serial, "/sdcard").expect("list /sdcard");
        println!("ls /sdcard: {} entries, sample: {:?}", root.len(), root.iter().take(8).map(|f| (f.name.clone(), f.is_dir)).collect::<Vec<_>>());
        assert!(root.len() > 3 && root.iter().any(|f| f.is_dir), "symlinked /sdcard should list its folders, got {:?}", root.iter().map(|f| &f.name).collect::<Vec<_>>());
        assert!(root.iter().all(|f| !f.name.starts_with('.') && !f.name.contains('/')));
        let dcim = list_dir(&adb, &serial, "/sdcard/DCIM/Camera").unwrap_or_default();
        let dcim_files: Vec<(String, u64)> = dcim.iter().filter(|f| !f.is_dir).take(3).map(|f| (f.name.clone(), f.size)).collect();
        println!("ls /sdcard/DCIM/Camera: {} entries, sample: {:?}", dcim.len(), dcim_files);

        // push / list / pull / rename / remove roundtrip in /sdcard/Download
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let tmp = std::env::temp_dir().join(format!("tdn-adb-live-{stamp}"));
        std::fs::create_dir_all(&tmp).unwrap();
        let body = b"twindesk live adb check\n";
        let local = tmp.join(format!("tdn-live-{stamp}.txt"));
        std::fs::write(&local, body).unwrap();
        let dl = "/sdcard/Download";
        let push_out = push(&adb, &serial, &local, dl).expect("push");
        println!("push: {}", push_out.replace('\n', " | "));
        let name = local.file_name().unwrap().to_string_lossy().to_string();
        let remote = remote_join(dl, &name);
        let listing = list_dir(&adb, &serial, dl).expect("list Download");
        assert!(listing.iter().any(|f| f.name == name && f.size == body.len() as u64), "pushed file not listed with expected size: {:?}", listing.iter().filter(|f| f.name.starts_with("tdn-live")).map(|f| (f.name.clone(), f.size)).collect::<Vec<_>>());
        let got = pull(&adb, &serial, &remote, &tmp.join("back")).expect("pull");
        assert_eq!(std::fs::read(&got).unwrap(), body);
        println!("pull: {} bytes match", body.len());
        let new_name = format!("tdn-live-{stamp}-renamed.txt");
        rename(&adb, &serial, &remote, &new_name).expect("rename");
        let renamed = remote_join(dl, &new_name);
        let listing = list_dir(&adb, &serial, dl).expect("list after rename");
        assert!(listing.iter().any(|f| f.name == new_name) && !listing.iter().any(|f| f.name == name));
        println!("rename: ok");
        remove(&adb, &serial, &renamed).expect("remove file");
        let listing = list_dir(&adb, &serial, dl).expect("list after remove");
        assert!(!listing.iter().any(|f| f.name == new_name));
        println!("remove file: ok");

        // folder send + mkdir
        let fname = format!("tdn-live-folder-{stamp}");
        let fdir = tmp.join(&fname);
        std::fs::create_dir_all(fdir.join("sub")).unwrap();
        std::fs::write(fdir.join("a.txt"), b"a").unwrap();
        std::fs::write(fdir.join("sub/b.txt"), b"b").unwrap();
        let (pushed, first_err) = push_folder(&adb, &serial, &fdir, dl).expect("push_folder");
        println!("push_folder: pushed={pushed} err={first_err:?}");
        assert_eq!(pushed, 2, "first_err={first_err}");
        let remote_folder = remote_join(dl, &fname);
        let inside = list_dir(&adb, &serial, &format!("{remote_folder}/sub")).expect("list pushed sub");
        assert!(inside.iter().any(|f| f.name == "b.txt"));
        remove(&adb, &serial, &remote_folder).expect("remove folder");
        let listing = list_dir(&adb, &serial, dl).expect("list after folder remove");
        assert!(!listing.iter().any(|f| f.name == fname));
        println!("push_folder + remove: ok");

        // mount sync helper: pull_overwrite of the newest camera file (if the phone has one)
        if let Some(f) = dcim.iter().find(|f| !f.is_dir) {
            let mirror = tmp.join("mirror");
            let remote_cam = remote_join("/sdcard/DCIM/Camera", &f.name);
            match crate::pages::mount::pull_overwrite(&adb, &serial, &remote_cam, &mirror) {
                Ok(_) => {
                    let p = mirror.join(&f.name);
                    let first = std::fs::read(&p).unwrap_or_default();
                    let second = crate::pages::mount::pull_overwrite(&adb, &serial, &remote_cam, &mirror);
                    println!("mount pull_overwrite: {} -> {} bytes, overwrite={:?}", f.name, first.len(), second.is_ok());
                    assert!(first.len() as u64 == f.size || !first.is_empty());
                }
                Err(e) => println!("mount pull_overwrite error: {e}"),
            }
        }

        // apps
        let apps = list_apps(&adb, &serial).expect("list_apps");
        println!("apps (3rd party): {} e.g. {:?}", apps.len(), apps.iter().take(5).collect::<Vec<_>>());
        match launch_app(&adb, &serial, "com.android.settings") {
            Ok(o) => println!("launch settings: {}", o.lines().last().unwrap_or("")),
            Err(e) => println!("launch settings error: {e}"),
        }
        std::thread::sleep(std::time::Duration::from_millis(900));
        let stop = force_stop(&adb, &serial, "com.android.settings");
        println!("force-stop settings: {stop:?}");
        assert!(stop.is_ok());

        // notifications
        match notifications(&adb, &serial) {
            Ok(n) => println!("notifications: {} e.g. {:?}", n.len(), n.iter().take(3).map(|x| (x.package.clone(), x.title.clone(), x.text.clone())).collect::<Vec<_>>()),
            Err(e) => println!("notifications error: {e}"),
        }

        // sms + call log
        match shell(&adb, &serial, crate::pages::messages::SMS_QUERY_CMD) {
            Ok(t) => {
                assert!(!crate::pages::messages::content_usage_error(&t), "content query rejected the SMS command: {:?}", t.lines().next());
                let msgs = crate::pages::messages::parse_sms_messages(&t);
                println!("sms: raw lines={} parsed={} no_rows={} denied={} first={:?} raw_head={:?}", t.lines().count(), msgs.len(), crate::pages::messages::content_no_rows(&t), crate::pages::messages::sms_output_denied(&t), msgs.first().map(|m| (m.address.clone(), m.body.chars().take(24).collect::<String>(), m.outgoing, m.date_ms)), t.lines().take(2).collect::<Vec<_>>());
            }
            Err(e) => println!("sms query error: {e}"),
        }
        match shell(&adb, &serial, crate::pages::calls::CALL_LOG_QUERY_CMD) {
            Ok(t) => {
                assert!(!crate::pages::messages::content_usage_error(&t), "content query rejected the call-log command: {:?}", t.lines().next());
                let calls = crate::pages::calls::parse_call_log(&t);
                println!("call log: raw lines={} parsed={} no_rows={} denied={} first={:?} raw_head={:?}", t.lines().count(), calls.len(), crate::pages::messages::content_no_rows(&t), crate::pages::calls::call_log_denied(&t), calls.first().map(|c| (c.number.clone(), c.name.clone(), c.duration, c.kind, c.label())), t.lines().take(2).collect::<Vec<_>>());
            }
            Err(e) => println!("call log query error: {e}"),
        }

        // auto-rotate read only
        let rot = shell(&adb, &serial, "settings get system accelerometer_rotation").unwrap_or_default();
        println!("accelerometer_rotation: {:?} -> {:?}", rot, crate::pages::android_overview::parse_rotate(&rot));
        let bright = shell(&adb, &serial, "settings get system screen_brightness").unwrap_or_default();
        println!("screen_brightness: {:?}", bright.trim());

        let _ = std::fs::remove_dir_all(&tmp);
        println!("ADB live pass done on {serial}");
    }


    fn live_ui_dump(adb: &Path, serial: &str) -> Option<String> {
        shell(adb, serial, "uiautomator dump /sdcard/tdn_ui.xml").ok()?;
        shell(adb, serial, "cat /sdcard/tdn_ui.xml").ok()
    }

    /// Text and the centre of the bounds of the first `<node>` whose resource-id ends with `/{id}`.
    fn node_text_and_center(xml: &str, id: &str) -> Option<(String, u32, u32)> {
        let needle = format!("/{id}\"");
        for chunk in xml.split("<node ").skip(1) {
            let head = &chunk[..chunk.find('>').unwrap_or(chunk.len())];
            if !head.contains(&needle) {
                continue;
            }
            let attr = |name: &str| -> Option<String> {
                let key = format!("{name}=\"");
                let i = head.find(&key)? + key.len();
                let rest = &head[i..];
                rest.find('"').map(|j| rest[..j].to_string())
            };
            let text = attr("text").unwrap_or_default();
            let bounds = attr("bounds").unwrap_or_default();
            let nums: Vec<u32> = bounds.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
            if nums.len() == 4 {
                return Some((text, (nums[0] + nums[2]) / 2, (nums[1] + nums[3]) / 2));
            }
        }
        None
    }

    /// Live pass for the remaining ADB surface: URL open, tap + typed text, swipe, unlock gesture and APK install.
    /// Run with `cargo test -- --ignored --nocapture adb_live_input_unlock_apk_url_pass`.
    #[test]
    #[ignore]
    fn adb_live_input_unlock_apk_url_pass() {
        let adb = find_adb().expect("adb not found");
        let serial = list_devices(&adb).expect("list_devices").into_iter().find(|d| d.state == "device").expect("no authorised device").serial;
        let (w, h) = shell(&adb, &serial, "wm size").ok().and_then(|t| crate::services::phone_stream::parse_wm_size(&t)).expect("wm size");
        let _ = keyevent(&adb, &serial, 3);
        std::thread::sleep(std::time::Duration::from_millis(600));

        // 1. Open a URL in the default browser.
        let opened = open_url(&adb, &serial, "https://example.com").expect("open_url");
        println!("open_url: {}", opened.trim());
        std::thread::sleep(std::time::Duration::from_secs(4));
        let focus = shell(&adb, &serial, "dumpsys window | grep mCurrentFocus").unwrap_or_default();
        println!("focus after open_url: {}", focus.trim());
        let f = focus.to_lowercase();
        assert!(f.contains("chrome") || f.contains("browser") || f.contains("webkit") || f.contains("mibrowser"), "the browser did not come to the front: {focus}");

        // 2. Tap the browser address bar and type text into it (tap + text).
        let xml = live_ui_dump(&adb, &serial).expect("ui dump");
        let (_, ax, ay) = node_text_and_center(&xml, "url_bar").expect("address bar not found in the browser UI dump");
        input_tap(&adb, &serial, ax, ay).expect("input_tap");
        std::thread::sleep(std::time::Duration::from_millis(900));
        input_text(&adb, &serial, "twindesk live").expect("input_text");
        std::thread::sleep(std::time::Duration::from_millis(700));
        let xml2 = live_ui_dump(&adb, &serial).expect("ui dump 2");
        let (typed, _, _) = node_text_and_center(&xml2, "url_bar").expect("address bar missing after typing");
        println!("address bar text after typing: {typed:?}");
        assert!(typed.to_lowercase().contains("twindesk"), "typed text did not land in the focused field: {typed:?}");
        let _ = keyevent(&adb, &serial, 4);
        let _ = keyevent(&adb, &serial, 3);
        std::thread::sleep(std::time::Duration::from_millis(700));

        // 3. Swipe scrolls the Settings list (screencaps before/after must differ).
        shell(&adb, &serial, "am start -a android.settings.SETTINGS").expect("open settings");
        std::thread::sleep(std::time::Duration::from_secs(2));
        let before = screencap(&adb, &serial).expect("screencap before swipe");
        input_swipe(&adb, &serial, w / 2, h * 3 / 4, w / 2, h / 4, 300).expect("input_swipe");
        std::thread::sleep(std::time::Duration::from_millis(1200));
        let after = screencap(&adb, &serial).expect("screencap after swipe");
        println!("swipe: screencap {} -> {} bytes, changed={}", before.len(), after.len(), before != after);
        assert_ne!(before, after, "swipe did not change the screen");
        let _ = keyevent(&adb, &serial, 3);
        std::thread::sleep(std::time::Duration::from_millis(600));

        // 4. Unlock gesture: sleep the tablet, then wake + swipe-unlock with the app's helper.
        shell(&adb, &serial, "input keyevent 223").expect("sleep");
        std::thread::sleep(std::time::Duration::from_millis(1800));
        let asleep = shell(&adb, &serial, "dumpsys power | grep mWakefulness=").unwrap_or_default();
        println!("after sleep: {}", asleep.trim());
        let unlocked = unlock_phone(&adb, &serial).expect("unlock_phone");
        println!("unlock_phone: {}", unlocked.trim());
        std::thread::sleep(std::time::Duration::from_millis(1800));
        let awake = shell(&adb, &serial, "dumpsys power | grep mWakefulness=").unwrap_or_default();
        let focus2 = shell(&adb, &serial, "dumpsys window | grep mCurrentFocus").unwrap_or_default();
        println!("after unlock: {} | {}", awake.trim(), focus2.trim());
        assert!(awake.contains("Awake"), "unlock_phone did not wake the tablet: {awake}");
        if focus2.contains("NotificationShade") {
            println!("NOTE: the tablet has a secure lock screen; the swipe unlock stops at the keyguard (PIN entry uses the same input text/keyevent primitives)");
        } else {
            println!("unlock landed on: {}", focus2.trim());
        }
        let _ = keyevent(&adb, &serial, 3);
        std::thread::sleep(std::time::Duration::from_millis(500));

        // 5. APK install: pull an installed app's APK and reinstall it through install_apk (adb install -r).
        let path_out = shell(&adb, &serial, "pm path com.miui.calculator").unwrap_or_default();
        let remote_apk = path_out.lines().find_map(|l| l.trim().strip_prefix("package:").map(|s| s.to_string())).expect("com.miui.calculator APK path");
        let tmp = std::env::temp_dir().join(format!("tdn-apk-live-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()));
        std::fs::create_dir_all(&tmp).unwrap();
        let local_apk = pull(&adb, &serial, &remote_apk, &tmp).expect("pull apk");
        println!("pulled {} ({} bytes) -> {}", remote_apk, std::fs::metadata(&local_apk).map(|m| m.len()).unwrap_or(0), local_apk.display());
        let installed = install_apk(&adb, &serial, &local_apk).expect("install_apk");
        println!("install_apk: {}", installed.trim());
        assert!(installed.to_lowercase().contains("success"), "install_apk did not report success: {installed}");
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = shell(&adb, &serial, "rm -f /sdcard/tdn_ui.xml");
        let _ = keyevent(&adb, &serial, 3);
        println!("ADB input/unlock/APK/URL live pass done on {serial}");
    }

}
