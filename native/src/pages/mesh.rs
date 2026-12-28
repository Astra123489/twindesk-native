// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Mesh (v0.4.5): topology overview + peer switching. Simultaneous N-peer mesh is still planned.
use crate::app::TwinDeskApp;
use crate::model::*;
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
                    theme::section_title(ui, &p, "Mesh", Some("Every computer on one desk. This page is the multi-device overview today: it shows the desk and switches which paired computer is connected. Simultaneous N-peer sessions are still planned."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, "TOPOLOGY · ONE PEER AT A TIME", p.warn);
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
                theme::section_title(ui, &p, "Active links", Some("Simultaneous TLS sessions. Clipboard, images, Drop, screen frames and ReZume broadcast to all of them; files, remote terminal and input use the first (primary) link."));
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

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Paired computers", Some("Connect any paired computer. Multiple simultaneous links are supported; clipboard/Drop broadcast to all, files/remote use the primary link."));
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
                            ui.label(RichText::new(format!("{} · paired {}", peer.endpoint(), fmt_ago(peer.paired_at))).size(11.5).color(p.muted));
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
