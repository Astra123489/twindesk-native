// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Mesh (v0.4.5): topology overview + peer switching. Simultaneous N-peer mesh is still planned.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_mesh(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let actives = self.net.actives();
        let paired = self.net.paired();
        let discovered = self.net.discovered();
        let own_port = self.net.own_port();
        let mut connect_to: Option<String> = None;
        let mut pair_addr: Option<String> = None;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.mesh.title"), Some(tr("ui.mesh.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.mesh.badge_links"), p.good);
                    match self.udp_lane.as_ref().map(|l| l.stats()) {
                        Some(st) if st.enabled => { theme::badge(ui, &p, &tr("ui.mesh.lane_on").replace("{}", &st.port.to_string()), p.accent); }
                        _ => { theme::badge(ui, &p, tr("ui.mesh.lane_off"), p.faint); }
                    }
                    if theme::button(ui, &p, tr("ui.mesh.copy_summary"), false, false).clicked() {
                        let txt = format!("TwinDesk Native — Mesh desk\nThis computer: {} ({}:{})\nConnected peer: {}\nPaired: {}\nNearby: {}", self.data.settings.device_name, self.last_ip, own_port, active.as_ref().map(|a| format!("{} ({})", a.name, a.address)).unwrap_or_else(|| "none".into()), paired.len(), discovered.len());
                        self.copy_text(&txt, false);
                        self.toast(tr("ui.toast.desk_summary_copied").to_string());
                    }
                });
            });
            ui.add_space(6.0);
            ui.columns(3, |cols| {
                theme::card_frame(&p).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr("ui.mesh.this_pc")).size(10.5).color(p.faint).strong());
                    ui.label(theme::strong(self.data.settings.device_name.clone(), 17.0, p.text));
                    ui.label(RichText::new(format!("{}:{} · {}", self.last_ip, own_port, self.paths.profile)).size(11.5).color(p.muted));
                });
                theme::card_frame(&p).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr("ui.mesh.connected_peer")).size(10.5).color(p.faint).strong());
                    match &active {
                        Some(a) => {
                            ui.label(theme::strong(a.name.clone(), 17.0, p.text));
                            ui.label(RichText::new(format!("{} · {}s", a.address, a.since.elapsed().as_secs())).size(11.5).color(p.muted));
                        }
                        None => {
                            ui.label(theme::strong(tr("ui.mesh.no_device"), 17.0, p.text));
                            ui.label(RichText::new(tr("ui.mesh.no_device_hint")).size(11.5).color(p.muted));
                        }
                    }
                });
                theme::card_frame(&p).show(&mut cols[2], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr("ui.mesh.on_desk")).size(10.5).color(p.faint).strong());
                    ui.label(theme::strong(tr("ui.mesh.paired_count").replace("{}", &paired.len().to_string()), 17.0, p.text));
                    ui.label(RichText::new(tr("ui.mesh.nearby_links").replacen("{}", &discovered.len().to_string(), 1).replacen("{}", &actives.len().to_string(), 1)).size(11.5).color(p.muted));
                });
            });
        });
        ui.add_space(12.0);

        if !actives.is_empty() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.mesh.active_title"), Some(tr("ui.mesh.active_sub")));
                if theme::button(ui, &p, tr("ui.mesh.copy_active"), false, false).clicked() {
                    let txt = actives.iter().map(|a| format!("{} — {}", a.name, a.address)).collect::<Vec<_>>().join("\n");
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.active_links_copied").to_string());
                }
                for a in &actives {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, p.good);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.horizontal(|ui| {
                                ui.label(theme::strong(a.name.clone(), 13.5, p.text));
                                if active.as_ref().map(|x| x.id == a.id).unwrap_or(false) { theme::badge(ui, &p, tr("ui.mesh.primary"), p.accent); }
                                if self.target_peer().map(|t| t.id == a.id).unwrap_or(false) { theme::badge(ui, &p, tr("ui.mesh.target"), p.good); }
                            });
                            ui.label(RichText::new(tr("ui.mesh.connected_secs").replacen("{}", &a.address, 1).replacen("{}", &a.since.elapsed().as_secs().to_string(), 1)).size(11.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::button(ui, &p, tr("ui.mesh.disconnect"), false, true).clicked() { self.net.disconnect_peer(&a.id); }
                            if !self.target_peer().map(|t| t.id == a.id).unwrap_or(false) && theme::small_button(ui, &p, tr("ui.mesh.target_btn")).clicked() {
                                self.target_peer = Some(a.id.clone());
                                self.toast(tr("ui.toast.target_set").replacen("{}", &a.name, 1));
                            }
                        });
                    });
                }
            });
            ui.add_space(12.0);
        }

        if !actives.is_empty() {
            let mut route_changed = false;
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.mesh.routing_title"), Some(tr("ui.mesh.routing_sub")));
                for (label, channel, what) in [
                    (tr("ui.mesh.ch_files"), "files", tr("ui.mesh.ch_files_hint")),
                    (tr("ui.mesh.ch_terminal"), "terminal", tr("ui.mesh.ch_terminal_hint")),
                    (tr("ui.mesh.ch_input"), "input", tr("ui.mesh.ch_input_hint")),
                    (tr("ui.mesh.ch_drive"), "drive", tr("ui.mesh.ch_drive_hint")),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(label).size(12.5).color(p.text).strong()).on_hover_text(what);
                        ui.add_space(6.0);
                        let current = self.route_setting(channel).to_string();
                        let auto_sel = current.is_empty();
                        let auto_btn = egui::Button::new(RichText::new(tr("ui.mesh.auto")).size(12.0).color(if auto_sel { p.on_accent } else { p.text }).strong())
                            .fill(if auto_sel { p.accent } else { p.card_hi })
                            .stroke(if auto_sel { Stroke::NONE } else { Stroke::new(1.0, p.border) })
                            .corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 26.0));
                        if ui.add(auto_btn).clicked() && !auto_sel {
                            self.set_route_setting(channel, "");
                            route_changed = true;
                        }
                        for a in &actives {
                            let sel = current == a.id;
                            let btn = egui::Button::new(RichText::new(a.name.clone()).size(12.0).color(if sel { p.on_accent } else { p.text }).strong())
                                .fill(if sel { p.accent } else { p.card_hi })
                                .stroke(if sel { Stroke::NONE } else { Stroke::new(1.0, p.border) })
                                .corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 26.0));
                            if ui.add(btn).clicked() && !sel {
                                self.set_route_setting(channel, &a.id);
                                route_changed = true;
                            }
                        }
                        let resolved = crate::net::resolve_route(&actives, &current, self.target_peer.as_deref()).map(|x| x.name.clone()).unwrap_or_default();
                        if !resolved.is_empty() {
                            theme::badge(ui, &p, &format!("→ {}", resolved.to_uppercase()), p.accent);
                        }
                    });
                    ui.add_space(2.0);
                }
                ui.label(RichText::new(tr("ui.mesh.override_note")).size(11.5).color(p.faint));
            });
            if route_changed {
                self.data.push_activity_key("multi", "ui.act.routing_updated", &[]);
                self.save();
            }
            ui.add_space(12.0);
        }

        if !actives.is_empty() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        theme::section_title(ui, &p, tr("ui.mesh.pointer_title"), Some(tr("ui.mesh.pointer_sub")));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        let mut sp = self.data.settings.share_pointer;
                        if theme::toggle(ui, &p, &mut sp, true) {
                            self.data.settings.share_pointer = sp;
                            self.data.push_activity_key("multi", if sp { "ui.act.pointer_share_on" } else { "ui.act.pointer_share_off" }, &[]);
                            self.save();
                        }
                        ui.label(RichText::new(tr("ui.mesh.share_pointer")).size(12.5).color(p.text));
                        ui.add_space(8.0);
                        let mut ph = self.data.settings.pointer_handoff;
                        if theme::toggle(ui, &p, &mut ph, true) {
                            self.data.settings.pointer_handoff = ph;
                            self.pointer_handoff.store(ph, std::sync::atomic::Ordering::Relaxed);
                            self.data.push_activity_key("multi", if ph { "ui.act.handoff_on" } else { "ui.act.handoff_off" }, &[]);
                            self.save();
                        }
                        ui.label(RichText::new(tr("ui.mesh.handoff")).size(12.5).color(p.text));
                    });
                });
                ui.add_space(6.0);
                let map_w = (ui.available_width() - 4.0).min(760.0);
                let map_h = (map_w * 9.0 / 16.0).max(170.0);
                let own = crate::platform::cursor_pos_norm();
                let peers: Vec<(String, f32, f32, u64)> = self.peer_pointers.iter().map(|(n, (x, y, t))| (n.clone(), *x, *y, t.elapsed().as_secs())).collect();
                let mut peers = peers;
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
                        painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, tr("ui.mesh.this_pc_dot"), egui::FontId::proportional(11.0), p.text);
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
                            painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, tr("ui.mesh.stale").replace("{}", name), egui::FontId::proportional(11.0), p.faint);
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new(tr("ui.mesh.pointer_note")).size(11.5).color(p.faint));
            });
            ui.add_space(12.0);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.mesh.paired_title"), Some(tr("ui.mesh.paired_sub")));
            if !paired.is_empty() && theme::button(ui, &p, tr("ui.mesh.copy_paired"), false, false).clicked() {
                let txt = paired.iter().map(|x| format!("{} — {}", x.name, x.endpoint())).collect::<Vec<_>>().join("\n");
                self.copy_text(&txt, false);
                self.toast(tr("ui.toast.paired_copied").to_string());
            }
            if paired.is_empty() {
                ui.label(RichText::new(tr("ui.mesh.no_paired")).size(13.0).color(p.muted));
                if theme::button(ui, &p, tr("ui.mesh.go_connect"), true, false).clicked() {
                    self.page = Page::Connection;
                }
            }
            for peer in &paired {
                let is_active = active.as_ref().map(|a| a.id == peer.id).unwrap_or(false);
                egui::Frame::new().fill(if is_active { p.accent_soft } else { p.inset }).stroke(Stroke::new(1.0, if is_active { p.accent.linear_multiply(0.5) } else { p.border })).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (dot, col) = if is_active { ("●", p.good) } else { ("○", p.faint) };
                        ui.label(RichText::new(dot).size(13.0).color(col));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.horizontal(|ui| {
                                ui.label(theme::strong(peer.name.clone(), 13.5, p.text));
                                if is_active { theme::badge(ui, &p, tr("ui.mesh.active_badge"), p.good); }
                                if !peer.cert_fp.is_empty() { theme::badge(ui, &p, tr("ui.mesh.pinned"), p.faint); }
                            });
                            ui.label(RichText::new(tr("ui.dev.paired_at").replacen("{}", peer.endpoint().as_str(), 1).replacen("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, peer.paired_at), 1)).size(11.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if is_active {
                                if theme::button(ui, &p, tr("ui.mesh.disconnect"), false, true).clicked() { self.net.disconnect_peer(&peer.id); }
                            } else if theme::button(ui, &p, tr("ui.mesh.connect"), true, false).clicked() {
                                connect_to = Some(peer.endpoint());
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
        });
        ui.add_space(12.0);

        if !discovered.is_empty() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.mesh.nearby_title"), None);
                if theme::button(ui, &p, tr("ui.mesh.copy_nearby"), false, false).clicked() {
                    let txt = discovered.iter().filter(|d| !paired.iter().any(|x| x.id == d.id)).map(|d| format!("{} — {}:{}", d.name, d.address, d.tcp_port)).collect::<Vec<_>>().join("\n");
                    if txt.is_empty() { self.toast(tr("ui.toast.nothing_nearby").to_string()); } else { self.copy_text(&txt, false); self.toast(tr("ui.toast.nearby_copied").to_string()); }
                }
                for d in discovered.iter().filter(|d| !paired.iter().any(|x| x.id == d.id)) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("◇").size(13.0).color(p.warn));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(theme::strong(d.name.clone(), 13.5, p.text));
                            ui.label(RichText::new(format!("{}:{} · {}", d.address, d.tcp_port, if d.pairing { "pairing mode on" } else { "pairing off" })).size(11.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::button(ui, &p, tr("ui.mesh.pair_btn"), false, false).clicked() {
                                pair_addr = Some(format!("{}:{}", d.address, d.tcp_port));
                            }
                        });
                    });
                }
            });
            ui.add_space(12.0);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.mesh.cat_title"), Some(tr("ui.mesh.cat_sub")));
            for line in [
                tr("ui.mesh.cat_1"),
                tr("ui.mesh.cat_2"),
                tr("ui.mesh.cat_3"),
                tr("ui.mesh.cat_4"),
                tr("ui.mesh.cat_5"),
                tr("ui.mesh.cat_6"),
                tr("ui.mesh.cat_7"),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.muted)).wrap());
                });
            }
        });

        if let Some(addr) = connect_to {
            self.connect_addr = addr;
            self.connect_code.clear();
            self.connect_msg = Some((true, tr("ui.st.connecting").to_string()));
            self.net.connect(&self.connect_addr.clone(), None);
            self.toast(tr("ui.st.t.connecting").to_string());
        }
        if let Some(addr) = pair_addr {
            self.connect_addr = addr;
            self.page = Page::Connection;
        }
        let _ = Color32::WHITE;
    }
}
