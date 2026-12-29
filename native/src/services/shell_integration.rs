// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Windows shell integration helpers: "Send with TwinDesk" Explorer context menu + firewall rule commands.
use std::path::Path;
use std::process::Command;

/// Registry keys used for the per-user Explorer context menu (no admin rights needed: HKCU only).
pub const MENU_FILES_KEY: &str = r"HKCU\Software\Classes\*\shell\TwinDeskSend";
pub const MENU_DIRS_KEY: &str = r"HKCU\Software\Classes\Directory\shell\TwinDeskSend";

/// Build the `reg.exe` argument lists that install or remove the Explorer context menu for the current user.
/// Every command targets HKCU only; nothing is executed here so the result is safe to test.
pub fn explorer_menu_commands(exe: &Path, enable: bool) -> Vec<Vec<String>> {
    let exe_s = exe.to_string_lossy().to_string();
    let mut cmds = Vec::new();
    for key in [MENU_FILES_KEY, MENU_DIRS_KEY] {
        let cmd_key = format!("{key}\\command");
        if enable {
            cmds.push(vec!["add".into(), key.into(), "/ve".into(), "/d".into(), "Send with TwinDesk".into(), "/f".into()]);
            cmds.push(vec!["add".into(), key.into(), "/v".into(), "Icon".into(), "/d".into(), exe_s.clone(), "/f".into()]);
            cmds.push(vec!["add".into(), cmd_key, "/ve".into(), "/d".into(), format!("\"{exe_s}\" --send \"%1\""), "/f".into()]);
        } else {
            cmds.push(vec!["delete".into(), key.into(), "/f".into()]);
        }
    }
    cmds
}

/// Run the generated reg.exe commands. Returns Err with the first failure message.
pub fn set_explorer_menu(exe: &Path, enable: bool) -> Result<(), String> {
    for args in explorer_menu_commands(exe, enable) {
        let out = Command::new("reg").args(&args).output().map_err(|e| format!("reg could not run: {e}"))?;
        if !out.status.success() {
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
            return Err(if text.is_empty() { "reg failed".into() } else { text });
        }
    }
    Ok(())
}

/// True when the per-user context menu entry exists (checks the file entry key).
pub fn is_explorer_menu_installed() -> bool {
    Command::new("reg").args(["query", MENU_FILES_KEY]).output().map(|o| o.status.success()).unwrap_or(false)
}

/// `netsh advfirewall` commands that allow TwinDesk discovery (UDP), peer sessions (TCP) and the optional tdv2 UDP lane.
/// These need an elevated prompt, so TwinDesk only shows/copies them.
pub fn firewall_commands(discovery_udp: u16, tcp_port: u16, udp_lane: u16) -> Vec<String> {
    vec![
        format!("netsh advfirewall firewall add rule name=\"TwinDesk Discovery\" dir=in action=allow protocol=UDP localport={discovery_udp}"),
        format!("netsh advfirewall firewall add rule name=\"TwinDesk Peers\" dir=in action=allow protocol=TCP localport={tcp_port}"),
        format!("netsh advfirewall firewall add rule name=\"TwinDesk UDP lane\" dir=in action=allow protocol=UDP localport={udp_lane}"),
    ]
}

/// Commands that remove the three TwinDesk firewall rules again.
pub fn firewall_remove_commands() -> Vec<String> {
    vec![
        "netsh advfirewall firewall delete rule name=\"TwinDesk Discovery\"".to_string(),
        "netsh advfirewall firewall delete rule name=\"TwinDesk Peers\"".to_string(),
        "netsh advfirewall firewall delete rule name=\"TwinDesk UDP lane\"".to_string(),
    ]
}

/// One copyable script (for an elevated prompt) that adds all three rules.
pub fn firewall_script(discovery_udp: u16, tcp_port: u16, udp_lane: u16) -> String {
    let mut lines = vec!["rem Run in an elevated Command Prompt (Administrator)".to_string()];
    lines.extend(firewall_commands(discovery_udp, tcp_port, udp_lane));
    lines.join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_menu_commands_use_hkcu_and_quote_paths() {
        let exe = Path::new(r"C:\Program Files\TwinDesk Native\twindesk-native.exe");
        let on = explorer_menu_commands(exe, true);
        assert_eq!(on.len(), 6);
        assert!(on.iter().all(|a| a[0] == "add"));
        assert!(on[0].contains(&MENU_FILES_KEY.to_string()));
        assert_eq!(on[0][on[0].len() - 1], "/f");
        assert!(on[2][1].ends_with("\\command"));
        let cmd_line = &on[2][on[2].len() - 2];
        assert!(cmd_line.starts_with("\"C:\\Program Files\\TwinDesk Native\\twindesk-native.exe\" --send \"%1\""));
        assert!(on[3].contains(&MENU_DIRS_KEY.to_string()));
        let off = explorer_menu_commands(exe, false);
        assert_eq!(off.len(), 2);
        assert!(off.iter().all(|a| a[0] == "delete" && a.last().unwrap() == "/f"));
        assert!(off.iter().all(|a| a[1].starts_with("HKCU\\")));
    }

    #[test]
    fn firewall_commands_cover_discovery_tcp_and_udp_lane() {
        let cmds = firewall_commands(47800, 47810, 47802);
        assert_eq!(cmds.len(), 3);
        assert!(cmds[0].contains("localport=47800") && cmds[0].contains("protocol=UDP") && cmds[0].contains("TwinDesk Discovery"));
        assert!(cmds[1].contains("localport=47810") && cmds[1].contains("protocol=TCP") && cmds[1].contains("TwinDesk Peers"));
        assert!(cmds[2].contains("localport=47802") && cmds[2].contains("TwinDesk UDP lane"));
        assert_eq!(firewall_remove_commands().len(), 3);
        assert!(firewall_remove_commands()[1].contains("delete rule name=\"TwinDesk Peers\""));
        let script = firewall_script(47800, 47810, 47802);
        assert!(script.contains("rem Run in an elevated Command Prompt"));
        assert_eq!(script.matches("netsh advfirewall firewall add rule").count(), 3);
    }
}
