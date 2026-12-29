// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Mesh (v0.4.5): topology overview + peer switching. Simultaneous N-peer mesh is still planned.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_mesh(&mut self, ui: &mut Ui) {
        let p = self.p;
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
                    theme::section_title(ui, &p, "Mesh", Some("Every computer on one desk: simultaneous TLS links, broadcast clipboard/Drop/screen/ReZume and a per-channel routing table for files, remote terminal, remote input and Drive sync."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, "SIMULTANEOUS LINKS · ROUTING", p.good);
                    match self.udp_lane.as_ref().map(|l| l.stats()) {
                        Some(st) if st.enabled => { theme::badge(ui, &p, &format!("TDV2 UDP LANE · UDP {}", st.port), p.accent); }
                        _ => { theme::badge(ui, &p, "TDV2 UDP LANE OFF", p.faint); }
                    }
                    if theme::button(ui, &p, "Copy desk summary", false, false).clicked() {
                        let txt = format!("TwinDesk Native — Mesh desk\nThis computer: {} ({}:{})\nConnected peer: {}\nPaired: {}\nNearby: {}", self.data.settings.device_name, self.last_ip, own_port, active.as_ref().map(|a| format!("{} ({})", a.name, a.address)).unwrap_or_else(|| "none".into()), paired.len(), discovered.len());
                        self.copy_text(&txt, false);
                        self.toast("Desk summary copied");
                    }
                });
            });
            ui.add_space(6.0);
            ui.columns(3, |cols| {
                theme::card_frame(&p).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("THIS COMPUTER").size(10.5).color(p.faint).strong());
                    ui.label(theme::strong(self.data.settings.device_name.clone(), 17.0, p.text));
                    ui.label(RichText::new(format!("{}:{} · {}", self.last_ip, own_port, self.paths.profile)).size(11.5).color(p.muted));
                });
                theme::card_frame(&p).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("CONNECTED PEER").size(10.5).color(p.faint).strong());
                    match &active {
                        Some(a) => {
                            ui.label(theme::strong(a.name.clone(), 17.0, p.text));
                            ui.label(RichText::new(format!("{} · {}s", a.address, a.since.elapsed().as_secs())).size(11.5).color(p.muted));
                        }
                        None => {
                            ui.label(theme::strong("No device", 17.0, p.text));
                            ui.label(RichText::new("Connect a paired computer below").size(11.5).color(p.muted));
                        }
                    }
                });
                theme::card_frame(&p).show(&mut cols[2], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("ON THIS DESK").size(10.5).color(p.faint).strong());
                    ui.label(theme::strong(format!("{} paired", paired.len()), 17.0, p.text));
                    ui.label(RichText::new(format!("{} nearby · {} active link{}", discovered.len(), actives.len(), if actives.len() == 1 { "" } else { "s" })).size(11.5).color(p.muted));
                });
            });
        });
        ui.add_space(12.0);

        if !actives.is_empty() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, "Active links", Some("Simultaneous TLS sessions. Clipboard, images, Drop, screen frames and ReZume broadcast to all of them; files, remote terminal, remote input and Drive sync follow the routing table below."));
                if theme::button(ui, &p, "Copy active links", false, false).clicked() {
                    let txt = actives.iter().map(|a| format!("{} — {}", a.name, a.address)).collect::<Vec<_>>().join("\n");
                    self.copy_text(&txt, false);
                    self.toast("Active links copied");
                }
                for a in &actives {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, p.good);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.horizontal(|ui| {
                                ui.label(theme::strong(a.name.clone(), 13.5, p.text));
                                if active.as_ref().map(|x| x.id == a.id).unwrap_or(false) { theme::badge(ui, &p, "PRIMARY", p.accent); }
                                if self.target_peer().map(|t| t.id == a.id).unwrap_or(false) { theme::badge(ui, &p, "TARGET", p.good); }
                            });
                            ui.label(RichText::new(format!("{} · connected {}s", a.address, a.since.elapsed().as_secs())).size(11.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::button(ui, &p, "Disconnect", false, true).clicked() { self.net.disconnect_peer(&a.id); }
                            if !self.target_peer().map(|t| t.id == a.id).unwrap_or(false) && theme::small_button(ui, &p, "Target").clicked() {
                                self.target_peer = Some(a.id.clone());
                                self.toast(format!("Target set to {}", a.name));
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
                theme::section_title(ui, &p, "Routing", Some("Choose which connected computer receives files, remote terminal commands, remote input and Drive sync. Auto falls back to the global target and then the primary link. Clipboard, images, Drop, screen frames and ReZume still go to every connected computer."));
                for (label, channel, what) in [
                    ("Files & Flick", "files", "Send button, Flick, Send folder, Shared folders and Drive push"),
                    ("Remote terminal", "terminal", "Terminal → Remote commands"),
                    ("Remote input", "input", "Screen → Control remote clicks, wheel and typed text"),
                    ("Drive sync", "drive", "Sync now and auto-sync manifest exchange"),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(label).size(12.5).color(p.text).strong()).on_hover_text(what);
                        ui.add_space(6.0);
                        let current = self.route_setting(channel).to_string();
                        let auto_sel = current.is_empty();
                        let auto_btn = egui::Button::new(RichText::new("Auto").size(12.0).color(if auto_sel { p.on_accent } else { p.text }).strong())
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
                ui.label(RichText::new("Overrides are saved in settings; if a routed computer disconnects the channel falls back automatically.").size(11.5).color(p.faint));
            });
            if route_changed {
                self.data.push_activity("multi", "Routing updated");
                self.save();
            }
            ui.add_space(12.0);
        }

        if !actives.is_empty() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        theme::section_title(ui, &p, "Pointer map", Some("Where each connected computer's cursor is right now, normalised over its primary screen. Positions are shared only while Share pointer position is on. Handoff at edges (experimental) warps the remote pointer when your cursor is pushed against the left/right screen edge — the other computer must allow remote control."));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        let mut sp = self.data.settings.share_pointer;
                        if theme::toggle(ui, &p, &mut sp, true) {
                            self.data.settings.share_pointer = sp;
                            self.data.push_activity("multi", if sp { "Pointer position sharing on" } else { "Pointer position sharing off" });
                            self.save();
                        }
                        ui.label(RichText::new("Share pointer position").size(12.5).color(p.text));
                        ui.add_space(8.0);
                        let mut ph = self.data.settings.pointer_handoff;
                        if theme::toggle(ui, &p, &mut ph, true) {
                            self.data.settings.pointer_handoff = ph;
                            self.pointer_handoff.store(ph, std::sync::atomic::Ordering::Relaxed);
                            self.data.push_activity("multi", if ph { "Pointer handoff on (experimental)" } else { "Pointer handoff off" });
                            self.save();
                        }
                        ui.label(RichText::new("Handoff at edges").size(12.5).color(p.text));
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
                ui.label(RichText::new("Accent dot = this computer. Peer dots update about once a second while their Share pointer position is on; stale markers fade after 15 s.").size(11.5).color(p.faint));
            });
            ui.add_space(12.0);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Paired computers", Some("Connect any paired computer. Multiple simultaneous links are supported; clipboard/Drop broadcast to all, files/remote/input/Drive follow the routing table."));
            if !paired.is_empty() && theme::button(ui, &p, "Copy paired list", false, false).clicked() {
                let txt = paired.iter().map(|x| format!("{} — {}", x.name, x.endpoint())).collect::<Vec<_>>().join("\n");
                self.copy_text(&txt, false);
                self.toast("Paired list copied");
            }
            if paired.is_empty() {
                ui.label(RichText::new("No paired computers yet. Pair one from Connection first.").size(13.0).color(p.muted));
                if theme::button(ui, &p, "Go to Connection", true, false).clicked() {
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
                                if is_active { theme::badge(ui, &p, "ACTIVE", p.good); }
                                if !peer.cert_fp.is_empty() { theme::badge(ui, &p, "PINNED", p.faint); }
                            });
                            ui.label(RichText::new(format!("{} · paired {}", peer.endpoint(), crate::services::i18n_time::fmt_ago(&self.data.settings.language, peer.paired_at))).size(11.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if is_active {
                                if theme::button(ui, &p, "Disconnect", false, true).clicked() { self.net.disconnect_peer(&peer.id); }
                            } else if theme::button(ui, &p, "Connect", true, false).clicked() {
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
                theme::section_title(ui, &p, "Nearby, not paired", None);
                if theme::button(ui, &p, "Copy nearby", false, false).clicked() {
                    let txt = discovered.iter().filter(|d| !paired.iter().any(|x| x.id == d.id)).map(|d| format!("{} — {}:{}", d.name, d.address, d.tcp_port)).collect::<Vec<_>>().join("\n");
                    if txt.is_empty() { self.toast("Nothing nearby"); } else { self.copy_text(&txt, false); self.toast("Nearby devices copied"); }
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
                            if theme::button(ui, &p, "Pair…", false, false).clicked() {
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
            theme::section_title(ui, &p, "What full Mesh adds (catalogue)", Some("From upstream Multi-device. None of these run in the native app yet."));
            for line in [
                "Simultaneous connections to several computers with no hub in the middle",
                "One mouse map across every monitor; pointer jumps between any devices",
                "One clipboard and one notification pool across all connected devices",
                "Pair once, join all: a new device meets the rest automatically",
                "Per-device sharing matrix (sound, microphone, camera, clipboard, notifications, files)",
                "Jump shortcuts (2–4 keys) straight to any device; mesh managers that lock/sleep/restart with on-device consent",
                "Up to ten virtual displays and screens routed to several devices",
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
            self.connect_msg = Some((true, "Connecting…".into()));
            self.net.connect(&self.connect_addr.clone(), None);
            self.toast("Connecting to paired computer");
        }
        if let Some(addr) = pair_addr {
            self.connect_addr = addr;
            self.page = Page::Connection;
        }
        let _ = Color32::WHITE;
    }
}
