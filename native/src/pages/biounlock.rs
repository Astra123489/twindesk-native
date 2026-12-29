// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Phone unlock page: wake the phone, send the unlock swipe and type a PIN over ADB.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

/// Keep only digits from a typed PIN/password field.
pub(crate) fn clean_pin(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).take(32).collect()
}

/// Build the two shell commands that type a PIN and press Enter.
pub(crate) fn pin_commands(pin: &str) -> Vec<String> {
    let p = clean_pin(pin);
    if p.is_empty() {
        return Vec::new();
    }
    vec![format!("input text {}", adb::shell_quote(&p)), "input keyevent 66".to_string()]
}

impl TwinDeskApp {
    pub(crate) fn page_biounlock(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let mut wake = false;
        let mut send_pin = false;
        let mut goto_phone = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.unlock.title"), Some(tr("ui.unlock.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.unlock.badge"), if ready { p.good } else { p.faint });
                });
            });
        });
        ui.add_space(12.0);

        if selected.is_none() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.pfiles.no_device")).size(13.0).color(p.muted));
                if theme::button(ui, &p, tr("ui.pfiles.go_phone"), true, false).clicked() { goto_phone = true; }
            });
        } else {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.phone.unlock"), true, false).clicked() { wake = true; }
                });
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(tr("ui.phone.unlock_hint")).size(11.5).color(p.faint)).wrap());
            });
            ui.add_space(12.0);

            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.unlock.pin_title"), None);
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.unlock_pin).hint_text(tr("ui.unlock.pin_hint")).password(true).desired_width(160.0).margin(egui::Margin::symmetric(8, 6)));
                    if theme::button(ui, &p, tr("ui.unlock.pin_btn"), false, false).clicked() { send_pin = true; }
                });
                if let Some((ok, msg)) = &self.unlock_msg {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                }
            });
        }
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
            for key in ["ui.unlock.notyet_1", "ui.unlock.notyet_2", "ui.unlock.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if goto_phone { self.page = Page::Phone; }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if wake {
                match adb::unlock_phone(pb, serial) {
                    Ok(_) => {
                        self.unlock_msg = Some((true, tr("ui.unlock.wake_done").to_string()));
                        self.data.push_activity("phone", "Sent the unlock gesture to the phone");
                        self.save();
                    }
                    Err(e) => self.unlock_msg = Some((false, e)),
                }
            }
            if send_pin {
                let cmds = pin_commands(&self.unlock_pin);
                if cmds.is_empty() {
                    self.unlock_msg = Some((false, tr("ui.unlock.pin_hint").to_string()));
                } else {
                    let mut result: Result<String, String> = Ok(String::new());
                    for c in &cmds {
                        result = adb::shell(pb, serial, c);
                        if result.is_err() { break; }
                    }
                    match result {
                        Ok(_) => {
                            self.unlock_msg = Some((true, tr("ui.unlock.pin_sent").to_string()));
                            self.data.push_activity("phone", "Typed the phone PIN from TwinDesk");
                            self.save();
                            self.unlock_pin.clear();
                        }
                        Err(e) => self.unlock_msg = Some((false, e)),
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
    fn pins_are_digits_only_and_commands_press_enter() {
        assert_eq!(clean_pin("12a3-4 5"), "12345");
        assert_eq!(clean_pin(""), "");
        let c = pin_commands("12 34");
        assert_eq!(c, vec!["input text '1234'".to_string(), "input keyevent 66".to_string()]);
        assert!(pin_commands("abc").is_empty());
    }
}
