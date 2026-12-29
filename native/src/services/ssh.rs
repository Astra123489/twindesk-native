// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// SSH setup helper: detects the OpenSSH client/server, creates an ed25519 key with
// ssh-keygen, adds it to authorized_keys, and prints the elevated commands that
// install/start sshd. Installing sshd itself needs Administrator rights, so the app
// only provides the commands to copy.
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug, Default)]
pub struct SshStatus {
    pub client: bool,
    pub sshd_exe: bool,
    pub port_open: bool,
    pub key_ready: bool,
    pub authorized: bool,
}

#[derive(Clone, Debug)]
pub struct KeyInfo {
    pub path: PathBuf,
    pub public_key: String,
    pub created: bool,
    pub in_authorized: bool,
}

/// Default SSH folder (~/.ssh), overridable with TDN_SSH_DIR for tests.
pub fn ssh_dir() -> PathBuf {
    if let Ok(d) = std::env::var("TDN_SSH_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    let home = std::env::var("USERPROFILE").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    home.join(".ssh")
}

/// Standard install location of the Windows OpenSSH Server binary.
pub fn sshd_exe() -> PathBuf {
    PathBuf::from(r"C:\Windows\System32\OpenSSH\sshd.exe")
}

/// Detect the local SSH client/server state without spawning services.
pub fn detect(ssh_dir: &Path) -> SshStatus {
    let client = std::process::Command::new("ssh").arg("-V").output().is_ok();
    let sshd_exe = sshd_exe().exists();
    let port_open = std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], 22)),
        Duration::from_millis(300),
    ).is_ok();
    let pub_path = ssh_dir.join("id_ed25519.pub");
    let key_ready = pub_path.exists();
    let authorized = if key_ready {
        let pk = std::fs::read_to_string(&pub_path).unwrap_or_default().trim().to_string();
        !pk.is_empty() && std::fs::read_to_string(ssh_dir.join("authorized_keys")).map(|a| a.lines().any(|l| l.trim() == pk)).unwrap_or(false)
    } else {
        false
    };
    SshStatus { client, sshd_exe, port_open, key_ready, authorized }
}

/// Create an ed25519 key if missing and make sure it is listed in authorized_keys.
/// Requires the system ssh-keygen (OpenSSH client).
pub fn ensure_key(ssh_dir: &Path) -> Result<KeyInfo, String> {
    std::fs::create_dir_all(ssh_dir).map_err(|e| format!("Could not create {}: {e}", ssh_dir.display()))?;
    let key_path = ssh_dir.join("id_ed25519");
    let mut created = false;
    if !key_path.exists() {
        let out = std::process::Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "twindesk-native", "-f"])
            .arg(&key_path)
            .output()
            .map_err(|e| format!("Could not run ssh-keygen (is the OpenSSH client installed?): {e}"))?;
        if !out.status.success() {
            return Err(format!("ssh-keygen failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
        }
        created = true;
    }
    let pub_path = ssh_dir.join("id_ed25519.pub");
    let public_key = std::fs::read_to_string(&pub_path).map_err(|e| format!("Could not read public key: {e}"))?.trim().to_string();
    let auth_path = ssh_dir.join("authorized_keys");
    let existing = std::fs::read_to_string(&auth_path).unwrap_or_default();
    let mut in_authorized = existing.lines().any(|l| l.trim() == public_key);
    if !in_authorized {
        let mut content = existing;
        if !content.is_empty() && !content.ends_with('\n') {
            content.push('\n');
        }
        content.push_str(&public_key);
        content.push('\n');
        std::fs::write(&auth_path, content).map_err(|e| format!("Could not update authorized_keys: {e}"))?;
        in_authorized = true;
    }
    Ok(KeyInfo { path: key_path, public_key, created, in_authorized })
}

/// Elevated PowerShell commands that install and start the Windows OpenSSH Server.
pub fn setup_commands() -> Vec<&'static str> {
    vec![
        "Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0",
        "Start-Service sshd",
        "Set-Service -Name sshd -StartupType Automatic",
        "New-NetFirewallRule -Name sshd -DisplayName 'OpenSSH Server (sshd)' -Enabled True -Direction Inbound -Protocol TCP -Action Allow -LocalPort 22",
    ]
}

/// Human-readable status lines for the CLI and the Terminal page.
pub fn status_lines(st: &SshStatus, ssh_dir: &Path) -> Vec<String> {
    vec![
        format!("ssh client : {}", if st.client { "available" } else { "not found in PATH" }),
        format!("sshd.exe   : {}", if st.sshd_exe { "installed" } else { "not found (C:\\Windows\\System32\\OpenSSH\\sshd.exe)" }),
        format!("port 22    : {}", if st.port_open { "accepting connections" } else { "not reachable on 127.0.0.1" }),
        format!("key        : {}", if st.key_ready { format!("ready at {}", ssh_dir.join("id_ed25519").display()) } else { "not created yet".to_string() }),
        format!("authorized : {}", if st.authorized { "public key is in authorized_keys" } else { "key not in authorized_keys yet" }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tdn-ssh-{tag}-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn ssh_keygen_available() -> bool {
        std::process::Command::new("ssh-keygen").arg("-?").output().is_ok()
    }

    #[test]
    fn ensure_key_creates_key_and_updates_authorized_keys_once() {
        if !ssh_keygen_available() {
            return; // OpenSSH client not installed on this machine
        }
        let dir = tmp_dir("key");
        let first = ensure_key(&dir).expect("key should be created");
        assert!(first.created);
        assert!(first.in_authorized);
        assert!(first.path.exists());
        assert!(first.public_key.starts_with("ssh-ed25519 "));
        assert!(first.public_key.contains("twindesk-native"));
        // Second call reuses the same key and does not duplicate the authorized_keys line.
        let second = ensure_key(&dir).expect("second call should succeed");
        assert!(!second.created);
        assert_eq!(first.public_key, second.public_key);
        let auth = std::fs::read_to_string(dir.join("authorized_keys")).unwrap();
        assert_eq!(auth.lines().filter(|l| l.trim() == first.public_key).count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_reports_missing_key_in_empty_dir() {
        let dir = tmp_dir("empty");
        let st = detect(&dir);
        assert!(!st.key_ready);
        assert!(!st.authorized);
        let lines = status_lines(&st, &dir);
        assert_eq!(lines.len(), 5);
        assert!(lines[3].contains("not created yet"));
        assert_eq!(setup_commands().len(), 4);
        assert!(setup_commands()[0].contains("OpenSSH.Server"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_sees_key_and_authorization_after_ensure() {
        if !ssh_keygen_available() {
            return;
        }
        let dir = tmp_dir("det");
        ensure_key(&dir).unwrap();
        let st = detect(&dir);
        assert!(st.key_ready);
        assert!(st.authorized);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
