// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Companion pages (iPhone / Android / TV overviews, iPhone calls/apps/messages/mirroring):
// honest status pages that offer TwinDesk Web's QR/URL, links to the native pages that work today,
// and a clear list of what still needs the companion apps.
use crate::app::TwinDeskApp;
use crate::pages::{iphone, Page};
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

impl TwinDeskApp {
    #[allow(clippy::too_many_arguments)]
    fn companion_page(&mut self, ui: &mut Ui, title_key: &str, subtitle_key: &str, badge_key: &str, notyet_key: &str, links: &[Page], show_qr: bool) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let port = self.web.as_ref().map(|w| w.port).unwrap_or(self.data.settings.web_port);
        let scheme = if self.data.settings.web_https { "https" } else { "http" };
        let token = self.data.settings.web_token.clone();
        let url = format!("{scheme}://{}:{}?k={}", self.last_ip, port, token);
        let web_on = self.data.settings.web_enabled;
        let link_items: Vec<(String, Page)> = links.iter().map(|pg| (crate::services::i18n::page_title(*pg, &ui_lang), *pg)).collect();
        let mut copy_url = false;
        let mut open_here = false;
        let mut goto: Option<Page> = None;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr(title_key), Some(tr(subtitle_key)));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr(badge_key), if show_qr && web_on { p.good } else { p.accent });
                });
            });
        });
        ui.add_space(12.0);

        if show_qr {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.columns(2, |cols| {
                    cols[0].vertical_centered(|ui| {
                        iphone::draw_qr(ui, &url, 200.0, tr("ui.iphone.qr_fail"));
                        ui.add_space(4.0);
                        ui.label(RichText::new(tr("ui.comp.qr_title")).size(11.5).color(p.muted));
                    });
                    cols[1].vertical(|ui| {
                        ui.label(RichText::new(tr("ui.iphone.open_label")).size(10.5).color(p.faint).strong());
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(url.clone()).size(14.0).color(p.text).strong().monospace()).wrap());
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(RichText::new(tr("ui.iphone.same_wifi")).size(12.0).color(p.muted)).wrap());
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if theme::button(ui, &p, tr("ui.remote.copy_url"), false, false).clicked() { copy_url = true; }
                            if theme::button(ui, &p, tr("ui.remote.open_here"), false, false).clicked() { open_here = true; }
                        });
                        if !web_on {
                            ui.add_space(6.0);
                            ui.add(egui::Label::new(RichText::new(tr("ui.iphone.web_off")).size(12.0).color(p.warn)).wrap());
                        }
                    });
                });
            });
            ui.add_space(12.0);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.comp.links_title"), None);
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (label, pg) in &link_items {
                    if theme::button(ui, &p, label, false, false).clicked() { goto = Some(*pg); }
                }
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
            ui.horizontal(|ui| {
                ui.label(RichText::new("○").size(12.0).color(p.faint));
                ui.add(egui::Label::new(RichText::new(tr(notyet_key)).size(12.5).color(p.muted)).wrap());
            });
        });

        if copy_url {
            self.copy_text(&url, false);
            self.toast(tr("ui.comp.copied").to_string());
        }
        if open_here {
            if let Err(e) = platform::open_external(&url) {
                self.toast(format!("Could not open the browser: {e}"));
            }
        }
        if let Some(pg) = goto {
            self.page = pg;
        }
    }

    pub(crate) fn page_ios_overview(&mut self, ui: &mut Ui) {
        self.companion_page(ui, "ui.iosov.title", "ui.iosov.subtitle", "ui.iosov.badge", "ui.iosov.notyet_1", &[Page::Iphone, Page::Remote, Page::Web], true);
    }

    pub(crate) fn page_tv_overview(&mut self, ui: &mut Ui) {
        self.companion_page(ui, "ui.tvov.title", "ui.tvov.subtitle", "ui.tvov.badge", "ui.tvov.notyet_1", &[Page::Web, Page::Files, Page::Drop], true);
    }

    pub(crate) fn page_ancs_home(&mut self, ui: &mut Ui) {
        self.companion_page(ui, "ui.ancs.title", "ui.ancs.subtitle", "ui.ancs.badge", "ui.ancs.notyet_1", &[Page::Iphone, Page::Notifications, Page::Calls], false);
    }

    pub(crate) fn page_ios_calls(&mut self, ui: &mut Ui) {
        self.companion_page(ui, "ui.ioscalls.title", "ui.ioscalls.subtitle", "ui.ioscalls.badge", "ui.ioscalls.notyet_1", &[Page::Calls, Page::Iphone], false);
    }

    pub(crate) fn page_ios_papps(&mut self, ui: &mut Ui) {
        self.companion_page(ui, "ui.iosapps.title", "ui.iosapps.subtitle", "ui.iosapps.badge", "ui.iosapps.notyet_1", &[Page::Apps, Page::Papps, Page::Iphone], false);
    }

    pub(crate) fn page_ios_mirror(&mut self, ui: &mut Ui) {
        self.companion_page(ui, "ui.iosmir.title", "ui.iosmir.subtitle", "ui.iosmir.badge", "ui.iosmir.notyet_1", &[Page::Mirror, Page::Remote, Page::Iphone], false);
    }

    pub(crate) fn page_ios_messages(&mut self, ui: &mut Ui) {
        self.companion_page(ui, "ui.iosmsg.title", "ui.iosmsg.subtitle", "ui.iosmsg.badge", "ui.iosmsg.notyet_1", &[Page::Messages, Page::Drop, Page::Iphone], false);
    }
}
