// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Update check groundwork: reads an update manifest (latest.json) from an http:// URL,
// a file:// URL or a local path and compares versions. Downloading/installing updates
// and signed manifests are not implemented yet — newer versions are opened in the browser.
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::time::Duration;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct UpdateManifest {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub published: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct UpdateCheck {
    pub current: String,
    pub latest: String,
    pub newer: bool,
    pub url: String,
    pub notes: String,
    pub published: String,
}

/// Split a version string like "v0.14.0" or "0.14.0-beta.1" into numeric parts.
pub fn parse_version(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse::<u64>().ok())
        .collect()
}

/// True when `remote` is strictly newer than `current` (numeric comparison, missing parts = 0).
pub fn is_newer(current: &str, remote: &str) -> bool {
    let a = parse_version(current);
    let b = parse_version(remote);
    if b.is_empty() {
        return false;
    }
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if y > x { return true; }
        if y < x { return false; }
    }
    false
}

/// Fetch text from an http:// URL, a file:// URL or a local path. HTTPS is not fetched
/// in-app (the release URL is opened in the default browser instead).
pub fn fetch_text(target: &str) -> Result<String, String> {
    let target = target.trim();
    if target.is_empty() {
        return Err("No update URL configured".into());
    }
    if let Some(path) = target.strip_prefix("file://") {
        return std::fs::read_to_string(path).map_err(|e| format!("Could not read {path}: {e}"));
    }
    if let Some(rest) = target.strip_prefix("http://") {
        let (hostport, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let addr = if hostport.contains(':') { hostport.to_string() } else { format!("{hostport}:80") };
        let mut s = std::net::TcpStream::connect(&addr).map_err(|e| format!("Could not connect to {addr}: {e}"))?;
        let _ = s.set_read_timeout(Some(Duration::from_secs(8)));
        let req = format!("GET {path} HTTP/1.1\r\nHost: {hostport}\r\nUser-Agent: TwinDeskNative/{}\r\nConnection: close\r\n\r\n", crate::app::VERSION);
        s.write_all(req.as_bytes()).map_err(|e| format!("Could not send request: {e}"))?;
        let mut resp = String::new();
        s.read_to_string(&mut resp).map_err(|e| format!("Could not read response: {e}"))?;
        let (head, body) = resp.split_once("\r\n\r\n").ok_or_else(|| "Malformed HTTP response".to_string())?;
        let status = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("");
        if !status.starts_with('2') {
            return Err(format!("Update server returned {status}"));
        }
        return Ok(body.to_string());
    }
    if target.starts_with("https://") {
        return Err("HTTPS update URLs are not fetched by the app in this build — use http:// on your LAN or a local file path, or open the URL in a browser.".into());
    }
    std::fs::read_to_string(target).map_err(|e| format!("Could not read {target}: {e}"))
}

/// Check an update manifest against the current version.
pub fn check(current: &str, target: &str) -> Result<UpdateCheck, String> {
    let text = fetch_text(target)?;
    let m: UpdateManifest = serde_json::from_str(&text).map_err(|e| format!("Invalid update manifest: {e}"))?;
    if m.version.trim().is_empty() {
        return Err("Update manifest has no version".into());
    }
    Ok(UpdateCheck {
        current: current.to_string(),
        latest: m.version.clone(),
        newer: is_newer(current, &m.version),
        url: m.url,
        notes: m.notes,
        published: m.published,
    })
}

/// One-line human summary of a check result.
pub fn summary(c: &UpdateCheck) -> String {
    if c.newer {
        format!("Update available: {} (current {})", c.latest, c.current)
    } else {
        format!("Up to date: {} is the latest (current {})", c.latest, c.current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison() {
        assert!(is_newer("0.13.0", "0.14.0"));
        assert!(is_newer("0.13.0", "v0.13.1"));
        assert!(is_newer("0.9.9", "0.10.0"));
        assert!(is_newer("1.0", "1.0.1"));
        assert!(!is_newer("0.14.0", "0.14.0"));
        assert!(!is_newer("0.14.0", "0.13.9"));
        assert!(!is_newer("0.14.0", ""));
        assert_eq!(parse_version("v0.14.0-beta.2"), vec![0, 14, 0, 2]);
        assert_eq!(parse_version("garbage"), Vec::<u64>::new());
    }

    #[test]
    fn check_reads_local_manifest() {
        let dir = std::env::temp_dir().join(format!("tdn-upd-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("latest.json");
        std::fs::write(&f, "{\"version\":\"0.15.0\",\"url\":\"https://example.invalid/releases/v0.15.0\",\"notes\":\"Test release\",\"published\":\"2026-12-29\"}").unwrap();
        let r = check("0.14.0", &f.to_string_lossy()).unwrap();
        assert!(r.newer);
        assert_eq!(r.latest, "0.15.0");
        assert_eq!(r.notes, "Test release");
        assert!(summary(&r).contains("Update available"));
        let same = check("0.15.0", &f.to_string_lossy()).unwrap();
        assert!(!same.newer);
        assert!(summary(&same).contains("Up to date"));
        // file:// URL works too.
        let via_url = format!("file://{}", f.to_string_lossy());
        assert!(check("0.14.0", &via_url).unwrap().newer);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_reports_bad_manifests() {
        let dir = std::env::temp_dir().join(format!("tdn-upd-bad-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let bad = dir.join("bad.json");
        std::fs::write(&bad, "not json").unwrap();
        assert!(check("0.14.0", &bad.to_string_lossy()).is_err());
        let empty = dir.join("empty.json");
        std::fs::write(&empty, "{\"version\":\"\"}").unwrap();
        assert!(check("0.14.0", &empty.to_string_lossy()).is_err());
        assert!(check("0.14.0", "").is_err());
        assert!(check("0.14.0", "https://example.invalid/latest.json").unwrap_err().contains("HTTPS"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
