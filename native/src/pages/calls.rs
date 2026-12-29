// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Calls page: read the phone's call log over ADB and open the phone's dialer with a number prefilled.
use crate::app::TwinDeskApp;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

/// One row of the phone call log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CallEntry {
    pub number: String,
    pub name: String,
    pub duration: u32,
    pub kind: u32,
}

impl CallEntry {
    /// Direction glyph: ↙ incoming, ↗ outgoing, ✖ missed/rejected, • other.
    pub fn glyph(&self) -> &'static str {
        match self.kind {
            1 => "↙",
            2 => "↗",
            3 | 5 | 6 => "✖",
            _ => "•",
        }
    }
    pub fn label(&self) -> String {
        let who = if self.name.trim().is_empty() || self.name == self.number { self.number.clone() } else { format!("{} · {}", self.name.trim(), self.number) };
        if self.duration > 0 { format!("{who}  ({}s)", self.duration) } else { who }
    }
}

/// Parse `content query --uri content://call_log/calls --projection number:name:duration:date:type` rows.
pub(crate) fn parse_call_log(text: &str) -> Vec<CallEntry> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("Row:") {
            continue;
        }
        let Some(a) = line.find("number=") else { continue };
        let rest = &line[a + "number=".len()..];
        let Some((number, after)) = rest.split_once(", name=") else { continue };
        let (name, after) = after.split_once(", duration=").unwrap_or((after, "0, type=1"));
        let mut dur = 0u32;
        let mut kind = 1u32;
        for (i, part) in after.split(", ").enumerate() {
            if let Some((k, v)) = part.split_once('=') {
                if k.trim() == "duration" { dur = v.trim().parse().unwrap_or(0); }
                if k.trim() == "type" { kind = v.trim().parse().unwrap_or(1); }
            } else if i == 0 {
                dur = part.trim().parse().unwrap_or(0);
            }
        }
        out.push(CallEntry { number: number.trim().to_string(), name: name.trim().to_string(), duration: dur, kind });
    }
    out
}

/// Shell command that opens the phone's dialer with the number filled in.
pub(crate) fn dial_command(number: &str) -> String {
    let uri: String = number.chars().filter(|c| c.is_ascii_digit() || matches!(c, '+' | '*' | '#')).collect();
    format!("am start -a android.intent.action.DIAL -d {}", adb::shell_quote(&format!("tel:{uri}")))
}

/// True when the call-log query output is an error/permission message rather than rows.
pub(crate) fn call_log_denied(text: &str) -> bool {
    let low = text.to_lowercase();
    low.contains("permission denial") || low.contains("securityexception") || low.contains("error while accessing") || low.contains("requires ")
}

/// The `content query` command that reads the phone's call log, newest first.
pub(crate) const CALL_LOG_QUERY_CMD: &str = "content query --uri content://call_log/calls --projection number:name:duration:date:type --sort \"date DESC\"";

impl TwinDeskApp {
    pub(crate) fn page_calls(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let mut load = false;
        let mut dial = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.calls.title"), Some(tr("ui.calls.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.calls.badge"), if ready { p.good } else { p.faint });
                });
            });
        });
        ui.add_space(12.0);

        if selected.is_none() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.pfiles.no_device")).size(13.0).color(p.muted));
                if theme::button(ui, &p, tr("ui.pfiles.go_phone"), true, false).clicked() { self.page = crate::pages::Page::Phone; }
            });
        } else {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        theme::section_title(ui, &p, tr("ui.calls.log_title"), Some(tr("ui.calls.log_sub")));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if theme::button(ui, &p, tr("ui.calls.load"), false, false).clicked() { load = true; }
                    });
                });
                ui.add_space(6.0);
                if self.calls_log.is_empty() {
                    ui.label(RichText::new(tr("ui.calls.empty")).size(13.0).color(p.muted));
                }
                for c in &self.calls_log {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(c.glyph()).size(12.0).color(match c.kind { 3 | 5 | 6 => p.bad, 2 => p.good, _ => p.accent }));
                        ui.add(egui::Label::new(RichText::new(c.label()).size(12.5).color(p.text)).truncate());
                    });
                    ui.add_space(2.0);
                }
            });
            ui.add_space(12.0);

            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.calls.dial_title"), None);
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.msg_number).hint_text(tr("ui.msg.number_hint")).desired_width(180.0).margin(egui::Margin::symmetric(8, 6)));
                    if theme::button(ui, &p, tr("ui.calls.dial_btn"), true, false).clicked() { dial = true; }
                });
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(tr("ui.calls.dial_hint")).size(11.5).color(p.faint)).wrap());
                if let Some((ok, msg)) = &self.calls_msg {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                }
            });
        }
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
            for key in ["ui.calls.notyet_1", "ui.calls.notyet_2", "ui.calls.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if load {
                match adb::shell(pb, serial, CALL_LOG_QUERY_CMD) {
                    Ok(text) => {
                        if call_log_denied(&text) {
                            self.calls_log.clear();
                            self.calls_msg = Some((false, tr("ui.calls.denied").to_string()));
                        } else if crate::pages::messages::content_usage_error(&text) {
                            self.calls_log.clear();
                            self.calls_msg = Some((false, text.lines().next().unwrap_or("content query failed").to_string()));
                        } else {
                            let rows = parse_call_log(&text);
                            let n = rows.len();
                            self.calls_log = rows;
                            self.calls_msg = if n == 0 { Some((false, tr("ui.calls.none").to_string())) } else { Some((true, tr("ui.calls.loaded").replace("{}", &n.to_string()))) };
                        }
                    }
                    Err(e) => {
                        let low = e.to_lowercase();
                        let msg = if low.contains("permission") || low.contains("security") || low.contains("denial") { tr("ui.calls.denied").to_string() } else { e };
                        self.calls_msg = Some((false, msg));
                    }
                }
            }
            if dial {
                let number = self.msg_number.trim().to_string();
                if !crate::pages::messages::valid_sms_number(&number) {
                    self.calls_msg = Some((false, tr("ui.msg.no_number").to_string()));
                } else {
                    match adb::shell(pb, serial, &dial_command(&number)) {
                        Ok(_) => {
                            self.calls_msg = Some((true, tr("ui.calls.dialed").to_string()));
                            self.data.push_activity("phone", format!("Opened the phone's dialer for {number}"));
                            self.save();
                        }
                        Err(e) => self.calls_msg = Some((false, e)),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_log_rows_and_dial_command_parse() {
        let text = "Row: 0 number=+15550100, name=Mom, duration=42, date=1700000000000, type=1\nRow: 1 number=+15550199, name=, duration=0, date=1700000001000, type=3\nRow: 2 number=12345, name=Bob, duration=7, date=1700000002000, type=2\nnoise\n";
        let rows = parse_call_log(text);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].name, "Mom");
        assert_eq!(rows[0].duration, 42);
        assert_eq!(rows[0].kind, 1);
        assert_eq!(rows[0].glyph(), "↙");
        assert_eq!(rows[0].label(), "Mom · +15550100  (42s)");
        assert_eq!(rows[1].label(), "+15550199");
        assert_eq!(rows[1].glyph(), "✖");
        assert_eq!(rows[2].glyph(), "↗");
        assert_eq!(dial_command("+1 555-0100"), "am start -a android.intent.action.DIAL -d 'tel:+15550100'");
        assert_eq!(dial_command("12; rm -rf /"), "am start -a android.intent.action.DIAL -d 'tel:12'");
        assert!(call_log_denied("Permission Denial: reading call_log requires android.permission.READ_CALL_LOG"));
        assert!(!call_log_denied("Row: 0 number=1, name=, duration=0, date=1, type=1"));
        // An empty call log ("No result found.") is not a permission problem.
        assert!(!call_log_denied("No result found."));
        assert!(CALL_LOG_QUERY_CMD.contains("--sort \"date DESC\"") && !CALL_LOG_QUERY_CMD.contains("--limit"));
    }
}
