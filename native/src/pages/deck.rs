// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Quick Deck: a touch-friendly control deck with big tiles for the most common actions
// (Drop, clipboard text, screen sharing, remote-control consent, Web access, Flick, capture).
// Upstream Deck tiles, phone-as-second-screen and custom tile layouts are still planned.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Ui};

impl TwinDeskApp {
    pub(crate) fn page_deck(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let actives = self.net.actives();
        let mut send_drop = false;
        let mut send_clip = false;
        let mut flick = false;
        let mut shoot = false;
        let mut open_web = false;
        let mut toggle_screen = false;
        let mut toggle_allow_rc = false;
        let mut toggle_web = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                match &active {
                    Some(a) => { theme::badge(ui, &p, &format!("CONNECTED · {}", a.name.to_uppercase()), p.good); }
                    None => { theme::badge(ui, &p, "NOT CONNECTED", p.warn); }
                }
                theme::badge(ui, &p, &format!("{} ACTIVE LINK{}", actives.len(), if actives.len() == 1 { "" } else { "S" }), p.accent);
                theme::badge(ui, &p, &format!("{} CLIPBOARD", self.data.clipboard.len()), p.faint);
                theme::badge(ui, &p, &format!("RAM {:.0} MB", self.mem.working_set as f64 / 1_048_576.0), p.faint);
            });
        });
        ui.add_space(12.0);

        ui.columns(2, |cols| {
            // Tile 1: Send Drop
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.deck.send_drop")).size(16.0).color(p.text).strong());
                ui.label(RichText::new("Text or link to the connected computer").size(11.5).color(p.muted));
                ui.add_space(4.0);
                ui.add(egui::TextEdit::multiline(&mut self.deck_drop).desired_rows(2).hint_text("Type here…").desired_width(ui.available_width()).margin(Margin::symmetric(10, 8)));
                ui.add_space(4.0);
                let can = !self.deck_drop.trim().is_empty() && active.is_some();
                if ui.add_enabled(can, egui::Button::new(RichText::new(tr("ui.deck.send_drop")).size(14.0).color(p.on_accent).strong()).fill(p.accent).corner_radius(CornerRadius::same(10)).min_size(egui::vec2(ui.available_width(), 40.0))).clicked() {
                    send_drop = true;
                }
            });
            // Tile 2: Send clipboard text
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.deck.send_clip")).size(16.0).color(p.text).strong());
                ui.label(RichText::new("Puts text on this clipboard and syncs it to the peer").size(11.5).color(p.muted));
                ui.add_space(4.0);
                ui.add(egui::TextEdit::multiline(&mut self.deck_clip).desired_rows(2).hint_text("Text to copy…").desired_width(ui.available_width()).margin(Margin::symmetric(10, 8)));
                ui.add_space(4.0);
                let can = !self.deck_clip.trim().is_empty();
                if ui.add_enabled(can, egui::Button::new(RichText::new(tr("ui.deck.copy_sync")).size(14.0).color(p.on_accent).strong()).fill(p.accent).corner_radius(CornerRadius::same(10)).min_size(egui::vec2(ui.available_width(), 40.0))).clicked() {
                    send_clip = true;
                }
            });
        });
        ui.add_space(12.0);

        ui.columns(3, |cols| {
            // Tile 3: Screen sharing
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.deck.share_screen")).size(15.0).color(p.text).strong());
                ui.label(RichText::new("Send ~1 fps preview frames over TLS").size(11.0).color(p.muted));
                ui.add_space(4.0);
                let mut on = self.data.settings.screen_share;
                if theme::toggle(ui, &p, &mut on, true) {
                    self.data.settings.screen_share = on;
                    self.screen_share.store(on, std::sync::atomic::Ordering::Relaxed);
                    self.data.push_activity("screen", if on { "Screen sharing on (from Deck)" } else { "Screen sharing off (from Deck)" });
                    self.save();
                }
                ui.label(RichText::new(if self.data.settings.screen_share { tr("ui.deck.sharing") } else { tr("ui.deck.off") }).size(12.0).color(if self.data.settings.screen_share { p.good } else { p.muted }));
                ui.add_space(4.0);
                if theme::button(ui, &p, tr("ui.deck.capture"), false, false).clicked() { shoot = true; }
            });
            // Tile 4: Allow remote control here
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.deck.allow_rc")).size(15.0).color(p.text).strong());
                ui.label(RichText::new("Let the connected computer control mouse & keyboard here").size(11.0).color(p.muted));
                ui.add_space(4.0);
                let mut on = self.data.settings.allow_remote_control;
                if theme::toggle(ui, &p, &mut on, true) {
                    self.data.settings.allow_remote_control = on;
                    self.net.set_allow_remote_control(on);
                    self.data.push_activity("screen", if on { "Remote control allowed (from Deck)" } else { "Remote control turned off (from Deck)" });
                    self.save();
                }
                ui.label(RichText::new(if self.data.settings.allow_remote_control { tr("ui.deck.control_allowed") } else { tr("ui.deck.off") }).size(12.0).color(if self.data.settings.allow_remote_control { p.warn } else { p.muted }));
            });
            // Tile 5: Web access
            theme::card_frame(&p).show(&mut cols[2], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.deck.web")).size(15.0).color(p.text).strong());
                ui.label(RichText::new("Browser companion on your network").size(11.0).color(p.muted));
                ui.add_space(4.0);
                let mut on = self.data.settings.web_enabled;
                if theme::toggle(ui, &p, &mut on, true) {
                    self.data.settings.web_enabled = on;
                    if let Some(w) = &self.web { w.set_enabled(on); }
                    self.data.push_activity("web", if on { "TwinDesk Web on (from Deck)" } else { "TwinDesk Web off (from Deck)" });
                    self.save();
                }
                ui.label(RichText::new(if self.data.settings.web_enabled { tr("ui.deck.web_on") } else { tr("ui.deck.web_off") }).size(12.0).color(if self.data.settings.web_enabled { p.good } else { p.muted }));
                ui.add_space(4.0);
                if theme::button(ui, &p, tr("ui.deck.open_browser"), false, false).clicked() { open_web = true; }
            });
        });
        ui.add_space(12.0);

        // Wide tile: Flick files
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("ui.deck.flick")).size(15.0).color(p.text).strong());
                    ui.label(RichText::new("Pick files and send them straight to the connected computer").size(11.0).color(p.muted));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let can = active.is_some();
                    if ui.add_enabled(can, egui::Button::new(RichText::new(tr("ui.deck.flick_btn")).size(13.5).color(p.on_accent).strong()).fill(p.accent).corner_radius(CornerRadius::same(10)).min_size(egui::vec2(150.0, 40.0))).clicked() {
                        flick = true;
                    }
                });
            });
        });
        ui.add_space(8.0);
        ui.label(RichText::new("Quick Deck puts the most-used actions in one place with large touch targets. Upstream Deck tiles, phone-as-second-screen and custom tile layouts are still planned.").size(11.5).color(p.faint));

        if send_drop {
            let text = self.deck_drop.trim().to_string();
            if !text.is_empty() && self.net.send_drop(&text) {
                let peer = self.net.active().map(|a| a.name).unwrap_or_default();
                self.data.drop_messages.push(DropMessage { id: new_id("d"), text: text.clone(), ts: now_ms(), outgoing: true, peer: peer.clone() });
                self.data.drop_messages.truncate(200);
                self.deck_drop.clear();
                self.data.push_activity("drop", format!("Drop sent from Deck to {peer}"));
                self.save();
                self.toast(tr("ui.toast.drop_sent").to_string());
            } else {
                self.toast(tr("ui.toast.not_connected").to_string());
            }
        }
        if send_clip {
            let text = std::mem::take(&mut self.deck_clip);
            let trimmed = text.trim().to_string();
            if !trimmed.is_empty() {
                self.copy_text(&trimmed, true);
                if self.data.settings.clipboard_sync && self.connected() {
                    self.net.send_clip(&trimmed);
                }
                self.data.push_activity("clipboard", "Clipboard text sent from Deck");
                self.save();
                self.toast(tr("ui.toast.copied_synced").to_string());
            }
        }
        if shoot {
            self.capture_screen(ui.ctx());
            self.toast(tr("ui.toast.screen_captured").to_string());
        }
        if flick {
            if let Some(paths) = rfd::FileDialog::new().set_title("Choose files to Flick").pick_files() {
                self.flick_files(paths);
            }
        }
        if open_web {
            let port = self.web.as_ref().map(|w| w.port).unwrap_or(self.data.settings.web_port);
            let https = self.web.as_ref().map(|w| w.https).unwrap_or(self.data.settings.web_https);
            let scheme = if https { "https" } else { "http" };
            let url = format!("{scheme}://{}:{}?k={}", self.last_ip, port, self.data.settings.web_token);
            if let Err(e) = platform::open_external(&url) { self.toast(tr("ui.toast.browser_failed").replacen("{}", &e.to_string(), 1)); }
        }
        let _ = (toggle_screen, toggle_allow_rc, toggle_web);
    }
}
