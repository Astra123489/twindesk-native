// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// TwinDesk iPhone (v0.4.8): QR to the built-in Web companion, plus the three upstream iPhone paths and their status.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Stroke, Ui, Vec2};

pub(crate) fn draw_qr(ui: &mut Ui, data: &str, size: f32, fail_msg: &str) {
    let code = match qrcode::QrCode::new(data.as_bytes()) {
        Ok(c) => c,
        Err(_) => {
            ui.label(RichText::new(fail_msg).size(12.0).color(Color32::RED));
            return;
        }
    };
    let n = code.width();
    let colors = code.to_colors();
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let pad = 14.0;
    let cell = (size - pad * 2.0) / n as f32;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(14), Color32::WHITE);
    for (i, c) in colors.iter().enumerate() {
        if *c == qrcode::Color::Dark {
            let x = i % n;
            let y = i / n;
            let r = Rect::from_min_size(egui::pos2(rect.left() + pad + x as f32 * cell, rect.top() + pad + y as f32 * cell), Vec2::splat(cell + 0.35));
            painter.rect_filled(r, 0.0, Color32::from_rgb(0x0b, 0x10, 0x18));
        }
    }
}

impl TwinDeskApp {
    pub(crate) fn page_iphone(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let port = self.web.as_ref().map(|w| w.port).unwrap_or(self.data.settings.web_port);
        let scheme = if self.data.settings.web_https { "https" } else { "http" };
        let token = self.data.settings.web_token.clone();
        let url = format!("{scheme}://{}:{}?k={}", self.last_ip, port, token);
        let web_on = self.data.settings.web_enabled;
        let mut copy_url = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.iphone.title"), Some(tr("ui.iphone.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.iphone.badge_web"), p.warn);
                });
            });
            ui.add_space(6.0);
            ui.columns(2, |cols| {
                cols[0].vertical_centered(|ui| {
                    draw_qr(ui, &url, 240.0, tr("ui.iphone.qr_fail"));
                    ui.add_space(6.0);
                    ui.label(RichText::new(tr("ui.iphone.scan")).size(12.0).color(p.muted));
                });
                cols[1].vertical(|ui| {
                    ui.label(RichText::new(tr("ui.iphone.open_label")).size(10.5).color(p.faint).strong());
                    ui.add_space(4.0);
                    ui.label(RichText::new(url.clone()).size(20.0).color(p.text).strong().monospace());
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(tr("ui.iphone.same_wifi")).size(12.5).color(p.muted)).wrap());
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::button(ui, &p, tr("ui.iphone.copy_url"), false, false).clicked() { copy_url = true; }
                        if theme::button(ui, &p, tr("ui.iphone.open_web"), false, false).clicked() { self.page = Page::Web; }
                    });
                    ui.add_space(6.0);
                    if web_on {
                        ui.add(egui::Label::new(RichText::new(tr("ui.iphone.web_on")).size(12.0).color(p.good)).wrap());
                    } else {
                        ui.add(egui::Label::new(RichText::new(tr("ui.iphone.web_off")).size(12.0).color(p.warn)).wrap());
                    }
                    ui.add(egui::Label::new(RichText::new(tr("ui.iphone.https_note")).size(11.5).color(p.faint)).wrap());
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.iphone.paths_title"), None);
            let planned = tr("ui.iphone.badge_planned");
            let partial = tr("ui.iphone.badge_partial");
            for (title, badge, col, body) in [
                (tr("ui.iphone.path1_title"), planned, p.faint, tr("ui.iphone.path1_body")),
                (tr("ui.iphone.path2_title"), planned, p.faint, tr("ui.iphone.path2_body")),
                (tr("ui.iphone.path3_title"), partial, p.good, tr("ui.iphone.path3_body")),
            ] {
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 100.0).max(200.0));
                            ui.label(theme::strong(title, 13.5, p.text));
                            ui.add(egui::Label::new(RichText::new(body).size(12.0).color(p.muted)).wrap());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            theme::badge(ui, &p, badge, col);
                        });
                    });
                });
                ui.add_space(6.0);
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.iphone.not_yet_title"), None);
            for line in [
                tr("ui.iphone.not_yet_1"),
                tr("ui.iphone.not_yet_2"),
                tr("ui.iphone.not_yet_3"),
                tr("ui.iphone.not_yet_4"),
                tr("ui.iphone.not_yet_5"),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.muted)).wrap());
                });
            }
        });

        if copy_url {
            self.copy_text(&url, false);
            self.toast("Web address copied — paste it into Safari");
        }
        let _ = platform::open_external;
    }
}
