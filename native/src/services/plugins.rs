// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Plugin manifest groundwork: discovers plugin manifests in <profile>/plugins/*.json.
// Executing plugin code / sandboxing / Local API tool exposure are still planned.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PluginManifest {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default = "d_true")]
    pub enabled: bool,
}

fn d_true() -> bool { true }

pub fn plugins_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("plugins")
}

/// Scan the plugins folder for valid JSON manifests, sorted by name.
pub fn scan(data_dir: &Path) -> Vec<PluginManifest> {
    let dir = plugins_dir(data_dir);
    let mut out: Vec<PluginManifest> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if !path.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(mut m) = serde_json::from_str::<PluginManifest>(&text) {
                    if m.name.trim().is_empty() {
                        m.name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "plugin".into());
                    }
                    out.push(m);
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Write an example manifest if the plugins folder has no manifests yet.
pub fn ensure_example(data_dir: &Path) -> Result<PathBuf, String> {
    let dir = plugins_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create plugins folder: {e}"))?;
    let path = dir.join("example.hello.json");
    if !path.exists() {
        let example = serde_json::json!({
            "name": "Example: Hello",
            "version": "0.1.0",
            "description": "Placeholder manifest showing the plugin format. Executable plugins are not loaded yet.",
            "author": "TwinDesk Native",
            "enabled": false
        });
        std::fs::write(&path, serde_json::to_string_pretty(&example).unwrap_or_default()).map_err(|e| format!("Could not write example manifest: {e}"))?;
    }
    Ok(path)
}

/// Find the manifest file for a plugin (by manifest name or file stem).
fn manifest_path(data_dir: &Path, name: &str) -> Option<PathBuf> {
    let dir = plugins_dir(data_dir);
    let rd = std::fs::read_dir(&dir).ok()?;
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() || !path.extension().map(|e| e.eq_ignore_ascii_case("json")).unwrap_or(false) {
            continue;
        }
        let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        if stem == name {
            return Some(path);
        }
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(m) = serde_json::from_str::<PluginManifest>(&text) {
                if m.name == name {
                    return Some(path);
                }
            }
        }
    }
    None
}

/// Toggle a plugin's enabled flag in its manifest file.
pub fn set_enabled(data_dir: &Path, name: &str, enabled: bool) -> Result<(), String> {
    let path = manifest_path(data_dir, name).ok_or_else(|| format!("No manifest found for plugin '{name}'"))?;
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("Invalid manifest JSON: {e}"))?;
    v["enabled"] = serde_json::Value::Bool(enabled);
    std::fs::write(&path, serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// Delete a plugin's manifest file (only files inside the plugins folder).
pub fn delete(data_dir: &Path, name: &str) -> Result<(), String> {
    let path = manifest_path(data_dir, name).ok_or_else(|| format!("No manifest found for plugin '{name}'"))?;
    std::fs::remove_file(&path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_reads_manifests_sorted_and_skips_bad_json() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-{}", crate::model::now_ms()));
        let pdir = plugins_dir(&dir);
        std::fs::create_dir_all(&pdir).unwrap();
        std::fs::write(pdir.join("b.json"), "{\"name\":\"Beta\",\"version\":\"1.0.0\",\"description\":\"B\",\"author\":\"x\",\"enabled\":true}").unwrap();
        std::fs::write(pdir.join("a.json"), "{\"version\":\"0.2.0\"}").unwrap();
        std::fs::write(pdir.join("broken.json"), "{ not json").unwrap();
        std::fs::write(pdir.join("notes.txt"), "ignored").unwrap();
        let list = scan(&dir);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "a"); // falls back to file stem
        assert!(list[0].enabled); // default true
        assert_eq!(list[1].name, "Beta");
        assert_eq!(list[1].version, "1.0.0");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn toggle_and_delete_manifest() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-tg-{}", crate::model::now_ms()));
        let pdir = plugins_dir(&dir);
        std::fs::create_dir_all(&pdir).unwrap();
        std::fs::write(pdir.join("hello.json"), "{\"name\":\"Hello\",\"version\":\"1.0.0\",\"enabled\":true}").unwrap();
        set_enabled(&dir, "Hello", false).unwrap();
        let list = scan(&dir);
        assert_eq!(list.len(), 1);
        assert!(!list[0].enabled);
        set_enabled(&dir, "Hello", true).unwrap();
        assert!(scan(&dir)[0].enabled);
        assert!(set_enabled(&dir, "missing", true).is_err());
        delete(&dir, "Hello").unwrap();
        assert!(scan(&dir).is_empty());
        assert!(delete(&dir, "Hello").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ensure_example_creates_once() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-ex-{}", crate::model::now_ms()));
        let p = ensure_example(&dir).unwrap();
        assert!(p.exists());
        let first = std::fs::read_to_string(&p).unwrap();
        let _ = ensure_example(&dir).unwrap();
        assert_eq!(first, std::fs::read_to_string(&p).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
