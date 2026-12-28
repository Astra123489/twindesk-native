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
    data
}

pub fn save(paths: &Paths, data: &StoreData) -> Result<(), String> {
    let _ = fs::create_dir_all(&paths.dir);
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    let tmp = paths.data_file.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    if fs::rename(&tmp, &paths.data_file).is_err() {
        let _ = fs::remove_file(&paths.data_file);
        fs::rename(&tmp, &paths.data_file).map_err(|e| e.to_string())?;
    }
    Ok(())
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
