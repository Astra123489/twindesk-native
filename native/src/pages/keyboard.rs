// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Keyboard: a virtual keyboard for touchscreens that sends keys, modifier combos and typed text
// to the routed input computer over the TLS peer session. The target must allow remote control.
use crate::app::TwinDeskApp;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

const MOD_CTRL: u8 = 1;
const MOD_SHIFT: u8 = 2;
const MOD_ALT: u8 = 4;

impl TwinDeskApp {
    fn kb_combo(&self, key: &str) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.kb_mods & MOD_CTRL != 0 { parts.push("ctrl"); }
        if self.kb_mods & MOD_SHIFT != 0 { parts.push("shift"); }
        if self.kb_mods & MOD_ALT != 0 { parts.push("alt"); }
        parts.push(key);
        parts.join("+")
    }

    pub(crate) fn page_keyboard(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let target = self.route_peer("input");
        let mut send_key: Option<String> = None;
        let mut send_text = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                match &active {
                    Some(a) => { theme::badge(ui, &p, &format!("CONNECTED · {}", a.name.to_uppercase()), p.good); }
                    None => { theme::badge(ui, &p, "NOT CONNECTED", p.warn); }
                }
                match &target {
                    Some(t) => { theme::badge(ui, &p, &format!("KEYS GO TO · {}", t.name.to_uppercase()), p.accent); }
                    None => { theme::badge(ui, &p, "NO INPUT TARGET", p.faint); }
                }
                if self.kb_mods != 0 {
                    let mut names: Vec<&str> = Vec::new();
                    if self.kb_mods & MOD_CTRL != 0 { names.push("CTRL"); }
                    if self.kb_mods & MOD_SHIFT != 0 { names.push("SHIFT"); }
                    if self.kb_mods & MOD_ALT != 0 { names.push("ALT"); }
                    theme::badge(ui, &p, &format!("MODIFIERS: {}", names.join(" + ")), p.warn);
                }
            });
            ui.label(RichText::new("The other computer must allow remote control (Cursor & Input → Control this computer). Keys use the same key mapper as the Screen page: letters, digits, named keys, F1–F12 and Ctrl/Shift/Alt combos.").size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        // Modifiers + named keys
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr("ui.keyboard.modifiers")).size(12.0).color(p.muted));
                for (bit, label) in [(MOD_CTRL, "Ctrl"), (MOD_SHIFT, "Shift"), (MOD_ALT, "Alt")] {
                    let on = self.kb_mods & bit != 0;
                    let btn = egui::Button::new(RichText::new(label).size(12.5).color(if on { p.on_accent } else { p.text }).strong())
                        .fill(if on { p.accent } else { p.card_hi })
                        .stroke(if on { Stroke::NONE } else { Stroke::new(1.0, p.border) })
                        .corner_radius(CornerRadius::same(8)).min_size(egui::vec2(64.0, 32.0));
                    if ui.add(btn).clicked() {
                        self.kb_mods ^= bit;
                    }
                }
                if self.kb_mods != 0 && theme::small_button(ui, &p, tr("ui.keyboard.clear_mods")).clicked() {
                    self.kb_mods = 0;
                }
            });
            ui.add_space(6.0);
            ui.label(RichText::new(tr("ui.keyboard.named_keys")).size(12.0).color(p.muted));
            ui.horizontal_wrapped(|ui| {
                for (label, key) in [
                    ("Esc", "esc"), ("Tab", "tab"), ("Enter", "enter"), ("⌫", "backspace"), ("Del", "delete"), ("Ins", "insert"),
                    ("Home", "home"), ("End", "end"), ("PgUp", "pgup"), ("PgDn", "pgdn"),
                    ("↑", "up"), ("↓", "down"), ("←", "left"), ("→", "right"), ("Space", "space"), ("Win", "win"), ("PrtSc", "prtsc"),
                ] {
                    if theme::small_button(ui, &p, label).on_hover_text(format!("Send {}", self.kb_combo(key))).clicked() {
                        send_key = Some(self.kb_combo(key));
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.keyboard.function_keys")).size(12.0).color(p.muted));
            ui.horizontal_wrapped(|ui| {
                for n in 1..=12 {
                    let key = format!("f{n}");
                    if theme::small_button(ui, &p, &format!("F{n}")).clicked() {
                        send_key = Some(self.kb_combo(&key));
                    }
                }
            });
        });
        ui.add_space(12.0);

        // Letter / digit grid
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(tr("ui.keyboard.keys")).size(12.0).color(p.muted));
            ui.add_space(4.0);
            let key_btn = |ui: &mut Ui, label: &str, p: &crate::theme::Palette| -> bool {
                ui.add(egui::Button::new(RichText::new(label).size(14.0).color(p.text).strong()).fill(p.card_hi).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(38.0, 34.0))).clicked()
            };
            for row in ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm"] {
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    for ch in row.chars() {
                        let key = ch.to_string();
                        if key_btn(ui, &key, &p) {
                            send_key = Some(self.kb_combo(&key));
                        }
                    }
                });
                ui.add_space(2.0);
            }
        });
        ui.add_space(12.0);

        // Typed text
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(tr("ui.keyboard.type_text")).size(12.0).color(p.muted));
            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::singleline(&mut self.kb_text).hint_text(tr("ui.keyboard.text_hint")).desired_width((ui.available_width() - 120.0).max(160.0)).margin(Margin::symmetric(10, 8)));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (enter || theme::button(ui, &p, tr("ui.keyboard.send_text"), true, false).clicked()) && !self.kb_text.is_empty() {
                    send_text = true;
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Clicking a key sends it once; with a modifier held (e.g. Ctrl) the next key is sent as a combo such as ctrl+a and the modifiers clear afterwards.").size(11.5).color(p.faint));
        });

        if let Some(spec) = send_key {
            if let Some(t) = self.route_peer("input") {
                if self.net.send_remote_input_to(&t.id, "key", 0.0, 0.0, &spec) {
                    self.data.push_activity("screen", format!("Key {spec} sent to {}", t.name));
                    if self.kb_mods != 0 {
                        self.kb_mods = 0;
                    }
                    self.save();
                }
            } else {
                self.toast("Connect a computer first — no input target");
            }
        }
        if send_text {
            let text = std::mem::take(&mut self.kb_text);
            if let Some(t) = self.route_peer("input") {
                if self.net.send_remote_input_to(&t.id, "text", 0.0, 0.0, &text) {
                    self.data.push_activity("screen", format!("Typed text sent to {}", t.name));
                    self.save();
                }
            } else {
                self.toast("Connect a computer first — no input target");
            }
        }
        let _ = Layout::left_to_right(Align::Center);
    }
}
