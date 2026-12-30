// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Local persistence and Windows autostart. Data lives in %APPDATA%\TwinDeskNative\<profile>.
use crate::model::{hostname, now_ms, StoreData};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Paths {
    pub dir: PathBuf,
    pub data_file: PathBuf,
    pub received_default: PathBuf,
    pub profile: String,
}

impl Paths {
    pub fn new(profile: &str) -> Self {
        let base = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
        let dir = base.join("TwinDeskNative").join(profile);
        let received_default = dir.join("received");
        let _ = fs::create_dir_all(&received_default);
        Self { data_file: dir.join("data.json"), dir, received_default, profile: profile.to_string() }
    }

    pub fn received_dir(&self, data: &StoreData) -> PathBuf {
        let custom = data.settings.received_dir.trim();
        if custom.is_empty() {
            self.received_default.clone()
        } else {
            PathBuf::from(custom)
        }
    }
}

pub fn load(paths: &Paths) -> StoreData {
    let mut data: StoreData = fs::read_to_string(&paths.data_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if data.device_id.is_empty() {
        data.device_id = make_device_id();
    }
    if data.settings.device_name.trim().is_empty() {
        data.settings.device_name = hostname();
    }
    // v0.105.0 migration: profiles that never configured an update feed get the GitHub release
    // feed, the project's signing key and automatic updates switched on.
    if data.settings.update_url.trim().is_empty() {
        data.settings.update_url = crate::model::DEFAULT_UPDATE_URL.to_string();
        data.settings.update_pubkey = crate::model::DEFAULT_UPDATE_PUBKEY.to_string();
        data.settings.update_auto_check = true;
    } else if data.settings.update_pubkey.trim().is_empty() {
        data.settings.update_pubkey = crate::model::DEFAULT_UPDATE_PUBKEY.to_string();
    }
    // Decrypt DPAPI-protected fields (entries stay as-is if decryption fails).
    for c in data.clipboard.iter_mut() {
        c.text = dec_field(&c.text);
    }
    for m in data.drop_messages.iter_mut() {
        m.text = dec_field(&m.text);
    }
    for n in data.notifications.iter_mut() {
        n.title = dec_field(&n.title);
        n.body = dec_field(&n.body);
    }
    if let Some(o) = data.rezume_offer.as_mut() {
        o.value = dec_field(&o.value);
        o.title = dec_field(&o.title);
    }
    data
}

/// Encrypt a single text field with DPAPI (no-op when empty or already encrypted).
fn enc_field(text: &str) -> String {
    if text.is_empty() || text.starts_with(crate::services::dpapi::PREFIX) {
        return text.to_string();
    }
    match crate::services::dpapi::protect(text.as_bytes()) {
        Ok(bytes) => format!("{}{}", crate::services::dpapi::PREFIX, crate::net::hex_encode(&bytes)),
        Err(_) => text.to_string(),
    }
}

/// Decrypt a single text field if it carries the DPAPI prefix; otherwise return it unchanged.
fn dec_field(text: &str) -> String {
    if let Some(hex) = text.strip_prefix(crate::services::dpapi::PREFIX) {
        if let Ok(bytes) = crate::net::hex_decode(hex) {
            if let Ok(plain) = crate::services::dpapi::unprotect(&bytes) {
                if let Ok(s) = String::from_utf8(plain) {
                    return s;
                }
            }
        }
    }
    text.to_string()
}

pub fn save(paths: &Paths, data: &StoreData) -> Result<(), String> {
    let _ = fs::create_dir_all(&paths.dir);
    // Clipboard history is encrypted at rest with Windows DPAPI when enabled.
    let json = if data.settings.clipboard_encrypt {
        let mut copy = data.clone();
        for c in copy.clipboard.iter_mut() {
            if c.kind == "text" {
                c.text = enc_field(&c.text);
            }
        }
        for m in copy.drop_messages.iter_mut() {
            m.text = enc_field(&m.text);
        }
        for n in copy.notifications.iter_mut() {
            n.title = enc_field(&n.title);
            n.body = enc_field(&n.body);
        }
        if let Some(o) = copy.rezume_offer.as_mut() {
            o.value = enc_field(&o.value);
            o.title = enc_field(&o.title);
        }
        serde_json::to_string_pretty(&copy).map_err(|e| e.to_string())?
    } else {
        serde_json::to_string_pretty(data).map_err(|e| e.to_string())?
    };
    let tmp = paths.data_file.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    if fs::rename(&tmp, &paths.data_file).is_err() {
        let _ = fs::remove_file(&paths.data_file);
        fs::rename(&tmp, &paths.data_file).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Validate a profile backup JSON document (as written by "Backup profile…").
pub fn validate_backup(json: &str) -> Result<StoreData, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("Not a valid JSON backup: {e}"))?;
    if !v.is_object() {
        return Err("Backup must be a JSON object".into());
    }
    if !v.get("settings").map(|s| s.is_object()).unwrap_or(false) {
        return Err("Backup has no settings object — is this a TwinDesk Native profile?".into());
    }
    let data: StoreData = serde_json::from_value(v).map_err(|e| format!("Backup could not be read: {e}"))?;
    Ok(data)
}

pub fn make_device_id() -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    hostname().hash(&mut h);
    now_ms().hash(&mut h);
    std::process::id().hash(&mut h);
    format!("tdn-{:016x}", h.finish())
}

pub fn open_folder(path: &Path) {
    let _ = fs::create_dir_all(path);
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

/// Set or clear HKCU Run entry for the current executable.
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let status = if enabled {
            let val = format!("\"{}\" --hidden", exe.display());
            std::process::Command::new("reg")
                .args(["add", key, "/v", "TwinDeskNative", "/t", "REG_SZ", "/d", &val, "/f"])
                .output()
        } else {
            std::process::Command::new("reg")
                .args(["delete", key, "/v", "TwinDeskNative", "/f"])
                .output()
        }
        .map_err(|e| e.to_string())?;
        // Deleting a missing value returns non-zero; treat that as success when disabling.
        if status.status.success() || !enabled {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&status.stderr).trim().to_string())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{now_ms, ClipItem};

    fn tmp_paths(tag: &str) -> Paths {
        let dir = std::env::temp_dir().join(format!("tdn-store-{tag}-{}", now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        Paths { data_file: dir.join("data.json"), received_default: dir.join("received"), dir, profile: "test".into() }
    }

    #[test]
    fn validate_backup_accepts_profiles_and_rejects_garbage() {
        let mut data = StoreData::default();
        data.device_id = "tdn-backup-test".into();
        data.settings.device_name = "Backup PC".into();
        data.add_clip("backup item", "This PC", 50);
        let js = serde_json::to_string(&data).unwrap();
        let back = validate_backup(&js).unwrap();
        assert_eq!(back.device_id, "tdn-backup-test");
        assert_eq!(back.settings.device_name, "Backup PC");
        assert_eq!(back.clipboard.len(), 1);
        // Minimal old backup with only settings still loads with defaults.
        let min = validate_backup("{\"settings\":{}}").unwrap();
        assert_eq!(min.clipboard.len(), 0);
        assert!(validate_backup("not json").is_err());
        assert!(validate_backup("[]").is_err());
        assert!(validate_backup("{\"device_id\":\"x\"}").unwrap_err().contains("settings"));
    }

    #[test]
    fn clipboard_history_is_encrypted_at_rest_and_decrypted_on_load() {
        let paths = tmp_paths("enc");
        let mut data = StoreData::default();
        data.settings.clipboard_encrypt = true;
        data.add_clip("super secret clipboard text", "This PC", 50);
        save(&paths, &data).unwrap();
        let raw = std::fs::read_to_string(&paths.data_file).unwrap();
        assert!(!raw.contains("super secret clipboard text"), "plaintext leaked into data.json");
        assert!(raw.contains("dpapi:"));
        let loaded = load(&paths);
        assert_eq!(loaded.clipboard[0].text, "super secret clipboard text");
        let _ = std::fs::remove_dir_all(&paths.dir);
    }

    #[test]
    fn plaintext_history_when_encryption_disabled_or_legacy() {
        let paths = tmp_paths("plain");
        let mut data = StoreData::default();
        data.settings.clipboard_encrypt = false;
        data.add_clip("plain text item", "This PC", 50);
        save(&paths, &data).unwrap();
        let raw = std::fs::read_to_string(&paths.data_file).unwrap();
        assert!(raw.contains("plain text item"));
        let loaded = load(&paths);
        assert_eq!(loaded.clipboard[0].text, "plain text item");
        // A plaintext file saved earlier still loads when encryption is turned on later.
        let mut d2 = loaded.clone();
        d2.settings.clipboard_encrypt = true;
        save(&paths, &d2).unwrap();
        assert_eq!(load(&paths).clipboard[0].text, "plain text item");
        let _ = std::fs::remove_dir_all(&paths.dir);
    }

    #[test]
    fn drop_notifications_and_rezume_are_encrypted_at_rest() {
        let paths = tmp_paths("msg");
        let mut data = StoreData::default();
        data.settings.clipboard_encrypt = true;
        data.drop_messages.push(crate::model::DropMessage { id: "d1".into(), text: "secret drop text".into(), ts: 5, outgoing: true, peer: "Laptop".into() });
        data.notifications.push(crate::model::AppNotification { id: "n1".into(), title: "Secret title".into(), body: "Secret body".into(), ts: 6, read: false, kind: "info".into(), source: "This PC".into() });
        data.rezume_offer = Some(crate::model::RezumeOffer { kind: "link".into(), value: "https://secret.example/page".into(), title: "Secret page".into(), from: "Laptop".into(), ts: 7 });
        save(&paths, &data).unwrap();
        let raw = std::fs::read_to_string(&paths.data_file).unwrap();
        for needle in ["secret drop text", "Secret title", "Secret body", "secret.example/page", "Secret page"] {
            assert!(!raw.contains(needle), "plaintext leaked: {needle}");
        }
        assert!(raw.contains("dpapi:"));
        let loaded = load(&paths);
        assert_eq!(loaded.drop_messages[0].text, "secret drop text");
        assert_eq!(loaded.notifications[0].title, "Secret title");
        assert_eq!(loaded.notifications[0].body, "Secret body");
        let o = loaded.rezume_offer.unwrap();
        assert_eq!(o.value, "https://secret.example/page");
        assert_eq!(o.title, "Secret page");
        let _ = std::fs::remove_dir_all(&paths.dir);
    }

    #[test]
    fn undecryptable_entries_are_kept_without_crashing() {
        let paths = tmp_paths("bad");
        let mut data = StoreData::default();
        data.clipboard.push(ClipItem { id: "c1".into(), text: "dpapi:deadbeef".into(), ts: 1, pinned: false, source: "This PC".into(), kind: "text".into(), image_png: None });
        std::fs::create_dir_all(&paths.dir).unwrap();
        std::fs::write(&paths.data_file, serde_json::to_string(&data).unwrap()).unwrap();
        let loaded = load(&paths);
        assert_eq!(loaded.clipboard[0].text, "dpapi:deadbeef");
        let _ = std::fs::remove_dir_all(&paths.dir);
    }
}
