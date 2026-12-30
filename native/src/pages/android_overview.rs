// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Android overview page: phone status plus quick controls over ADB (auto-rotate, brightness, lock, settings shortcuts).
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

/// Parse a brightness value typed by the user and clamp it to the Android 0–255 range.
pub(crate) fn clamp_brightness(s: &str) -> Option<u32> {
    s.trim().parse::<i64>().ok().map(|v| v.clamp(0, 255) as u32)
}

/// Shell command that turns Android auto-rotate on or off.
pub(crate) fn rotate_command(on: bool) -> String {
    format!("settings put system accelerometer_rotation {}", if on { 1 } else { 0 })
}

/// Interpret the output of `settings get system accelerometer_rotation` (0 = off, 1 = on, anything else unknown).
pub(crate) fn parse_rotate(text: &str) -> Option<bool> {
    match text.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

impl TwinDeskApp {
    pub(crate) fn page_android_overview(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let mut refresh = false;
        let mut toggle_rotate = false;
        let mut apply_bright = false;
        let mut lock = false;
        let mut open: Option<&'static str> = None;
        let mut goto_phone = false;
        let mut hub_toggle: Option<bool> = None;
        let mut hub_new_code = false;
        let mut hub_clear_code = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.aov.title"), Some(tr("ui.aov.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.aov.badge"), if ready { p.good } else { p.faint });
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
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        theme::section_title(ui, &p, tr("ui.aov.info_title"), None);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if theme::button(ui, &p, tr("ui.phone.refresh"), false, false).clicked() { refresh = true; }
                    });
                });
                ui.add_space(4.0);
                if self.aov_info.is_empty() {
                    ui.label(RichText::new("—").size(13.0).color(p.muted));
                }
                for (k, v) in &self.aov_info {
                    theme::kv(ui, &p, k, v);
                }
            });
            ui.add_space(12.0);

            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.aov.controls_title"), None);
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("ui.aov.rotate")).size(12.5).color(p.text));
                    let (state, col) = match self.aov_rotate {
                        Some(true) => ("✓", p.good),
                        Some(false) => ("✗", p.faint),
                        None => ("?", p.warn),
                    };
                    theme::badge(ui, &p, state, col);
                    if theme::small_button(ui, &p, tr("ui.aov.apply")).clicked() { toggle_rotate = true; }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("ui.aov.bright")).size(12.5).color(p.text));
                    ui.add(egui::TextEdit::singleline(&mut self.aov_bright).desired_width(60.0).margin(egui::Margin::symmetric(6, 5)));
                    if theme::small_button(ui, &p, tr("ui.aov.apply")).clicked() { apply_bright = true; }
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.mm.lock"), false, false).clicked() { lock = true; }
                    if theme::button(ui, &p, tr("ui.aov.open_settings"), false, false).clicked() { open = Some("am start -a android.settings.SETTINGS"); }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::small_button(ui, &p, tr("ui.aov.wifi")).clicked() { open = Some("am start -a android.settings.WIFI_SETTINGS"); }
                    if theme::small_button(ui, &p, tr("ui.aov.bt")).clicked() { open = Some("am start -a android.settings.BLUETOOTH_SETTINGS"); }
                    if theme::small_button(ui, &p, tr("ui.aov.data")).clicked() { open = Some("am start -a android.settings.DATA_ROAMING_SETTINGS"); }
                });
                if let Some((ok, msg)) = &self.aov_msg {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                }
            });
        }
        ui.add_space(12.0);

        // Android companion app (TLS phone hub)
        let hub_status = self.hub.as_ref().map(|h| h.status()).unwrap_or_default();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.aov.hub_title"), Some(tr("ui.aov.hub_sub")));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut on = hub_status.enabled;
                if theme::toggle(ui, &p, &mut on, true) { hub_toggle = Some(on); }
                ui.label(RichText::new(tr("ui.aov.hub_toggle").replace("{}", &hub_status.port.to_string())).size(12.5).color(p.text));
                if hub_status.connected {
                    theme::badge(ui, &p, &tr("ui.aov.hub_connected").replace("{}", &hub_status.device), p.good);
                } else {
                    theme::badge(ui, &p, &tr("ui.aov.hub_off"), p.faint);
                }
            });
            if hub_status.enabled {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if let Some((code, left)) = &hub_status.pair_code {
                        theme::badge(ui, &p, &tr("ui.aov.hub_code").replacen("{}", code, 1).replacen("{}", &(left / 1000).max(0).to_string(), 1), p.warn);
                        if theme::button(ui, &p, tr("ui.aov.hub_cancel"), false, false).clicked() { hub_clear_code = true; }
                    } else if theme::button(ui, &p, tr("ui.aov.hub_code_btn"), false, false).clicked() { hub_new_code = true; }
                    ui.label(RichText::new(tr("ui.aov.hub_notifs").replacen("{}", &hub_status.notifications.to_string(), 1).replacen("{}", &hub_status.sms_sent.to_string(), 1)).size(11.5).color(p.faint));
                });
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(tr("ui.aov.hub_hint")).size(11.5).color(p.muted)).wrap());
            } else {
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(tr("ui.aov.hub_off_hint")).size(11.5).color(p.muted)).wrap());
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
            ui.horizontal(|ui| {
                ui.label(RichText::new("○").size(12.0).color(p.faint));
                ui.add(egui::Label::new(RichText::new(tr("ui.aov.notyet_1")).size(12.5).color(p.muted)).wrap());
            });
        });

        if let Some(on) = hub_toggle {
            self.data.settings.phone_hub_enabled = on;
            if let Some(h) = &self.hub { h.set_enabled(on); }
            self.data.push_activity_key("phone", if on { "ui.act.hub_on" } else { "ui.act.hub_off" }, &[]);
            self.save();
        }
        if hub_new_code {
            if let Some(h) = &self.hub {
                let code = crate::net::random_pairing_code();
                h.set_pair_code(&code, 120_000);
            }
        }
        if hub_clear_code {
            if let Some(h) = &self.hub { h.clear_pair_code(); }
        }

        if goto_phone { self.page = Page::Phone; }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            let need_load = refresh || !self.aov_loaded;
            if need_load && ready {
                self.aov_loaded = true;
                match adb::device_info(pb, serial) {
                    Ok(info) => self.aov_info = info,
                    Err(e) => self.aov_msg = Some((false, e)),
                }
                self.aov_rotate = adb::shell(pb, serial, "settings get system accelerometer_rotation").ok().and_then(|t| parse_rotate(&t));
            }
            if toggle_rotate {
                let next = !self.aov_rotate.unwrap_or(false);
                match adb::shell(pb, serial, &rotate_command(next)) {
                    Ok(_) => {
                        self.aov_rotate = Some(next);
                        self.aov_msg = Some((true, format!("{}: {}", tr("ui.aov.rotate"), if next { "✓" } else { "✗" })));
                        self.data.push_activity_key("phone", if next { "ui.act.autorotate_on" } else { "ui.act.autorotate_off" }, &[]);
                        self.save();
                    }
                    Err(e) => self.aov_msg = Some((false, e)),
                }
            }
            if apply_bright {
                match clamp_brightness(&self.aov_bright) {
                    Some(v) => match adb::shell(pb, serial, &format!("settings put system screen_brightness {v}")) {
                        Ok(_) => {
                            self.aov_msg = Some((true, format!("{}: {v}", tr("ui.aov.bright"))));
                            self.data.push_activity_key("phone", "ui.act.brightness_set", &[&v.to_string()]);
                            self.save();
                        }
                        Err(e) => self.aov_msg = Some((false, e)),
                    },
                    None => self.aov_msg = Some((false, format!("{}: {}", tr("ui.aov.bright"), self.aov_bright))),
                }
            }
            if lock {
                match adb::keyevent(pb, serial, 26) {
                    Ok(_) => {
                        self.aov_msg = Some((true, tr("ui.mm.lock").to_string()));
                        self.data.push_activity_key("phone", "ui.act.phone_locked", &[]);
                        self.save();
                    }
                    Err(e) => self.aov_msg = Some((false, e)),
                }
            }
            if let Some(cmd) = open {
                match adb::shell(pb, serial, cmd) {
                    Ok(_) => self.aov_msg = Some((true, tr("ui.aov.open_settings").to_string())),
                    Err(e) => self.aov_msg = Some((false, e)),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brightness_and_rotate_helpers() {
        assert_eq!(clamp_brightness("128"), Some(128));
        assert_eq!(clamp_brightness(" 999 "), Some(255));
        assert_eq!(clamp_brightness("-5"), Some(0));
        assert_eq!(clamp_brightness("abc"), None);
        assert_eq!(rotate_command(true), "settings put system accelerometer_rotation 1");
        assert_eq!(rotate_command(false), "settings put system accelerometer_rotation 0");
        assert_eq!(parse_rotate("1\n"), Some(true));
        assert_eq!(parse_rotate("0"), Some(false));
        assert_eq!(parse_rotate("null"), None);
    }
}
