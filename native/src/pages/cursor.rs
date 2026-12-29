// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Cursor & Input: consolidates pointer sharing (live pointer map, position broadcast, edge handoff),
// remote-control consent and the input routing target. tdv2 UDP lane, drag and hardware cursor
// sharing remain planned.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_cursor(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let actives = self.net.actives();
        let input_target = self.route_peer("input");

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                match &active {
                    Some(a) => { theme::badge(ui, &p, &format!("CONNECTED · {}", a.name.to_uppercase()), p.good); }
                    None => { theme::badge(ui, &p, "NOT CONNECTED", p.warn); }
                }
                match &input_target {
                    Some(t) => { theme::badge(ui, &p, &format!("INPUT ROUTES TO · {}", t.name.to_uppercase()), p.accent); }
                    None => { theme::badge(ui, &p, "NO INPUT TARGET", p.faint); }
                }
                theme::badge(ui, &p, if self.data.settings.allow_remote_control { "CONTROL ALLOWED HERE" } else { "CONTROL BLOCKED HERE" }, if self.data.settings.allow_remote_control { p.warn } else { p.faint });
                theme::badge(ui, &p, if self.data.settings.share_pointer { "SHARING POINTER" } else { "POINTER PRIVATE" }, if self.data.settings.share_pointer { p.good } else { p.faint });
            });
        });
        ui.add_space(12.0);

        // Pointer map + sharing controls
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.cursor.pointer_map"), Some("Where each connected computer's cursor is right now (normalised over its primary screen), plus the sharing switches. Positions are only broadcast while Share pointer position is on."));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut sp = self.data.settings.share_pointer;
                if theme::toggle(ui, &p, &mut sp, true) {
                    self.data.settings.share_pointer = sp;
                    self.data.push_activity("multi", if sp { "Pointer position sharing on" } else { "Pointer position sharing off" });
                    self.save();
                }
                ui.label(RichText::new(tr("ui.cursor.share_pointer")).size(12.5).color(p.text));
                ui.add_space(10.0);
                let mut ph = self.data.settings.pointer_handoff;
                if theme::toggle(ui, &p, &mut ph, true) {
                    self.data.settings.pointer_handoff = ph;
                    self.pointer_handoff.store(ph, std::sync::atomic::Ordering::Relaxed);
                    self.data.push_activity("multi", if ph { "Pointer handoff on (experimental)" } else { "Pointer handoff off" });
                    self.save();
                }
                ui.label(RichText::new(tr("ui.cursor.handoff")).size(12.5).color(p.text));
            });
            ui.add_space(6.0);
            let map_w = (ui.available_width() - 4.0).min(760.0);
            let map_h = (map_w * 9.0 / 16.0).max(170.0);
            let own = crate::platform::cursor_pos_norm();
            let mut peers: Vec<(String, f32, f32, u64)> = self.peer_pointers.iter().map(|(n, (x, y, t))| (n.clone(), *x, *y, t.elapsed().as_secs())).collect();
            peers.sort_by(|a, b| a.0.cmp(&b.0));
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(1)).show(ui, |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(map_w - 2.0, map_h - 2.0), egui::Sense::hover());
                let painter = ui.painter();
                for i in 1..4 {
                    let x = rect.left() + rect.width() * i as f32 / 4.0;
                    painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(1.0, p.border));
                    let y = rect.top() + rect.height() * i as f32 / 4.0;
                    painter.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], Stroke::new(1.0, p.border));
                }
                let to_pos = |x: f32, y: f32| egui::pos2(rect.left() + x.clamp(0.0, 1.0) * rect.width(), rect.top() + y.clamp(0.0, 1.0) * rect.height());
                if let Some((x, y)) = own {
                    let pos = to_pos(x, y);
                    painter.circle_filled(pos, 6.0, p.accent);
                    painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, "This PC", egui::FontId::proportional(11.0), p.text);
                }
                let cols = [Color32::from_rgb(0x30, 0xd1, 0x58), Color32::from_rgb(0xff, 0x9f, 0x0a), Color32::from_rgb(0xbf, 0x5a, 0xf2), Color32::from_rgb(0xff, 0x45, 0x3a)];
                for (i, (name, x, y, age)) in peers.iter().enumerate() {
                    let pos = to_pos(*x, *y);
                    let col = cols[i % cols.len()];
                    if *age <= 15 {
                        painter.circle_filled(pos, 6.0, col);
                        painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, format!("{} ({}s)", name, age), egui::FontId::proportional(11.0), p.text);
                    } else {
                        painter.circle_stroke(pos, 5.0, Stroke::new(1.0, p.faint));
                        painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, format!("{} (stale)", name), egui::FontId::proportional(11.0), p.faint);
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Accent dot = this computer. Peer dots update about once a second while their Share pointer position is on; stale markers fade after 15 s. Handoff (experimental) warps the remote pointer when your cursor is pushed against the left/right screen edge — the other computer must allow remote control.").size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        ui.columns(2, |cols| {
            // Consent on this computer
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.cursor.control_this"), Some("Whether the connected computer may move the mouse, click, scroll, press keys and type text here."));
                ui.add_space(4.0);
                let mut allow = self.data.settings.allow_remote_control;
                if theme::toggle(ui, &p, &mut allow, true) {
                    self.data.settings.allow_remote_control = allow;
                    self.net.set_allow_remote_control(allow);
                    self.data.push_activity("screen", if allow { "Remote control allowed" } else { "Remote control turned off" });
                    self.save();
                }
                ui.label(RichText::new(if self.data.settings.allow_remote_control { format!("{} — the connected computer can control mouse and keyboard here.", tr("ui.cursor.allowed")) } else { format!("{} — input from the connected computer is ignored.", tr("ui.cursor.blocked")) }).size(12.5).color(if self.data.settings.allow_remote_control { p.warn } else { p.muted }));
                ui.add_space(4.0);
                ui.label(RichText::new("Keys: typed text, Enter, Esc, Tab, arrows, Ctrl+A/C/V, Alt+Tab, F-keys. Incoming input is routed over the TLS peer session.").size(11.5).color(p.faint));
            });
            // Control the other computer
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.cursor.control_other"), Some("Send clicks, pointer moves, wheel, keys and typed text to the routed input computer."));
                ui.add_space(4.0);
                let mut ctl = self.remote_control;
                if theme::toggle(ui, &p, &mut ctl, true) {
                    self.remote_control = ctl;
                }
                ui.label(RichText::new(if self.remote_control { "Control remote is on — use the Screen page preview, touchpad-style clicks and key buttons." } else { "Off — turn on to interact with the remote preview on the Screen page." }).size(12.5).color(if self.remote_control { p.accent } else { p.muted }));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.cursor.open_screen"), false, false).clicked() { self.page = Page::Screen; }
                    if theme::button(ui, &p, tr("ui.cursor.open_routing"), false, false).clicked() { self.page = Page::Mesh; }
                    if !actives.is_empty() {
                        ui.label(RichText::new(format!("{} active link(s)", actives.len())).size(11.5).color(p.faint));
                    }
                });
                ui.label(RichText::new("Per-channel routing (files, terminal, input, Drive) is on the Mesh page. The tdv2 UDP lane, drag gestures and full multi-device cursor sharing remain planned.").size(11.5).color(p.faint));
            });
        });
    }
}
