// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Plugin manifests: discovers <profile>/plugins/*.json and runs their DECLARATIVE actions.
// There is no code execution: manifests may only request a fixed set of safe effects
// (open_url, copy_text, drop_text, notify). Script/JS plugins and the plugin store are still planned.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PluginAction {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub value: String,
}

/// The only effects a plugin action may request. No shell, file or network access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginEffect {
    OpenUrl(String),
    CopyText(String),
    DropText(String),
    Notify { title: String, body: String },
}

pub const ACTION_KINDS: &[(&str, &str)] = &[
    ("open_url", "Open an http/https link in the default browser"),
    ("copy_text", "Put text on the clipboard (and clipboard history)"),
    ("drop_text", "Send a Drop message to the connected computer"),
    ("notify", "Show an in-app notification and Windows toast"),
];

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
    #[serde(default)]
    pub actions: Vec<PluginAction>,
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

/// Validate a plugin action and map it to a safe effect. Unknown kinds and empty values are rejected.
pub fn plan_action(action: &PluginAction) -> Result<PluginEffect, String> {
    let value = action.value.trim();
    let label = if action.label.trim().is_empty() { action.id.trim() } else { action.label.trim() };
    match action.kind.trim() {
        "open_url" => {
            if value.starts_with("http://") || value.starts_with("https://") {
                Ok(PluginEffect::OpenUrl(value.to_string()))
            } else {
                Err(format!("Action '{}': open_url needs an http:// or https:// URL", if label.is_empty() { "?" } else { label }))
            }
        }
        "copy_text" => {
            if value.is_empty() { Err(format!("Action '{}': copy_text needs a value", if label.is_empty() { "?" } else { label })) } else { Ok(PluginEffect::CopyText(value.to_string())) }
        }
        "drop_text" => {
            if value.is_empty() { Err(format!("Action '{}': drop_text needs a value", if label.is_empty() { "?" } else { label })) } else { Ok(PluginEffect::DropText(value.to_string())) }
        }
        "notify" => {
            let (title, body) = match value.split_once('|') {
                Some((t, b)) => (t.trim().to_string(), b.trim().to_string()),
                None => (if label.is_empty() { "Plugin".to_string() } else { label.to_string() }, value.to_string()),
            };
            if body.is_empty() { Err(format!("Action '{}': notify needs a message", if label.is_empty() { "?" } else { label })) } else { Ok(PluginEffect::Notify { title, body }) }
        }
        other => Err(format!("Action '{}': unsupported kind '{}' (allowed: open_url, copy_text, drop_text, notify)", if label.is_empty() { "?" } else { label }, other)),
    }
}

/// Display label for an action (falls back to id, then kind).
pub fn action_label(a: &PluginAction) -> String {
    if !a.label.trim().is_empty() { a.label.trim().to_string() }
    else if !a.id.trim().is_empty() { a.id.trim().to_string() }
    else { a.kind.trim().to_string() }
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
            "enabled": false,
            "actions": [
                {"id": "repo", "label": "Open the TwinDesk Native repo", "kind": "open_url", "value": "https://github.com/Astra123489/twindesk-native"},
                {"id": "hello", "label": "Copy a greeting", "kind": "copy_text", "value": "Hello from a TwinDesk Native plugin manifest"},
                {"id": "ping", "label": "Notify me", "kind": "notify", "value": "Plugin action|This notification came from a declarative plugin action."}
            ]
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
    fn manifest_parses_declarative_actions() {
        let m: PluginManifest = serde_json::from_str("{\"name\":\"Demo\",\"actions\":[{\"id\":\"a1\",\"label\":\"Open\",\"kind\":\"open_url\",\"value\":\"https://example.com\"}]}").unwrap();
        assert_eq!(m.actions.len(), 1);
        assert_eq!(action_label(&m.actions[0]), "Open");
        let empty: PluginManifest = serde_json::from_str("{\"name\":\"NoActions\"}").unwrap();
        assert!(empty.actions.is_empty());
    }

    #[test]
    fn plan_action_allows_only_safe_kinds() {
        let a = |kind: &str, value: &str| PluginAction { id: "x".into(), label: "Do".into(), kind: kind.into(), value: value.into() };
        assert_eq!(plan_action(&a("open_url", "https://example.com")), Ok(PluginEffect::OpenUrl("https://example.com".into())));
        assert_eq!(plan_action(&a("copy_text", "hello")), Ok(PluginEffect::CopyText("hello".into())));
        assert_eq!(plan_action(&a("drop_text", "to the other pc")), Ok(PluginEffect::DropText("to the other pc".into())));
        assert_eq!(plan_action(&a("notify", "Title|Body text")), Ok(PluginEffect::Notify { title: "Title".into(), body: "Body text".into() }));
        assert_eq!(plan_action(&a("notify", "Just a message")), Ok(PluginEffect::Notify { title: "Do".into(), body: "Just a message".into() }));
        // Rejections: unsafe URL schemes, empty values, shell/code kinds.
        assert!(plan_action(&a("open_url", "file:///C:/Windows/System32/calc.exe")).is_err());
        assert!(plan_action(&a("open_url", "javascript:alert(1)")).is_err());
        assert!(plan_action(&a("copy_text", "   ")).is_err());
        assert!(plan_action(&a("drop_text", "")).is_err());
        assert!(plan_action(&a("notify", "|")).is_err());
        assert!(plan_action(&a("exec", "calc.exe")).is_err());
        assert!(plan_action(&a("shell", "whoami")).is_err());
        assert_eq!(ACTION_KINDS.len(), 4);
    }

    #[test]
    fn example_manifest_actions_are_valid() {
        let dir = std::env::temp_dir().join(format!("tdn-plugins-exv-{}", crate::model::now_ms()));
        ensure_example(&dir).unwrap();
        let list = scan(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].actions.len(), 3);
        for a in &list[0].actions {
            assert!(plan_action(a).is_ok(), "example action {:?} rejected", a);
        }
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
