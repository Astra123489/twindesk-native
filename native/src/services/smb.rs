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


/// Parse `net share` output into (share name, path) rows, keeping only folder shares
/// (paths on a drive or UNC paths). The header, the dashed rule and the trailing
/// "The command completed successfully." line are skipped; headers are localised by Windows,
/// so the parser keys off the dashed rule and the path shape instead of English words.
pub fn parse_share_list(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_table = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("---") {
            in_table = true;
            continue;
        }
        if !in_table || t.is_empty() || t.to_lowercase().starts_with("the command completed") {
            continue;
        }
        let Some((name, rest)) = t.split_once(char::is_whitespace) else { continue };
        let path = rest.trim().to_string();
        if path.is_empty() {
            continue;
        }
        let is_folder = path.contains(":\\") || path.contains(":/") || path.starts_with("\\\\");
        if is_folder {
            out.push((name.to_string(), path));
        }
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    out
}

fn run_net(args: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new("net");
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| format!("net could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(if text.is_empty() { "net share failed".into() } else { text }) }
}

/// Folder shares on this computer (needs no elevation to list).
pub fn list_shares() -> Result<Vec<(String, String)>, String> {
    run_net(&["share"]).map(|t| parse_share_list(&t))
}

/// Create a read-only share of `dir`. Needs an elevated process; errors carry net's own message.
pub fn create_share(name: &str, dir: &Path) -> Result<String, String> {
    if !valid_share_name(name) {
        return Err(format!("Invalid share name '{name}'"));
    }
    let spec = format!("{name}={}", dir.display());
    run_net(&["share", &spec, "/GRANT:Everyone,READ"])
}

/// Remove a share created by TwinDesk (refuses system shares ending in `$`). Needs elevation.
pub fn remove_share(name: &str) -> Result<String, String> {
    if !valid_share_name(name) || name.ends_with('$') {
        return Err(format!("Refusing to remove share '{name}'"));
    }
    run_net(&["share", name, "/DELETE"])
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

    #[test]
    fn parses_net_share_output_and_keeps_folder_shares_only() {
        let nl = "\r\n";
        let bs = "\\";
        let rows = [
            "",
            "Share name   Resource                        Remark",
            "",
            "-------------------------------------------------------------------------------",
            &format!("ADMIN$       C:{bs}Windows                      Remote Admin"),
            &format!("C$           C:{bs}                             Default share"),
            "IPC$         Remote IPC",
            &format!("TwinDeskReceived C:{bs}Users{bs}me{bs}AppData{bs}Roaming{bs}TwinDeskNative{bs}default{bs}received"),
            "The command completed successfully.",
            "",
        ];
        let text = rows.join(nl);
        let got = parse_share_list(&text);
        let names: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, vec!["ADMIN$", "C$", "TwinDeskReceived"]);
        assert!(got.iter().any(|(n, p)| n == "TwinDeskReceived" && p.ends_with("received")));
        assert!(!got.iter().any(|(n, _)| n == "IPC$"));
        assert!(parse_share_list("").is_empty());
        assert!(parse_share_list("There are no entries in the list.\r\n").is_empty());
    }

    #[test]
    fn refuses_system_and_invalid_share_removal() {
        assert!(remove_share("ADMIN$").is_err());
        assert!(remove_share("C$").is_err());
        assert!(remove_share("bad name").is_err());
        assert!(create_share("bad name", Path::new("C:/tmp")).is_err());
    }
}
