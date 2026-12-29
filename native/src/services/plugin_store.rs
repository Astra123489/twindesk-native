// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Plugin store groundwork: fetch a JSON index of plugin manifests (http://, file:// or local path),
// list entries and install them into <profile>/plugins/<slug>.json. Only declarative manifests are
// installed (same sandboxed action model as local manifests); there is no code download/execution.
use crate::services::plugins::{plugins_dir, PluginAction};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct StoreEntry {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub actions: Vec<PluginAction>,
}

/// Parse a store index like {"plugins":[{"name":"...","version":"...","actions":[...]}]}.
/// Entries without a name are skipped; duplicates (same name) keep the first occurrence.
pub fn parse_index(text: &str) -> Result<Vec<StoreEntry>, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("Invalid store index: {e}"))?;
    let arr = v.get("plugins").and_then(|p| p.as_array()).ok_or_else(|| "Store index has no \"plugins\" array".to_string())?;
    let mut out: Vec<StoreEntry> = Vec::new();
    for item in arr {
        let entry: StoreEntry = match serde_json::from_value(item.clone()) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let name = entry.name.trim().to_string();
        if name.is_empty() {
            continue;
        }
        if out.iter().any(|e| e.name.eq_ignore_ascii_case(&name)) {
            continue;
        }
        let mut e = entry;
        e.name = name;
        out.push(e);
    }
    Ok(out)
}

/// Fetch and parse a store index from an http:// URL, file:// URL or local path.
pub fn fetch_index(url: &str) -> Result<Vec<StoreEntry>, String> {
    let text = crate::services::updater::fetch_text(url)?;
    parse_index(&text)
}

fn hex_encode(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let t = s.trim();
    if t.len() % 2 != 0 || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Hex value has an odd length or non-hex characters".into());
    }
    (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).map_err(|e| e.to_string())).collect()
}

/// The exact bytes covered by a store index signature: the compact JSON serialisation of the
/// "plugins" array (so reformatting or adding a "signature" field does not break it).
pub fn canonical_payload(text: &str) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("Invalid store index: {e}"))?;
    let arr = v.get("plugins").ok_or_else(|| "Store index has no \"plugins\" array".to_string())?;
    if !arr.is_array() {
        return Err("Store index has no \"plugins\" array".to_string());
    }
    serde_json::to_string(arr).map_err(|e| e.to_string())
}

/// Signature (hex) attached to a store index, if any.
pub fn signature_of(text: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let s = v.get("signature")?.as_str()?.trim();
    if s.is_empty() { None } else { Some(s.to_string()) }
}

/// Sign a store index with a 32-byte Ed25519 seed (hex). Returns the signature as hex.
pub fn sign_index(seed_hex: &str, text: &str) -> Result<String, String> {
    let payload = canonical_payload(text)?;
    let seed = hex_decode(seed_hex)?;
    if seed.len() != 32 {
        return Err(format!("Signing seed must be 32 bytes (64 hex chars), got {} bytes", seed.len()));
    }
    let kp = ring::signature::Ed25519KeyPair::from_seed_unchecked(&seed).map_err(|e| format!("Invalid signing seed: {e}"))?;
    Ok(hex_encode(kp.sign(payload.as_bytes()).as_ref()))
}

/// Verify a store index signature against a 32-byte Ed25519 public key (hex).
pub fn verify_index(pubkey_hex: &str, text: &str) -> Result<(), String> {
    let sig_hex = signature_of(text).ok_or_else(|| "Store index is not signed".to_string())?;
    let payload = canonical_payload(text)?;
    let key = hex_decode(pubkey_hex)?;
    if key.len() != 32 {
        return Err(format!("Store public key must be 32 bytes (64 hex chars), got {} bytes", key.len()));
    }
    let sig = hex_decode(&sig_hex)?;
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, &key)
        .verify(payload.as_bytes(), &sig)
        .map_err(|_| "Store index signature does not match (wrong key or tampered index)".to_string())
}

/// Return the index text with its "signature" field set to `sig_hex` (pretty-printed JSON).
pub fn with_signature(text: &str, sig_hex: &str) -> Result<String, String> {
    let mut v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("Invalid store index: {e}"))?;
    let obj = v.as_object_mut().ok_or_else(|| "Store index must be a JSON object".to_string())?;
    obj.insert("signature".into(), serde_json::Value::String(sig_hex.trim().to_string()));
    serde_json::to_string_pretty(&v).map_err(|e| e.to_string())
}

/// Fetch a store index and check its signature when a public key is configured.
/// Returns the entries and whether the signature was verified (`false` only when no key is set).
pub fn fetch_index_verified(url: &str, pubkey_hex: &str) -> Result<(Vec<StoreEntry>, bool), String> {
    let text = crate::services::updater::fetch_text(url)?;
    let entries = parse_index(&text)?;
    let key = pubkey_hex.trim();
    if key.is_empty() {
        return Ok((entries, false));
    }
    verify_index(key, &text)?;
    Ok((entries, true))
}

/// File-system safe slug for a plugin name.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let s = out.trim_matches('-').to_string();
    if s.is_empty() { "plugin".to_string() } else { s.chars().take(60).collect() }
}

/// Install a store entry as a manifest file (disabled by default) and return its path.
pub fn install_entry(data_dir: &Path, entry: &StoreEntry) -> Result<PathBuf, String> {
    if entry.name.trim().is_empty() {
        return Err("Store entry has no name".into());
    }
    let dir = plugins_dir(data_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create plugins folder: {e}"))?;
    let path = dir.join(format!("{}.json", slug(&entry.name)));
    let manifest = serde_json::json!({
        "name": entry.name.trim(),
        "version": entry.version,
        "description": entry.description,
        "author": entry.author,
        "enabled": false,
        "actions": entry.actions,
    });
    std::fs::write(&path, serde_json::to_string_pretty(&manifest).unwrap_or_default()).map_err(|e| format!("Could not write manifest: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_store_index_verifies_and_detects_tampering() {
        let (seed, pubkey) = crate::services::updater::generate_signing_key().unwrap();
        let (_, other_pub) = crate::services::updater::generate_signing_key().unwrap();
        let text = r#"{"plugins":[{"name":"Weather","version":"1.0.0","actions":[{"id":"a","kind":"open_url","value":"https://example.com"}]},{"name":"Notes","version":"0.2.0"}]}"#;
        assert!(verify_index(&pubkey, text).unwrap_err().contains("not signed"));
        let sig = sign_index(&seed, text).unwrap();
        let signed = with_signature(text, &sig).unwrap();
        assert!(verify_index(&pubkey, &signed).is_ok());
        // Reformatting or reordering keys keeps the signature valid: only the plugins array is covered.
        let reordered = serde_json::json!({"signature": sig, "plugins": [
            {"version":"1.0.0","name":"Weather","actions":[{"value":"https://example.com","kind":"open_url","id":"a"}]},
            {"version":"0.2.0","name":"Notes"}]});
        assert!(verify_index(&pubkey, &reordered.to_string()).is_ok());
        // A tampered plugin list fails, and so does the wrong key.
        let tampered = signed.replace("example.com", "evil.example");
        assert!(verify_index(&pubkey, &tampered).unwrap_err().contains("does not match"));
        assert!(verify_index(&other_pub, &signed).is_err());
        assert!(verify_index("zz", &signed).unwrap_err().contains("Hex"));
        assert!(verify_index(&pubkey, "not json").is_err());
        // Signing needs a 32-byte seed and a valid index.
        assert!(sign_index("abcd", text).unwrap_err().contains("32 bytes"));
        assert!(sign_index(&seed, "{}").is_err());
        // A signed index still parses into the same entries.
        let list = parse_index(&signed).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Weather");
    }

    #[test]
    fn parses_index_skips_invalid_and_duplicates() {
        let text = r#"{"plugins":[
            {"name":"Weather","version":"1.0.0","description":"Shows weather","author":"ACME","actions":[{"id":"a","label":"Open radar","kind":"open_url","value":"https://example.com/radar"}]},
            {"name":"","version":"1.0"},
            {"version":"2.0"},
            {"name":"weather","version":"9.9"},
            {"name":"Notes","version":"0.2.0"}
        ]}"#;
        let list = parse_index(text).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Weather");
        assert_eq!(list[0].version, "1.0.0");
        assert_eq!(list[0].actions.len(), 1);
        assert_eq!(list[0].actions[0].kind, "open_url");
        assert_eq!(list[1].name, "Notes");
        assert!(parse_index("not json").is_err());
        assert!(parse_index("{\"plugins\":{}}").is_err());
        assert!(parse_index("{}").is_err());
        assert_eq!(slug("My Cool Plugin!"), "my-cool-plugin");
        assert_eq!(slug("!!!"), "plugin");
    }

    #[test]
    fn installs_manifest_and_store_scan_finds_it() {
        let dir = std::env::temp_dir().join(format!("tdn-pstore-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let entry = StoreEntry {
            name: "Clipboard Notes".into(),
            version: "1.2.0".into(),
            description: "Saves snippets".into(),
            author: "ACME".into(),
            actions: vec![PluginAction { id: "copy".into(), label: "Copy note".into(), kind: "copy_text".into(), value: "Hello from the store".into() }],
        };
        let path = install_entry(&dir, &entry).unwrap();
        assert_eq!(path.file_name().unwrap().to_string_lossy(), "clipboard-notes.json");
        let list = crate::services::plugins::scan(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Clipboard Notes");
        assert!(!list[0].enabled, "store installs start disabled");
        assert_eq!(list[0].actions.len(), 1);
        assert!(crate::services::plugins::plan_action(&list[0].actions[0]).is_ok());
        // Empty names are rejected.
        let bad = StoreEntry::default();
        assert!(install_entry(&dir, &bad).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fetch_index_reads_local_file() {
        let dir = std::env::temp_dir().join(format!("tdn-pstore-idx-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let idx = dir.join("index.json");
        std::fs::write(&idx, r#"{"plugins":[{"name":"Demo","version":"1.0.0","actions":[]}]}"#).unwrap();
        let list = fetch_index(&idx.to_string_lossy()).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Demo");
        assert!(fetch_index("https://example.invalid/index.json").unwrap_err().contains("HTTPS"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
