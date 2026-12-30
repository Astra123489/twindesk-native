// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Messages page: hand a text to the phone's SMS app over ADB, read the phone's messages as
// conversations and reply from here.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

/// One SMS message read from the phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SmsMsg {
    pub address: String,
    pub body: String,
    pub date_ms: i64,
    /// True for messages sent from the phone (type 2), false for the inbox (type 1).
    pub outgoing: bool,
}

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

/// Parse one `content query --uri content://sms --projection address:body:date:type` row.
/// The body may contain commas, so the `date`/`type` fields are read from the last `, date=` on.
pub(crate) fn parse_sms_row(line: &str) -> Option<SmsMsg> {
    let line = line.trim();
    if !line.starts_with("Row:") {
        return None;
    }
    let a = line.find("address=")?;
    let rest = &line[a + "address=".len()..];
    let (addr, after) = rest.split_once(", body=")?;
    let idx = after.rfind(", date=")?;
    let body = &after[..idx];
    let tail = &after[idx + 2..];
    let mut date_ms = 0i64;
    let mut outgoing = false;
    for part in tail.split(", ") {
        if let Some((k, v)) = part.split_once('=') {
            match k.trim() {
                "date" => date_ms = v.trim().parse().unwrap_or(0),
                "type" => outgoing = v.trim() == "2",
                _ => {}
            }
        }
    }
    Some(SmsMsg { address: addr.trim().to_string(), body: body.replace("\\n", "\n").trim().to_string(), date_ms, outgoing })
}

/// The `content query` command that reads recent SMS, newest first. Android 14's `content query`
/// has no `--limit` option (it prints its usage text instead), so the 200-row cap is applied when parsing.
pub(crate) const SMS_QUERY_CMD: &str = "content query --uri content://sms --projection address:body:date:type --sort \"date DESC\"";

/// Parse a whole `content query` output into messages (newest first, at most 200 rows).
pub(crate) fn parse_sms_messages(text: &str) -> Vec<SmsMsg> {
    text.lines().filter_map(parse_sms_row).take(200).collect()
}

/// True when `content query` succeeded but the provider had no rows.
pub(crate) fn content_no_rows(text: &str) -> bool {
    text.to_lowercase().contains("no result found")
}

/// True when `content query` printed its usage text instead of running (e.g. an option this Android version does not support).
pub(crate) fn content_usage_error(text: &str) -> bool {
    text.trim_start().starts_with("usage: adb shell content")
}

/// Group messages into conversations, newest first: (address, count, last body, last date).
pub(crate) fn threads(msgs: &[SmsMsg]) -> Vec<(String, usize, String, i64)> {
    let mut map: std::collections::HashMap<String, (usize, String, i64)> = std::collections::HashMap::new();
    for m in msgs {
        let key = if m.address.trim().is_empty() { "—".to_string() } else { m.address.clone() };
        let e = map.entry(key).or_insert((0, String::new(), i64::MIN));
        e.0 += 1;
        if m.date_ms >= e.2 {
            e.2 = m.date_ms;
            e.1 = m.body.clone();
        }
    }
    let mut out: Vec<(String, usize, String, i64)> = map.into_iter().map(|(a, (c, b, d))| (a, c, b, d)).collect();
    out.sort_by(|a, b| b.3.cmp(&a.3));
    out
}

/// True when `content query` output is an error/permission message rather than rows.
pub(crate) fn sms_output_denied(text: &str) -> bool {
    let low = text.to_lowercase();
    low.contains("permission denial") || low.contains("securityexception") || low.contains("error while accessing") || low.contains("requires ")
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
        let mut open_thread: Option<String> = None;
        let mut close_thread = false;
        let mut reply = false;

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
            if let Some(addr) = self.msg_thread.clone() {
                // Conversation view: messages of one number, oldest at the top, reply box below.
                ui.horizontal_wrapped(|ui| {
                    if theme::small_button(ui, &p, "←").on_hover_text(tr("ui.msg.inbox_title")).clicked() { close_thread = true; }
                    ui.label(RichText::new(addr.clone()).size(13.0).color(p.accent).strong().monospace());
                });
                ui.add_space(4.0);
                let mut msgs: Vec<&SmsMsg> = self.msg_msgs.iter().filter(|m| m.address == addr).collect();
                msgs.sort_by_key(|m| m.date_ms);
                if msgs.is_empty() {
                    ui.label(RichText::new(tr("ui.msg.empty")).size(13.0).color(p.muted));
                }
                for m in msgs {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if m.outgoing { "→" } else { "←" }).size(12.0).color(if m.outgoing { p.good } else { p.accent }));
                        ui.add(egui::Label::new(RichText::new(m.body.clone()).size(12.5).color(p.text)).wrap());
                    });
                    ui.add_space(2.0);
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.msg_text).hint_text(tr("ui.msg.text_hint")).desired_width(260.0).margin(egui::Margin::symmetric(8, 6)));
                    if theme::button(ui, &p, tr("ui.msg.send_btn"), true, false).clicked() { reply = true; }
                });
            } else {
                // Conversation list: one row per number with the newest message as preview.
                let list = threads(&self.msg_msgs);
                if list.is_empty() {
                    ui.label(RichText::new(tr("ui.msg.empty")).size(13.0).color(p.muted));
                }
                for (addr, count, last, _) in &list {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(addr.clone()).size(12.5).color(p.accent).strong().monospace());
                        theme::badge(ui, &p, &count.to_string(), p.faint);
                        ui.add(egui::Label::new(RichText::new(last.clone()).size(12.0).color(p.muted)).truncate());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::small_button(ui, &p, tr("ui.files.open")).clicked() { open_thread = Some(addr.clone()); }
                        });
                    });
                    ui.add_space(2.0);
                }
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
        if close_thread { self.msg_thread = None; }
        if let Some(a) = open_thread { self.msg_thread = Some(a); }
        if send {
            // With the Android companion app connected, SMS goes through the phone hub directly.
            let hub_on = self.hub.as_ref().map(|h| { let s = h.status(); s.enabled && s.connected }).unwrap_or(false);
            if hub_on {
                let number = self.msg_number.trim().to_string();
                if !valid_sms_number(&number) {
                    self.msg_msg = Some((false, tr("ui.msg.no_number").to_string()));
                } else {
                    let text = self.msg_text.trim().to_string();
                    match self.hub.as_ref().map(|h| h.send_sms(&number, &text)) {
                        Some(Ok(_)) => {
                            self.msg_msgs.push(SmsMsg { address: number.clone(), body: text.clone(), date_ms: crate::model::now_ms(), outgoing: true });
                            self.msg_msg = Some((true, tr("ui.msg.sent").to_string()));
                            self.msg_text.clear();
                            send = false;
                        }
                        Some(Err(e)) => self.msg_msg = Some((false, e)),
                        None => {}
                    }
                }
            }
        }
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
                            self.data.push_activity_key("phone", "ui.act.sms_open", &[&number]);
                            self.save();
                            self.msg_text.clear();
                        }
                        Err(e) => self.msg_msg = Some((false, e)),
                    }
                }
            }
            if reply {
                if let Some(addr) = self.msg_thread.clone() {
                    if !valid_sms_number(&addr) {
                        self.msg_msg = Some((false, tr("ui.msg.no_number").to_string()));
                    } else {
                        let cmd = send_sms_command(&addr, &self.msg_text);
                        match adb::shell(pb, serial, &cmd) {
                            Ok(_) => {
                                self.msg_msgs.push(SmsMsg { address: addr.clone(), body: self.msg_text.trim().to_string(), date_ms: crate::model::now_ms(), outgoing: true });
                                self.msg_msg = Some((true, tr("ui.msg.sent").to_string()));
                                self.data.push_activity_key("phone", "ui.act.sms_open", &[&addr]);
                                self.save();
                                self.msg_text.clear();
                            }
                            Err(e) => self.msg_msg = Some((false, e)),
                        }
                    }
                }
            }
            if load {
                match adb::shell(pb, serial, SMS_QUERY_CMD) {
                    Ok(text) => {
                        if sms_output_denied(&text) {
                            self.msg_msgs.clear();
                            self.msg_msg = Some((false, tr("ui.msg.denied").to_string()));
                        } else if content_usage_error(&text) {
                            self.msg_msgs.clear();
                            self.msg_msg = Some((false, text.lines().next().unwrap_or("content query failed").to_string()));
                        } else {
                            let rows = parse_sms_messages(&text);
                            let n = rows.len();
                            self.msg_msgs = rows;
                            self.msg_msg = if n == 0 { Some((false, tr("ui.msg.none").to_string())) } else { Some((true, tr("ui.msg.loaded").replace("{}", &n.to_string()))) };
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
    fn sms_numbers_commands_and_rows_parse() {
        assert!(valid_sms_number("+1 (555) 010-9999"));
        assert!(!valid_sms_number("abc"));
        assert!(!valid_sms_number("12"));
        assert!(!valid_sms_number("123; rm -rf /"));
        let cmd = send_sms_command("+1555 010-9999", "Hi there, it's me");
        assert!(cmd.starts_with("am start -a android.intent.action.SENDTO -d sms:'+15550109999'"));
        assert!(cmd.contains("--es sms_body 'Hi there, it'\\''s me'"));
        let cmd2 = send_sms_command("123456", "");
        assert!(!cmd2.contains("sms_body"));
        let text = "Row: 0 address=+15550100, body=Hello there, date=1700000000000, type=1\nRow: 1 address=Bob, body=See you at 5, and 6, date=1700000005000, type=2\nRow: 2 address=+15550100, body=Reply here, date=1700000009000, type=2\nnoise\n";
        let msgs = parse_sms_messages(text);
        assert_eq!(msgs.len(), 3);
        assert_eq!(msgs[0], SmsMsg { address: "+15550100".into(), body: "Hello there".into(), date_ms: 1700000000000, outgoing: false });
        // Commas inside the body are kept; the date/type suffix is read from the end.
        assert_eq!(msgs[1].body, "See you at 5, and 6");
        assert_eq!(msgs[1].date_ms, 1700000005000);
        assert!(msgs[1].outgoing);
        assert!(msgs[2].outgoing);
        assert!(sms_output_denied("Error while accessing provider:sms"));
        assert!(sms_output_denied("Permission Denial: reading sms requires android.permission.READ_SMS"));
        assert!(!sms_output_denied("Row: 0 address=Bob, body=Hi"));
        // "No result found." means the query worked and the inbox is empty; a usage text means the command was rejected.
        assert!(!sms_output_denied("No result found."));
        assert!(content_no_rows("No result found."));
        assert!(!content_no_rows("Row: 0 address=Bob, body=Hi"));
        assert!(content_usage_error("usage: adb shell content [subcommand] [options]\n"));
        assert!(!content_usage_error("Row: 0 address=Bob, body=Hi"));
        // Android 14 rejects --limit on content query, so the command must not use it.
        assert!(SMS_QUERY_CMD.contains("--sort \"date DESC\"") && !SMS_QUERY_CMD.contains("--limit"));
    }

    #[test]
    fn threads_group_by_address_newest_first() {
        let m = |addr: &str, body: &str, date: i64, out: bool| SmsMsg { address: addr.into(), body: body.into(), date_ms: date, outgoing: out };
        let msgs = vec![
            m("Alice", "old", 100, false),
            m("Bob", "hi", 200, false),
            m("Alice", "newest", 300, true),
            m("Alice", "mid", 150, false),
            m("", "anon", 50, false),
        ];
        let th = threads(&msgs);
        assert_eq!(th.len(), 3);
        assert_eq!(th[0].0, "Alice");
        assert_eq!(th[0].1, 3);
        assert_eq!(th[0].2, "newest");
        assert_eq!(th[1].0, "Bob");
        assert_eq!(th[2].0, "—");
        assert!(threads(&[]).is_empty());
    }
}
