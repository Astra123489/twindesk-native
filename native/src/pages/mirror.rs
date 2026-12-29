// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Mirroring page: the phone screen in a window — live ADB snapshot preview with tap/swipe/keys/text, plus an external scrcpy window.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};
use std::sync::atomic::Ordering;

impl TwinDeskApp {
    pub(crate) fn page_mirror(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let live = self.phone_live.load(Ordering::Relaxed);
        let mut start = false;
        let mut stop = false;
        let mut open_scrcpy = false;
        let mut tap_at: Option<(u32, u32)> = None;
        let mut key_ev: Option<i32> = None;
        let mut type_text = false;
        let mut swipe: Option<(u32, u32, u32, u32)> = None;
        let mut goto_phone = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.mirror.title"), Some(tr("ui.mirror.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if live { theme::badge(ui, &p, &tr("ui.phone.live_badge").replace("{}", &self.phone_frames.to_string()), p.good); }
                    else { theme::badge(ui, &p, tr("ui.phone.live_preview"), p.faint); }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if !live && ready && theme::button(ui, &p, tr("ui.mirror.start"), true, false).clicked() { start = true; }
                if live && theme::button(ui, &p, tr("ui.mirror.stop"), false, true).clicked() { stop = true; }
                if ready && theme::button(ui, &p, tr("ui.mirror.scrcpy_open"), false, false).on_hover_text(tr("ui.phone.mirror_scrcpy_hint")).clicked() { open_scrcpy = true; }
            });
        });
        ui.add_space(12.0);

        if selected.is_none() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.pfiles.no_device")).size(13.0).color(p.muted));
                if theme::button(ui, &p, tr("ui.pfiles.go_phone"), true, false).clicked() { goto_phone = true; }
            });
        } else if !ready {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.phone.not_ready")).size(12.5).color(p.warn));
            });
        } else if let Some(tex) = self.phone_tex.clone() {
            let (w, h, _ts) = self.phone_tex_info.unwrap_or((1, 1, 0));
            let avail = (ui.available_width() - 8.0).min(520.0);
            let scale = (avail / w as f32).min(520.0 / h.max(1) as f32).min(1.0);
            let size = egui::vec2(w as f32 * scale, h as f32 * scale);
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let resp = ui.add(egui::Image::new((tex.id(), size)).sense(egui::Sense::click()));
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let r = resp.rect;
                        let nx = ((pos.x - r.left()) / r.width()).clamp(0.0, 1.0);
                        let ny = ((pos.y - r.top()) / r.height()).clamp(0.0, 1.0);
                        tap_at = Some(((nx * w as f32) as u32, (ny * h as f32) as u32));
                    }
                }
                ui.label(RichText::new(tr("ui.mirror.tap_hint")).size(11.0).color(p.faint));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, key) in [(tr("ui.phone.key_back"), 4), (tr("ui.phone.key_home"), 3), (tr("ui.phone.key_recent"), 187), (tr("ui.phone.key_power"), 26)] {
                        if theme::button(ui, &p, label, false, false).clicked() { key_ev = Some(key); }
                    }
                });
                ui.add_space(4.0);
                let (cw, ch) = (w.max(1), h.max(1));
                let dx = (cw / 5).max(60);
                let dy = (ch / 6).max(80);
                let (cx, cy) = (cw / 2, ch / 2);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("ui.phone.swipe")).size(12.0).color(p.muted));
                    for (sym, hint, coords) in [
                        ("↑", tr("ui.phone.swipe_up"), (cx, cy + dy, cx, cy.saturating_sub(dy))),
                        ("↓", tr("ui.phone.swipe_down"), (cx, cy.saturating_sub(dy), cx, cy + dy)),
                        ("←", tr("ui.phone.swipe_left"), (cx + dx, cy, cx.saturating_sub(dx), cy)),
                        ("→", tr("ui.phone.swipe_right"), (cx.saturating_sub(dx), cy, cx + dx, cy)),
                    ] {
                        if theme::button(ui, &p, sym, false, false).on_hover_text(hint).clicked() { swipe = Some(coords); }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.phone_type_text).hint_text(tr("ui.phone.type_hint")).desired_width(ui.available_width() - 130.0).margin(Margin::symmetric(10, 8)));
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if (enter || theme::button(ui, &p, tr("ui.phone.type_btn"), false, false).clicked()) && !self.phone_type_text.is_empty() { type_text = true; }
                });
            });
        } else {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.mirror.empty")).size(13.0).color(p.muted));
            });
        }
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.mirror.notyet_title"), None);
            for key in ["ui.mirror.notyet_1", "ui.mirror.notyet_2", "ui.mirror.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
            let _ = (CornerRadius::same(0), Stroke::NONE, Align::Min, Layout::top_down(Align::Min));
        });

        if goto_phone { self.page = Page::Phone; }
        if start {
            if let Some(serial) = &selected {
                self.phone_live.store(true, Ordering::Relaxed);
                *self.phone_live_serial.lock().unwrap() = Some(serial.clone());
                self.data.push_activity("phone", format!("Mirroring preview started for {serial}"));
                self.save();
            }
        }
        if stop {
            self.phone_live.store(false, Ordering::Relaxed);
            *self.phone_live_serial.lock().unwrap() = None;
        }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if open_scrcpy {
                match crate::services::scrcpy::launch(serial) {
                    Ok(exe) => { self.data.push_activity("phone", format!("Launched scrcpy window for {serial}")); self.save(); self.toast(format!("scrcpy started: {}", exe.display())); }
                    Err(_) => self.toast(tr("ui.mirror.no_scrcpy")),
                }
            }
            if let Some((x, y)) = tap_at {
                if let Err(e) = adb::input_tap(pb, serial, x, y) { self.toast(format!("Tap failed: {e}")); }
            }
            if let Some(key) = key_ev {
                if let Err(e) = adb::keyevent(pb, serial, key) { self.toast(format!("Key failed: {e}")); }
            }
            if type_text {
                let text = std::mem::take(&mut self.phone_type_text);
                if let Err(e) = adb::input_text(pb, serial, &text) { self.toast(format!("Typing failed: {e}")); }
            }
            if let Some((x1, y1, x2, y2)) = swipe {
                if let Err(e) = adb::input_swipe(pb, serial, x1, y1, x2, y2, 220) { self.toast(format!("Swipe failed: {e}")); }
            }
        }
    }
}
