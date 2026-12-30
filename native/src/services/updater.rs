// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Update check + download: reads an update manifest (latest.json) from an https:// URL (GitHub
// releases), an http:// URL, a file:// URL or a local path, compares versions, and can download the
// new binary into <profile>/updates/<version>/ verifying its SHA-256 against the manifest.
// Manifests can be signed with Ed25519: the signature covers "version\nurl\nsha256" and is
// checked when a public key is configured (Settings → Updates or update_pubkey in settings.json).
// Downloaded updates (zip or exe) can be installed: the payload is extracted, then a detached
// .cmd helper waits for this process to exit, swaps the exe and restarts it.
use ring::digest::{digest, SHA256};
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};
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
    /// Hex Ed25519 signature over the canonical payload "version\nurl\nsha256".
    #[serde(default)]
    pub signature: String,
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
    /// None when no public key is configured; Some(true/false) when a key was used to verify.
    #[serde(default)]
    pub signature_ok: Option<bool>,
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

/// The exact bytes covered by a manifest signature.
pub fn canonical_payload(m: &UpdateManifest) -> String {
    format!("{}\n{}\n{}", m.version.trim(), m.url.trim(), m.sha256.trim().to_lowercase())
}

/// Generate a new Ed25519 update-signing key pair. Returns (seed hex, public key hex).
pub fn generate_signing_key() -> Result<(String, String), String> {
    let rng = SystemRandom::new();
    let mut seed = [0u8; 32];
    rng.fill(&mut seed).map_err(|_| "Could not generate a random seed".to_string())?;
    let kp = Ed25519KeyPair::from_seed_unchecked(&seed).map_err(|e| format!("Key generation failed: {e}"))?;
    Ok((hex_encode(&seed), hex_encode(kp.public_key().as_ref())))
}

/// Sign a manifest with the 32-byte Ed25519 seed (hex). Returns the signature as hex.
pub fn sign_manifest(seed_hex: &str, m: &UpdateManifest) -> Result<String, String> {
    let seed = hex_decode(seed_hex)?;
    if seed.len() != 32 {
        return Err(format!("Signing seed must be 32 bytes (64 hex chars), got {} bytes", seed.len()));
    }
    let kp = Ed25519KeyPair::from_seed_unchecked(&seed).map_err(|e| format!("Invalid signing seed: {e}"))?;
    let sig = kp.sign(canonical_payload(m).as_bytes());
    Ok(hex_encode(sig.as_ref()))
}

/// Verify a manifest signature against a 32-byte Ed25519 public key (hex).
pub fn verify_manifest(pubkey_hex: &str, m: &UpdateManifest) -> Result<(), String> {
    if m.signature.trim().is_empty() {
        return Err("Manifest has no signature".into());
    }
    let key = hex_decode(pubkey_hex)?;
    if key.len() != 32 {
        return Err(format!("Update public key must be 32 bytes (64 hex chars), got {} bytes", key.len()));
    }
    let sig = hex_decode(m.signature.trim())?;
    UnparsedPublicKey::new(&ED25519, &key)
        .verify(canonical_payload(m).as_bytes(), &sig)
        .map_err(|_| "Signature does not match the manifest (wrong key or tampered manifest)".to_string())
}

fn hex_encode(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let t = s.trim();
    if t.len() % 2 != 0 {
        return Err("Hex string has an odd length".into());
    }
    let mut out = Vec::with_capacity(t.len() / 2);
    let bytes = t.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let h = std::str::from_utf8(&bytes[i..i + 2]).map_err(|_| "Invalid hex".to_string())?;
        out.push(u8::from_str_radix(h, 16).map_err(|_| format!("Invalid hex byte: {h}"))?);
        i += 2;
    }
    Ok(out)
}

/// Fetch raw bytes from an https:// URL (GitHub releases), an http:// URL, a file:// URL or a
/// local path. HTTPS uses rustls with the bundled webpki roots and follows up to 8 redirects
/// (GitHub release assets redirect to objects.githubusercontent.com).
pub fn fetch_raw(target: &str) -> Result<Vec<u8>, String> {
    let mut current = target.trim().to_string();
    if current.is_empty() {
        return Err("No URL configured".into());
    }
    for _ in 0..8 {
        if current.starts_with("https://") {
            let (status, location, body) = https_get(&current)?;
            if (300..400).contains(&status) {
                if let Some(loc) = location {
                    current = resolve_redirect(&current, &loc);
                    continue;
                }
                return Err(format!("Update server returned {status} without a Location"));
            }
            if status / 100 != 2 {
                return Err(format!("Update server returned {status}"));
            }
            return Ok(body);
        }
        return fetch_plain(&current);
    }
    Err("Too many redirects while fetching the update".into())
}

/// One HTTPS GET with rustls + webpki roots. Returns (status, Location header, decoded body).
fn https_get(url: &str) -> Result<(u16, Option<String>, Vec<u8>), String> {
    let rest = url.strip_prefix("https://").ok_or_else(|| "Not an https URL".to_string())?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let host = hostport.split(':').next().unwrap_or(hostport).to_string();
    let port = hostport.rsplit_once(':').and_then(|(_, p)| p.parse::<u16>().ok()).unwrap_or(443);
    let addr = format!("{host}:{port}");
    let tcp = std::net::TcpStream::connect(&addr).map_err(|e| format!("Could not connect to {addr}: {e}"))?;
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = tcp.set_write_timeout(Some(Duration::from_secs(15)));
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    let cfg = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("TLS setup failed: {e}"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let server_name = rustls::pki_types::ServerName::try_from(host.clone()).map_err(|e| format!("Bad TLS server name {host}: {e}"))?;
    let conn = rustls::ClientConnection::new(std::sync::Arc::new(cfg), server_name).map_err(|e| format!("TLS connection failed: {e}"))?;
    let mut tls = rustls::StreamOwned::new(conn, tcp);
    let req = format!("GET {path} HTTP/1.1\r\nHost: {hostport}\r\nUser-Agent: TwinDeskNative/{}\r\nAccept: */*\r\nConnection: close\r\n\r\n", crate::app::VERSION);
    tls.write_all(req.as_bytes()).map_err(|e| format!("Could not send request: {e}"))?;
    let _ = tls.flush();
    let mut resp: Vec<u8> = Vec::new();
    let mut buf = [0u8; 16 * 1024];
    loop {
        match tls.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => resp.extend_from_slice(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(format!("Could not read response: {e}")),
        }
    }
    parse_http_response(&resp)
}

fn parse_http_response(resp: &[u8]) -> Result<(u16, Option<String>, Vec<u8>), String> {
    let split = resp.windows(4).position(|w| w == b"\r\n\r\n").ok_or_else(|| "Malformed HTTPS response".to_string())?;
    let head = String::from_utf8_lossy(&resp[..split]).to_string();
    let status: u16 = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut location = None;
    let mut chunked = false;
    for line in head.lines().skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            if k.eq_ignore_ascii_case("location") {
                location = Some(v.trim().to_string());
            } else if k.eq_ignore_ascii_case("transfer-encoding") && v.to_ascii_lowercase().contains("chunked") {
                chunked = true;
            }
        }
    }
    let raw = &resp[split + 4..];
    let body = if chunked { decode_chunked(raw)? } else { raw.to_vec() };
    Ok((status, location, body))
}

fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let line_end = data.windows(2).position(|w| w == b"\r\n").ok_or_else(|| "Malformed chunked response".to_string())?;
        let size_txt = String::from_utf8_lossy(&data[..line_end]);
        let size = usize::from_str_radix(size_txt.split(';').next().unwrap_or("").trim(), 16).map_err(|_| "Bad chunk size".to_string())?;
        data = &data[line_end + 2..];
        if size == 0 {
            break;
        }
        if data.len() < size {
            return Err("Truncated chunked response".into());
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size..];
        if data.starts_with(b"\r\n") {
            data = &data[2..];
        }
    }
    Ok(out)
}

fn resolve_redirect(base: &str, location: &str) -> String {
    if location.starts_with("http://") || location.starts_with("https://") {
        return location.to_string();
    }
    let rest = base.strip_prefix("https://").or_else(|| base.strip_prefix("http://")).unwrap_or(base);
    let scheme = if base.starts_with("http://") { "http" } else { "https" };
    let (hostport, _) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if location.starts_with('/') {
        format!("{scheme}://{hostport}{location}")
    } else {
        format!("{scheme}://{hostport}/{location}")
    }
}

/// file:// URLs, plain http:// URLs and local paths.
fn fetch_plain(target: &str) -> Result<Vec<u8>, String> {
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
    std::fs::read(target).map_err(|e| format!("Could not read {target}: {e}"))
}

/// Fetch text from an http:// URL, a file:// URL or a local path.
pub fn fetch_text(target: &str) -> Result<String, String> {
    fetch_raw(target).map(|b| String::from_utf8_lossy(&b).to_string())
}

/// Check an update manifest against the current version (no signature verification).
pub fn check(current: &str, target: &str) -> Result<UpdateCheck, String> {
    check_with_key(current, target, None)
}

/// Check a manifest and, when `pubkey_hex` is Some and non-empty, require a valid Ed25519 signature.
pub fn check_with_key(current: &str, target: &str, pubkey_hex: Option<&str>) -> Result<UpdateCheck, String> {
    let text = fetch_text(target)?;
    let m: UpdateManifest = serde_json::from_str(&text).map_err(|e| format!("Invalid update manifest: {e}"))?;
    if m.version.trim().is_empty() {
        return Err("Update manifest has no version".into());
    }
    let key = pubkey_hex.map(|k| k.trim()).filter(|k| !k.is_empty());
    let signature_ok = match key {
        Some(k) => {
            verify_manifest(k, &m)?;
            Some(true)
        }
        None => None,
    };
    Ok(UpdateCheck {
        current: current.to_string(),
        latest: m.version.clone(),
        newer: is_newer(current, &m.version),
        url: m.url,
        notes: m.notes,
        published: m.published,
        sha256: m.sha256,
        signature_ok,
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

/// True when the file starts with a zip local-file header (PK\x03\x04).
pub fn is_zip(path: &Path) -> bool {
    std::fs::read(path).map(|b| b.len() >= 4 && &b[..4] == b"PK\x03\x04").unwrap_or(false)
}

/// Extract the first `twindesk-native.exe` entry from a release zip into `dest`.
pub fn extract_exe_from_zip(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| format!("Could not open {}: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(|e| format!("Not a valid zip file: {e}"))?;
    let mut found: Option<String> = None;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().to_string();
            if !entry.is_dir() && name.to_lowercase().ends_with("twindesk-native.exe") {
                found = Some(name);
                break;
            }
        }
    }
    let name = found.ok_or_else(|| "The zip does not contain twindesk-native.exe".to_string())?;
    let mut entry = archive.by_name(&name).map_err(|e| format!("Could not read {name}: {e}"))?;
    let mut bytes: Vec<u8> = Vec::with_capacity(entry.size() as usize);
    std::io::Read::read_to_end(&mut entry, &mut bytes).map_err(|e| format!("Could not extract {name}: {e}"))?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
    }
    std::fs::write(dest, &bytes).map_err(|e| format!("Could not write {}: {e}", dest.display()))?;
    Ok(())
}

/// Prepare the executable to install from a downloaded payload (zip or raw exe).
pub fn prepare_install_payload(downloaded: &Path, work_dir: &Path) -> Result<std::path::PathBuf, String> {
    if !downloaded.is_file() {
        return Err(format!("Downloaded file not found: {}", downloaded.display()));
    }
    if is_zip(downloaded) {
        let dest = work_dir.join("twindesk-native.exe");
        extract_exe_from_zip(downloaded, &dest)?;
        Ok(dest)
    } else if downloaded.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case("exe")).unwrap_or(false) {
        Ok(downloaded.to_path_buf())
    } else {
        Err("Downloaded file is neither a .zip nor a .exe".into())
    }
}

/// Build the detached .cmd helper that waits for `pid` to exit, swaps the exe and optionally restarts it.
pub fn install_script(pid: u32, current_exe: &Path, new_exe: &Path, restart: bool) -> String {
    let cur = current_exe.display().to_string();
    let new = new_exe.display().to_string();
    let start = if restart { format!("start \"\" \"{cur}\"\r\n") } else { String::new() };
    format!(
        "@echo off\r\nsetlocal\r\n:wait\r\ntasklist /FI \"PID eq {pid}\" 2>nul | find \"{pid}\" >nul\r\nif not errorlevel 1 (\r\n  ping -n 2 127.0.0.1 >nul\r\n  goto wait\r\n)\r\nif exist \"{cur}.old\" del /f /q \"{cur}.old\"\r\nmove /Y \"{cur}\" \"{cur}.old\" >nul\r\ncopy /Y \"{new}\" \"{cur}\" >nul\r\n{start}del /f /q \"{cur}.old\" >nul 2>nul\r\ndel \"%~f0\"\r\n"
    )
}

/// Write the install helper script next to the new executable and return its path.
pub fn write_install_script(pid: u32, current_exe: &Path, new_exe: &Path, restart: bool) -> Result<std::path::PathBuf, String> {
    let dir = new_exe.parent().unwrap_or_else(|| Path::new("."));
    let script_path = dir.join("twindesk-install.cmd");
    std::fs::write(&script_path, install_script(pid, current_exe, new_exe, restart)).map_err(|e| format!("Could not write install script: {e}"))?;
    Ok(script_path)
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
        assert!(check("0.14.0", "https://example.invalid/latest.json").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ed25519_sign_and_verify_manifest() {
        let (seed, pubkey) = generate_signing_key().unwrap();
        assert_eq!(seed.len(), 64);
        assert_eq!(pubkey.len(), 64);
        let mut m = UpdateManifest { version: "0.99.0".into(), url: "http://example.test/app.zip".into(), sha256: "AB".repeat(32), notes: "Signed".into(), published: "2026-12-29".into(), signature: String::new() };
        let sig = sign_manifest(&seed, &m).unwrap();
        assert_eq!(sig.len(), 128);
        m.signature = sig;
        verify_manifest(&pubkey, &m).unwrap();
        // Tampering any signed field invalidates the signature.
        let mut tampered = m.clone();
        tampered.sha256 = "00".repeat(32);
        assert!(verify_manifest(&pubkey, &tampered).unwrap_err().contains("Signature"));
        let mut unsigned = m.clone();
        unsigned.signature.clear();
        assert!(verify_manifest(&pubkey, &unsigned).unwrap_err().contains("no signature"));
        // Wrong key fails; malformed keys/seeds are rejected.
        let (_, other_pub) = generate_signing_key().unwrap();
        assert!(verify_manifest(&other_pub, &m).is_err());
        assert!(sign_manifest("abcd", &m).is_err());
        assert!(verify_manifest("zz", &m).is_err());
    }

    #[test]
    fn check_with_key_requires_valid_signature_when_key_configured() {
        let (seed, pubkey) = generate_signing_key().unwrap();
        let dir = std::env::temp_dir().join(format!("tdn-upd-sig-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("latest.json");
        let mut m = UpdateManifest { version: "0.99.0".into(), url: "http://example.test/app.zip".into(), sha256: "cd".repeat(32), notes: "Signed release".into(), published: "2026-12-29".into(), signature: String::new() };
        m.signature = sign_manifest(&seed, &m).unwrap();
        std::fs::write(&f, serde_json::to_string(&m).unwrap()).unwrap();
        let path = f.to_string_lossy().to_string();
        // No key configured -> accepted, signature_ok None.
        let r = check_with_key("0.1.0", &path, None).unwrap();
        assert_eq!(r.signature_ok, None);
        assert!(r.newer);
        // Correct key -> verified.
        let r = check_with_key("0.1.0", &path, Some(&pubkey)).unwrap();
        assert_eq!(r.signature_ok, Some(true));
        // Wrong key -> error.
        let (_, other) = generate_signing_key().unwrap();
        assert!(check_with_key("0.1.0", &path, Some(&other)).is_err());
        // Tampered manifest on disk -> error with the configured key.
        let mut bad = m.clone();
        bad.version = "9.9.9".into();
        std::fs::write(&f, serde_json::to_string(&bad).unwrap()).unwrap();
        assert!(check_with_key("0.1.0", &path, Some(&pubkey)).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn install_script_and_zip_payload_extraction() {
        use std::io::Write as _;
        let script = install_script(4242, Path::new(r"C://Apps//TwinDesk Native//twindesk-native.exe"), Path::new(r"C://Updates//twindesk-native.exe"), true);
        assert!(script.contains("PID eq 4242"));
        assert!(script.contains(r#"move /Y "C://Apps//TwinDesk Native//twindesk-native.exe""#));
        assert!(script.contains(r#"copy /Y "C://Updates//twindesk-native.exe""#));
        assert!(script.contains(r#"start "" "C://Apps//TwinDesk Native//twindesk-native.exe""#));
        assert!(script.contains(".old"));
        assert!(!install_script(1, Path::new("a.exe"), Path::new("b.exe"), false).contains(r#"start """#));
        // Build a small zip containing a fake exe and extract it.
        let dir = std::env::temp_dir().join(format!("tdn-upd-inst-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("release.zip");
        {
            let f = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            zw.start_file("twindesk-native-0.99.0/twindesk-native.exe", opts).unwrap();
            zw.write_all(b"MZ fake exe payload").unwrap();
            zw.finish().unwrap();
        }
        assert!(is_zip(&zip_path));
        let payload = prepare_install_payload(&zip_path, &dir.join("work")).unwrap();
        assert_eq!(payload.file_name().unwrap().to_string_lossy(), "twindesk-native.exe");
        assert_eq!(std::fs::read(&payload).unwrap(), b"MZ fake exe payload");
        // A zip without the exe is rejected.
        let bad_zip = dir.join("bad.zip");
        {
            let f = std::fs::File::create(&bad_zip).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("readme.txt", opts).unwrap();
            zw.write_all(b"nothing here").unwrap();
            zw.finish().unwrap();
        }
        assert!(prepare_install_payload(&bad_zip, &dir.join("work2")).unwrap_err().contains("does not contain"));
        // Raw exe passes through; other files are rejected.
        let raw = dir.join("twindesk-native.exe");
        std::fs::write(&raw, b"MZ raw").unwrap();
        assert_eq!(prepare_install_payload(&raw, &dir).unwrap(), raw);
        let txt = dir.join("notes.txt");
        std::fs::write(&txt, b"hi").unwrap();
        assert!(prepare_install_payload(&txt, &dir).is_err());
        let script_path = write_install_script(99, &raw, &raw, false).unwrap();
        assert!(std::fs::read_to_string(&script_path).unwrap().contains("PID eq 99"));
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
