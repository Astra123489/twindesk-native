// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Remote page: use the phone as this computer's touchpad/keyboard through TwinDesk Web's touchpad + remote control section.
use crate::app::TwinDeskApp;
use crate::pages::{iphone, Page};
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

impl TwinDeskApp {
    pub(crate) fn page_remote(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let port = self.web.as_ref().map(|w| w.port).unwrap_or(self.data.settings.web_port);
        let scheme = if self.data.settings.web_https { "https" } else { "http" };
        let token = self.data.settings.web_token.clone();
        let url = format!("{scheme}://{}:{}?k={}", self.last_ip, port, token);
        let web_on = self.data.settings.web_enabled;
        let mut copy_url = false;
        let mut open_here = false;
        let mut go_web = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.remote.title"), Some(tr("ui.remote.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.remote.badge_web"), if web_on { p.good } else { p.faint });
                });
            });
            ui.add_space(6.0);
            ui.columns(2, |cols| {
                cols[0].vertical_centered(|ui| {
                    iphone::draw_qr(ui, &url, 220.0, tr("ui.iphone.qr_fail"));
                    ui.add_space(6.0);
                    ui.label(RichText::new(tr("ui.remote.qr_title")).size(12.0).color(p.muted));
                });
                cols[1].vertical(|ui| {
                    ui.label(RichText::new(tr("ui.remote.url_label")).size(10.5).color(p.faint).strong());
                    ui.add_space(4.0);
                    ui.label(RichText::new(url.clone()).size(16.0).color(p.text).strong().monospace());
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(tr("ui.remote.qr_hint")).size(12.5).color(p.muted)).wrap());
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::button(ui, &p, tr("ui.remote.copy_url"), false, false).clicked() { copy_url = true; }
                        if theme::button(ui, &p, tr("ui.remote.open_here"), false, false).clicked() { open_here = true; }
                    });
                    if !web_on {
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(RichText::new(tr("ui.remote.web_off")).size(12.0).color(p.warn)).wrap());
                        if theme::button(ui, &p, tr("ui.remote.go_web"), true, false).clicked() { go_web = true; }
                    }
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.remote.works_title"), None);
            for key in ["ui.remote.works_1", "ui.remote.works_2", "ui.remote.works_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("✓").size(12.0).color(p.good));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.text)).wrap());
                });
                ui.add_space(1.0);
            }
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(tr("ui.remote.need_control")).size(11.5).color(p.faint)).wrap());
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.remote.notyet_title"), None);
            for key in ["ui.remote.notyet_1", "ui.remote.notyet_2", "ui.remote.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if copy_url {
            self.copy_text(&url, false);
            self.toast("Remote URL copied");
        }
        if open_here {
            if let Err(e) = platform::open_external(&url) {
                self.toast(format!("Could not open the browser: {e}"));
            }
        }
        if go_web {
            self.page = Page::Web;
        }
    }
}
