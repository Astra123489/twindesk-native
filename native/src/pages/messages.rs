// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Messages page: hand a text to the phone's SMS app over ADB and read the inbox when Android allows it.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

/// A phone number that is safe to put into an `sms:` URI: digits, optional leading +, and common separators.
pub(crate) fn valid_sms_number(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.len() > 32 {
        return false;
    }
    let digits = t.chars().filter(|c| c.is_ascii_digit()).count();
    digits >= 3 && t.chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')' | '*' | '#'))
}

/// Build the `am start` shell command that opens the phone's messaging app with number and text prefilled.
pub(crate) fn send_sms_command(number: &str, text: &str) -> String {
    let uri_num: String = number.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    let body = text.trim();
    if body.is_empty() {
        format!("am start -a android.intent.action.SENDTO -d sms:{}", adb::shell_quote(&uri_num))
    } else {
        format!("am start -a android.intent.action.SENDTO -d sms:{} --es sms_body {}", adb::shell_quote(&uri_num), adb::shell_quote(body))
    }
}

/// Parse `content query --uri content://sms/inbox --projection address:body` rows into (address, body).
pub(crate) fn parse_sms_inbox(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("Row:") {
            continue;
        }
        let Some(a) = line.find("address=") else { continue };
        let rest = &line[a + "address=".len()..];
        let Some((addr, after)) = rest.split_once(", body=") else { continue };
        let addr = addr.trim().to_string();
        let body = after.replace("\\n", "\n").trim().to_string();
        if !addr.is_empty() || !body.is_empty() {
            out.push((addr, body));
        }
    }
    out
}

/// True when `content query` output is an error/permission message rather than rows.
pub(crate) fn sms_output_denied(text: &str) -> bool {
    let low = text.to_lowercase();
    low.contains("permission denial") || low.contains("securityexception") || low.contains("error while accessing") || low.contains("requires ") || low.contains("no result found")
}

impl TwinDeskApp {
    pub(crate) fn page_messages(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let mut send = false;
        let mut load = false;
        let mut goto_drop = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.msg.title"), None);
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.msg.badge"), if ready { p.good } else { p.faint });
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr("ui.msg.drop_note")).size(12.0).color(p.muted));
                if theme::button(ui, &p, tr("ui.drop.title"), false, false).clicked() { goto_drop = true; }
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.msg.send_title"), None);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.msg_number).hint_text(tr("ui.msg.number_hint")).desired_width(180.0).margin(egui::Margin::symmetric(8, 6)));
            });
            ui.add_space(4.0);
            ui.add(egui::TextEdit::multiline(&mut self.msg_text).hint_text(tr("ui.msg.text_hint")).desired_rows(3).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 6)));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.msg.send_btn"), true, false).clicked() { send = true; }
            });
            ui.add_space(3.0);
            ui.add(egui::Label::new(RichText::new(tr("ui.msg.send_hint")).size(11.5).color(p.faint)).wrap());
            if let Some((ok, msg)) = &self.msg_msg {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.msg.inbox_title"), Some(tr("ui.msg.inbox_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, tr("ui.msg.load"), false, false).clicked() { load = true; }
                });
            });
            ui.add_space(6.0);
            if self.msg_inbox.is_empty() {
                ui.label(RichText::new(tr("ui.msg.empty")).size(13.0).color(p.muted));
            }
            for (addr, body) in &self.msg_inbox {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if addr.is_empty() { "—" } else { addr.as_str() }).size(12.0).color(p.accent).strong().monospace());
                });
                ui.add(egui::Label::new(RichText::new(body.clone()).size(12.5).color(p.text)).wrap());
                ui.add_space(4.0);
                theme::hline(ui, &p);
                ui.add_space(4.0);
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.msg.notyet_title"), None);
            for key in ["ui.msg.notyet_1", "ui.msg.notyet_2", "ui.msg.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if goto_drop { self.page = Page::Drop; }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if send {
                let number = self.msg_number.trim().to_string();
                if !valid_sms_number(&number) {
                    self.msg_msg = Some((false, tr("ui.msg.no_number").to_string()));
                } else {
                    let cmd = send_sms_command(&number, &self.msg_text);
                    match adb::shell(pb, serial, &cmd) {
                        Ok(_) => {
                            self.msg_msg = Some((true, tr("ui.msg.sent").to_string()));
                            self.data.push_activity("phone", format!("Opened the phone's messaging app for {number}"));
                            self.save();
                            self.msg_text.clear();
                        }
                        Err(e) => self.msg_msg = Some((false, e)),
                    }
                }
            }
            if load {
                let cmd = "content query --uri content://sms/inbox --projection address:body --sort \"date DESC\"";
                match adb::shell(pb, serial, cmd) {
                    Ok(text) => {
                        if sms_output_denied(&text) {
                            self.msg_inbox.clear();
                            self.msg_msg = Some((false, tr("ui.msg.denied").to_string()));
                        } else {
                            let rows = parse_sms_inbox(&text);
                            let n = rows.len();
                            self.msg_inbox = rows;
                            self.msg_msg = if n == 0 { Some((false, tr("ui.msg.denied").to_string())) } else { Some((true, format!("{n} SMS"))) };
                        }
                    }
                    Err(e) => {
                        let low = e.to_lowercase();
                        let msg = if low.contains("permission") || low.contains("security") || low.contains("denial") { tr("ui.msg.denied").to_string() } else { e };
                        self.msg_msg = Some((false, msg));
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
    fn sms_numbers_commands_and_inbox_parse() {
        assert!(valid_sms_number("+1 (555) 010-9999"));
        assert!(!valid_sms_number("abc"));
        assert!(!valid_sms_number("12"));
        assert!(!valid_sms_number("123; rm -rf /"));
        let cmd = send_sms_command("+1555 010-9999", "Hi there, it's me");
        assert!(cmd.starts_with("am start -a android.intent.action.SENDTO -d sms:'+15550109999'"));
        assert!(cmd.contains("--es sms_body 'Hi there, it'\\''s me'"));
        let cmd2 = send_sms_command("123456", "");
        assert!(!cmd2.contains("sms_body"));
        let inbox = "Row: 0 address=+15550100, body=Hello there\nRow: 1 address=Bob, body=See you at 5\nnoise\n";
        let rows = parse_sms_inbox(inbox);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ("+15550100".to_string(), "Hello there".to_string()));
        assert_eq!(rows[1], ("Bob".to_string(), "See you at 5".to_string()));
        assert!(sms_output_denied("Error while accessing provider:sms"));
        assert!(sms_output_denied("Permission Denial: reading sms requires android.permission.READ_SMS"));
        assert!(!sms_output_denied("Row: 0 address=Bob, body=Hi"));
    }
}
