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
        let _ = events.send(AppEvent::TerminalDone { command, output, code, remote: false });
        ctx.request_repaint();
    });
}
