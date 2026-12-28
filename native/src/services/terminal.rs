// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Shell runner: local commands and (from the peer protocol) remote commands sent by a paired computer.
// Upstream's Terminal uses a passwordless SSH shell; the native v0.2 remote mode rides the peer session.
use crate::events::AppEvent;
use std::process::Command;
use std::sync::mpsc::Sender;
use std::thread;

pub fn run_blocking(command: &str) -> (String, i32) {
    #[cfg(windows)]
    let out = Command::new("cmd").args(["/C", command]).output();
    #[cfg(not(windows))]
    let out = Command::new("sh").args(["-c", command]).output();
    match out {
        Ok(o) => {
            let mut s = String::from_utf8_lossy(&o.stdout).to_string();
            let err = String::from_utf8_lossy(&o.stderr);
            if !err.trim().is_empty() {
                if !s.is_empty() && !s.ends_with('\n') {
                    s.push('\n');
                }
                s.push_str(&err);
            }
            if s.len() > 200_000 {
                let start = s.len() - 200_000;
                let start = (start..s.len()).find(|i| s.is_char_boundary(*i)).unwrap_or(start);
                s = format!("… (output truncated)\n{}", &s[start..]);
            }
            (s, o.status.code().unwrap_or(-1))
        }
        Err(e) => (format!("Failed to start shell: {e}"), -1),
    }
}

pub fn run_async(command: String, events: Sender<AppEvent>, ctx: egui::Context) {
    thread::spawn(move || {
        let (output, code) = run_blocking(&command);
        let _ = events.send(AppEvent::TerminalDone { command, output, code, remote: false, ssh: false });
        ctx.request_repaint();
    });
}

/// Arguments for the system OpenSSH client: non-interactive, 6 s connect timeout, accept new host keys.
pub fn ssh_args(host: &str, port: u16, user: &str, command: &str) -> Vec<String> {
    let mut args = vec![
        "-o".to_string(), "BatchMode=yes".to_string(),
        "-o".to_string(), "ConnectTimeout=6".to_string(),
        "-o".to_string(), "StrictHostKeyChecking=accept-new".to_string(),
        "-p".to_string(), port.to_string(),
    ];
    if !user.trim().is_empty() {
        args.push("-l".to_string());
        args.push(user.trim().to_string());
    }
    args.push(host.trim().to_string());
    args.push(command.to_string());
    args
}

/// Run a command over SSH using the system OpenSSH client (key/agent auth; no password prompt).
pub fn run_ssh_async(host: String, port: u16, user: String, command: String, events: Sender<AppEvent>, ctx: egui::Context) {
    thread::spawn(move || {
        let args = ssh_args(&host, port, &user, &command);
        let out = Command::new("ssh").args(&args).output();
        let (output, code) = match out {
            Ok(o) => {
                let mut s = String::from_utf8_lossy(&o.stdout).to_string();
                let err = String::from_utf8_lossy(&o.stderr);
                if !err.trim().is_empty() {
                    if !s.is_empty() && !s.ends_with('\n') { s.push('\n'); }
                    s.push_str(&err);
                }
                if s.len() > 200_000 {
                    let start = s.len() - 200_000;
                    let start = (start..s.len()).find(|i| s.is_char_boundary(*i)).unwrap_or(start);
                    s = format!("… (output truncated)\n{}", &s[start..]);
                }
                (s, o.status.code().unwrap_or(-1))
            }
            Err(e) => (format!("Could not start the system ssh client: {e}. Install OpenSSH Client (Windows optional feature) and make sure ssh is on PATH."), -1),
        };
        let _ = events.send(AppEvent::TerminalDone { command, output, code, remote: true, ssh: true });
        ctx.request_repaint();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssh_arguments_are_non_interactive_and_safe() {
        let a = ssh_args("192.168.1.50", 2222, "alice", "hostname");
        assert!(a.windows(2).any(|w| w == ["-o", "BatchMode=yes"]));
        assert!(a.windows(2).any(|w| w == ["-o", "ConnectTimeout=6"]));
        assert!(a.windows(2).any(|w| w == ["-o", "StrictHostKeyChecking=accept-new"]));
        assert!(a.windows(2).any(|w| w == ["-p", "2222"]));
        assert!(a.windows(2).any(|w| w == ["-l", "alice"]));
        assert_eq!(a.last().unwrap(), "hostname");
        assert_eq!(a[a.len() - 2], "192.168.1.50");
        let b = ssh_args("host", 22, "  ", "echo hi");
        assert!(!b.iter().any(|x| x == "-l"));
    }
}
