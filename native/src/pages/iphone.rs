// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// TwinDesk iPhone (v0.4.8): QR to the built-in Web companion, plus the three upstream iPhone paths and their status.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Stroke, Ui, Vec2};

fn draw_qr(ui: &mut Ui, data: &str, size: f32) {
    let code = match qrcode::QrCode::new(data.as_bytes()) {
        Ok(c) => c,
        Err(_) => {
            ui.label(RichText::new("QR could not be generated").size(12.0).color(Color32::RED));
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
                    theme::section_title(ui, &p, "TwinDesk iPhone", Some("Three ways upstream connects an iPhone or iPad. In the native app today only the basic TwinDesk Web path works — scan the QR to open it in Safari."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, "WEB PATH · BASIC", p.warn);
                });
            });
            ui.add_space(6.0);
            ui.columns(2, |cols| {
                cols[0].vertical_centered(|ui| {
                    draw_qr(ui, &url, 240.0);
                    ui.add_space(6.0);
                    ui.label(RichText::new("Scan with the iPhone Camera").size(12.0).color(p.muted));
                });
                cols[1].vertical(|ui| {
                    ui.label(RichText::new("OPEN TWINDESK WEB ON IPHONE / IPAD").size(10.5).color(p.faint).strong());
                    ui.add_space(4.0);
                    ui.label(RichText::new(url.clone()).size(20.0).color(p.text).strong().monospace());
                    ui.add_space(4.0);
                    ui.label(RichText::new("Both devices must be on the same Wi-Fi. The page works in Safari with no app: live status, Drop messages and clipboard text.").size(12.5).color(p.muted));
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::button(ui, &p, "Copy URL", false, false).clicked() { copy_url = true; }
                        if theme::button(ui, &p, "Open Web page", false, false).clicked() { self.page = Page::Web; }
                    });
                    ui.add_space(6.0);
                    if web_on {
                        ui.label(RichText::new("Web access is ON — the QR should load the status page.").size(12.0).color(p.good));
                    } else {
                        ui.label(RichText::new("Web access is OFF — turn it on in TwinDesk Web first, or Safari shows a 503 page.").size(12.0).color(p.warn));
                    }
                    ui.label(RichText::new("HTTPS with a self-signed certificate (Safari warns once — tap Show Details → Visit). No login yet; use trusted Wi-Fi only.").size(11.5).color(p.faint));
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Three iPhone paths", None);
            for (title, badge, col, body) in [
                ("1 · Bluetooth (ANCS) — no app", "PLANNED", p.faint, "Calls, messages, notifications, now playing and battery over Bluetooth LE without installing anything. Needs Windows ANCS/BLE handling and the pairing guide."),
                ("2 · TwinDesk iPhone app", "PLANNED", p.faint, "Full iPhone/iPad app signed with your own Apple ID (AltStore/SideStore): screen, files, photos, clipboard, camera, sound, remote and Shortcuts. Needs the iOS bridge and signer flow."),
                ("3 · TwinDesk Web", "PARTIAL", p.good, "No install: Safari opens the computer's web companion. Native today: status, Drop and clipboard text. Still missing: browser pairing, screen, files, image clipboard, remote and Deck."),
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
            theme::section_title(ui, &p, "Not yet ported for iPhone / iPad", None);
            for line in [
                "ANCS over Bluetooth LE (calls, texts, notifications, now playing, battery) and the iPhone Bluetooth guide",
                "TwinDesk iPhone app pairing and the full screen/files/photos/clipboard/camera/remote features",
                "Signing, installing and refreshing the iPhone app with the user's Apple ID (iossign)",
                "Shortcuts / Back Tap actions and Handoff-style behaviours",
                "TwinDesk Web upgrades needed for a real iPhone web client (pairing, HTTPS, screen, files, Deck)",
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
