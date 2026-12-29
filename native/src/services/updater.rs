// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Update check + download groundwork: reads an update manifest (latest.json) from an
// http:// URL, a file:// URL or a local path, compares versions, and can download the
// new binary into <profile>/updates/<version>/ verifying its SHA-256 against the manifest.
// Installing/replacing the running exe and signed manifests are not implemented yet.
use ring::digest::{digest, SHA256};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::Path;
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
    #[serde(default)]
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct UpdateCheck {
    pub current: String,
    pub latest: String,
    pub newer: bool,
    pub url: String,
    pub notes: String,
    pub published: String,
    #[serde(default)]
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DownloadReport {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    pub expected: String,
    pub verified: bool,
    pub source: String,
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

/// Lowercase hex SHA-256 of a byte slice.
pub fn sha256_hex(data: &[u8]) -> String {
    let d = digest(&SHA256, data);
    d.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Fetch raw bytes from an http:// URL, a file:// URL or a local path.
/// HTTPS is not fetched in-app (release URLs are opened in the browser instead).
pub fn fetch_raw(target: &str) -> Result<Vec<u8>, String> {
    let target = target.trim();
    if target.is_empty() {
        return Err("No URL configured".into());
    }
    if let Some(path) = target.strip_prefix("file://") {
        return std::fs::read(path).map_err(|e| format!("Could not read {path}: {e}"));
    }
    if let Some(rest) = target.strip_prefix("http://") {
        let (hostport, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let addr = if hostport.contains(':') { hostport.to_string() } else { format!("{hostport}:80") };
        let mut s = std::net::TcpStream::connect(&addr).map_err(|e| format!("Could not connect to {addr}: {e}"))?;
        let _ = s.set_read_timeout(Some(Duration::from_secs(15)));
        let req = format!("GET {path} HTTP/1.1\r\nHost: {hostport}\r\nUser-Agent: TwinDeskNative/{}\r\nConnection: close\r\n\r\n", crate::app::VERSION);
        s.write_all(req.as_bytes()).map_err(|e| format!("Could not send request: {e}"))?;
        let mut resp: Vec<u8> = Vec::new();
        s.read_to_end(&mut resp).map_err(|e| format!("Could not read response: {e}"))?;
        let split = resp.windows(4).position(|w| w == b"\r\n\r\n").ok_or_else(|| "Malformed HTTP response".to_string())?;
        let head = String::from_utf8_lossy(&resp[..split]).to_string();
        let status = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("");
        if !status.starts_with('2') {
            return Err(format!("Update server returned {status}"));
        }
        return Ok(resp[split + 4..].to_vec());
    }
    if target.starts_with("https://") {
        return Err("HTTPS URLs are not fetched by the app in this build — use http:// on your LAN or a local file path, or open the URL in a browser.".into());
    }
    std::fs::read(target).map_err(|e| format!("Could not read {target}: {e}"))
}

/// Fetch text from an http:// URL, a file:// URL or a local path.
pub fn fetch_text(target: &str) -> Result<String, String> {
    fetch_raw(target).map(|b| String::from_utf8_lossy(&b).to_string())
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
        sha256: m.sha256,
    })
}

/// Download `url` to `dest` and verify its SHA-256 against the manifest.
/// When the manifest has no sha256 the file is still saved but reported as not verified;
/// when it has one and it does not match, nothing is written and an error is returned.
pub fn download_to(url: &str, dest: &Path, expected_sha256: &str) -> Result<DownloadReport, String> {
    let data = fetch_raw(url)?;
    let actual = sha256_hex(&data);
    let expected = expected_sha256.trim().to_lowercase();
    if !expected.is_empty() && expected != actual {
        return Err(format!("SHA-256 mismatch: manifest says {expected}, downloaded file is {actual} — nothing was saved"));
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
    }
    std::fs::write(dest, &data).map_err(|e| format!("Could not write {}: {e}", dest.display()))?;
    Ok(DownloadReport {
        path: dest.to_string_lossy().to_string(),
        bytes: data.len() as u64,
        sha256: actual,
        expected,
        verified: !expected_sha256.trim().is_empty(),
        source: url.to_string(),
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
    fn sha256_known_vector() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn check_reads_local_manifest() {
        let dir = std::env::temp_dir().join(format!("tdn-upd-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("latest.json");
        std::fs::write(&f, "{\"version\":\"0.15.0\",\"url\":\"https://example.invalid/releases/v0.15.0\",\"notes\":\"Test release\",\"published\":\"2026-12-29\",\"sha256\":\"abc\"}").unwrap();
        let r = check("0.14.0", &f.to_string_lossy()).unwrap();
        assert!(r.newer);
        assert_eq!(r.latest, "0.15.0");
        assert_eq!(r.notes, "Test release");
        assert_eq!(r.sha256, "abc");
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

    #[test]
    fn download_verifies_sha256_and_rejects_mismatch() {
        let dir = std::env::temp_dir().join(format!("tdn-upd-dl-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("payload.bin");
        let payload: Vec<u8> = (0u8..=255).collect();
        std::fs::write(&src, &payload).unwrap();
        let url = format!("file://{}", src.to_string_lossy());
        let good = sha256_hex(&payload);
        let dest = dir.join("updates").join("0.99.0").join("twindesk-native.exe");
        // Matching hash -> saved and verified.
        let rep = download_to(&url, &dest, &good).unwrap();
        assert!(rep.verified);
        assert_eq!(rep.bytes, 256);
        assert_eq!(std::fs::read(&dest).unwrap(), payload);
        // No hash in manifest -> saved but reported unverified.
        let dest2 = dir.join("updates").join("unverified.bin");
        let rep2 = download_to(&url, &dest2, "").unwrap();
        assert!(!rep2.verified);
        assert!(dest2.exists());
        // Wrong hash -> error and nothing written.
        let dest3 = dir.join("updates").join("bad.bin");
        let err = download_to(&url, &dest3, "00").unwrap_err();
        assert!(err.contains("SHA-256 mismatch"));
        assert!(!dest3.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
