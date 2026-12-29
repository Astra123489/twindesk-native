// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// SMB share helper: builds the Windows `net share` commands that expose a folder read-only on
// the LAN, the UNC path other devices open, and the firewall rule that allows SMB (TCP 445).
// The app never runs the admin commands (they need Administrator); it only copies them.
use std::path::Path;

pub const DEFAULT_SHARE: &str = "TwinDeskReceived";

/// A Windows share name: 1–32 characters — letters, digits, dash, underscore or dot.
pub fn valid_share_name(name: &str) -> bool {
    let n = name.len();
    (1..=32).contains(&n) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

fn share_name(name: &str) -> &str {
    let n = name.trim();
    if valid_share_name(n) { n } else { DEFAULT_SHARE }
}

/// Commands to create a read-only share of `dir` and to remove it again.
pub fn share_commands(dir: &Path) -> (String, String) {
    share_commands_named(dir, DEFAULT_SHARE)
}

/// Same as `share_commands` with a custom share name (falls back to the default if invalid).
pub fn share_commands_named(dir: &Path, name: &str) -> (String, String) {
    let name = share_name(name);
    let d = dir.display().to_string();
    let create = format!("net share {name}=\"{d}\" /GRANT:Everyone,READ");
    let remove = format!("net share {name} /DELETE");
    (create, remove)
}

/// UNC path other devices (or this PC's Explorer) use to open the share.
pub fn unc_path(name: &str) -> String {
    format!("\\\\localhost\\{}", share_name(name))
}

/// Command that opens Windows Firewall for SMB file sharing (TCP 445) on private networks.
pub fn firewall_command(name: &str) -> String {
    let n = share_name(name);
    format!("netsh advfirewall firewall add rule name=\"TwinDesk SMB ({n})\" dir=in action=allow protocol=TCP localport=445 profile=private")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_share_and_remove_commands() {
        let (create, remove) = share_commands(Path::new(r"C:/Users/Astra/AppData/Roaming/TwinDeskNative/default/received"));
        assert!(create.starts_with("net share TwinDeskReceived=\""));
        assert!(create.ends_with("\" /GRANT:Everyone,READ"));
        assert!(create.contains("received"));
        assert_eq!(remove, "net share TwinDeskReceived /DELETE");
    }

    #[test]
    fn validates_share_names_and_falls_back_to_default() {
        assert!(valid_share_name("TwinDesk"));
        assert!(valid_share_name("TD-Share_2"));
        assert!(valid_share_name("TwinDeskReceived"));
        assert!(valid_share_name("share.v2"));
        assert!(!valid_share_name(""));
        assert!(!valid_share_name("has space"));
        assert!(!valid_share_name("bad\\slash"));
        assert!(!valid_share_name("semi;colon"));
        assert!(!valid_share_name(&"x".repeat(33)));
        assert!(!valid_share_name("dots..ok?"));
        let (create, remove) = share_commands_named(Path::new(r"C:/recv"), "bad name");
        assert!(create.starts_with("net share TwinDeskReceived=\""));
        assert_eq!(remove, "net share TwinDeskReceived /DELETE");
    }

    #[test]
    fn builds_named_share_unc_and_firewall_commands() {
        let (create, remove) = share_commands_named(Path::new(r"C:/Users/Astra/received"), "Desk-Share");
        assert_eq!(create, r#"net share Desk-Share="C:/Users/Astra/received" /GRANT:Everyone,READ"#);
        assert_eq!(remove, "net share Desk-Share /DELETE");
        assert_eq!(unc_path("Desk-Share"), r"\\localhost\Desk-Share");
        assert_eq!(unc_path("bad name"), r"\\localhost\TwinDeskReceived");
        let fw = firewall_command("Desk-Share");
        assert!(fw.starts_with(r#"netsh advfirewall firewall add rule name="TwinDesk SMB (Desk-Share)""#));
        assert!(fw.contains("protocol=TCP localport=445 profile=private"));
    }
}
