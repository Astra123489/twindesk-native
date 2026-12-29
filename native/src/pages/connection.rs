// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui, Vec2};

enum Act {
    Connect(String, Option<String>),
    Forget(String),
    Fill(String),
}

impl TwinDeskApp {
    pub(crate) fn page_connection(&mut self, ui: &mut Ui) {
        let p = self.p;
        let own_port = self.net.own_port();
        let pairing_code = self.net.pairing_code();
        let paired = self.net.paired();
        let discovered = self.net.discovered();
        let active = self.net.active();
        let mut acts: Vec<Act> = Vec::new();

        // Compatibility warning
        egui::Frame::new().fill(Color32::from_rgba_unmultiplied(p.warn.r(), p.warn.g(), p.warn.b(), 22)).stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(p.warn.r(), p.warn.g(), p.warn.b(), 90))).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Native protocol v1 — TLS, prototype compatibility").size(13.0).color(p.warn).strong());
            ui.label(RichText::new("Sessions are now encrypted with TLS 1.2/1.3 (rustls, self-signed certificate per installation). A client pins the peer certificate on first connection and rejects a changed certificate. The host still identifies a peer by device ID + pairing code. This works between TwinDesk Native instances only — upstream Electron, phone apps and TwinDesk Web are not compatible yet.").size(12.5).color(p.text));
        });
        ui.add_space(12.0);

        if let Some(err) = self.net.bind_error() {
            ui.label(RichText::new(format!("⚠ {err}")).size(12.5).color(p.warn));
            ui.add_space(6.0);
        }
        if let Some(err) = self.net.discovery_error() {
            ui.label(RichText::new(format!("⚠ {err}")).size(12.5).color(p.warn));
            ui.add_space(6.0);
        }

        // This computer
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "This computer", Some("Give this address to the other computer, or connect to theirs."));
            theme::kv(ui, &p, "Name", &self.data.settings.device_name.clone());
            theme::kv(ui, &p, "Address", &format!("{}:{}", self.last_ip, own_port));
            theme::kv(ui, &p, "Device ID", &self.data.device_id.clone());
            theme::kv(ui, &p, "LAN discovery", if self.data.settings.discovery_enabled { "On (UDP broadcast)" } else { "Off" });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, "Copy address", true, false).clicked() {
                    self.copy_address();
                }
                if theme::button(ui, &p, "Copy device ID", false, false).clicked() {
                    let id = self.data.device_id.clone();
                    self.copy_text(&id, false);
                    self.toast("Device ID copied");
                }
                if theme::button(ui, &p, "Copy my endpoint", false, false).clicked() {
                    let ep = format!("{}:{}", self.last_ip, self.net.own_port());
                    self.copy_text(&ep, false);
                    self.toast("Endpoint copied");
                }
                if theme::button(ui, &p, "Copy network", false, false).clicked() {
                    let txt = format!("TwinDesk Native network\nIP: {}\nTCP: {}\nUDP discovery: {} ({})\nProfile: {}", self.last_ip, self.net.own_port(), self.data.settings.udp_port, if self.data.settings.discovery_enabled { "on" } else { "off" }, self.paths.profile);
                    self.copy_text(&txt, false);
                    self.toast("Network info copied");
                }
                if theme::button(ui, &p, "Copy pairing state", false, false).clicked() {
                    let txt = format!("Allow pairing: {}", if self.allow_pairing { "on" } else { "off" });
                    self.copy_text(&txt, false);
                    self.toast("Pairing state copied");
                }
                if theme::button(ui, &p, "Copy ports", false, false).clicked() {
                    let txt = format!("TCP {} · UDP {}", self.net.own_port(), self.data.settings.udp_port);
                    self.copy_text(&txt, false);
                    self.toast("Ports copied");
                }
                if theme::button(ui, &p, "Copy discovery", false, false).clicked() {
                    let txt = format!("UDP {} · discovery {} · pairing {}", self.data.settings.udp_port, if self.data.settings.discovery_enabled { "on" } else { "off" }, if self.allow_pairing { "on" } else { "off" });
                    self.copy_text(&txt, false);
                    self.toast("Discovery info copied");
                }
                let mut disc = self.data.settings.discovery_enabled;
                if theme::toggle(ui, &p, &mut disc, true) {
                    self.data.settings.discovery_enabled = disc;
                    self.net.set_discovery(disc);
                    self.save();
                }
                ui.label(RichText::new("Discovery").size(12.5).color(p.muted));
            });
        });
        ui.add_space(12.0);

        // Pairing mode
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Pairing mode", Some("Turn this on, then enter the 6-digit code on the other computer under Connect by address."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.allow_pairing;
                    if theme::toggle(ui, &p, &mut on, true) {
                        if on { self.allow_pairing_on(); } else { self.allow_pairing_off(); }
                    }
                });
            });
            if let Some(code) = pairing_code {
                ui.add_space(6.0);
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::same(14)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("PAIRING CODE").size(10.5).color(p.faint).strong());
                            ui.label(RichText::new(code.chars().map(|c| c.to_string()).collect::<Vec<_>>().join("  ")).size(34.0).color(p.text).strong().monospace());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::button(ui, &p, "New code", false, false).clicked() {
                                self.allow_pairing_on();
                            }
                            if theme::button(ui, &p, "Copy code", false, false).clicked() {
                                let c = code.clone();
                                self.copy_text(&c, false);
                                self.toast("Pairing code copied");
                            }
                        });
                    });
                });
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Waiting for a computer to connect to {}:{} …", self.last_ip, own_port)).size(12.0).color(p.muted));
            } else {
                ui.add_space(4.0);
                ui.label(RichText::new("Pairing mode is off. Paired computers can still reconnect to you at any time.").size(12.5).color(p.muted));
            }
        });
        ui.add_space(12.0);

        // Connect by address
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Connect by address", Some("Enter the other computer's address, e.g. 192.168.1.20:47801. If it is in pairing mode, enter its 6-digit code too."));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.connect_addr).hint_text("192.168.1.20:47801").desired_width(300.0).margin(Margin::symmetric(10, 8)));
                ui.add(egui::TextEdit::singleline(&mut self.connect_code).hint_text("6-digit code (if pairing)").desired_width(180.0).margin(Margin::symmetric(10, 8)));
                let addr = self.connect_addr.trim().to_string();
                let code = self.connect_code.trim().to_string();
                if theme::button(ui, &p, "Connect", true, false).clicked() {
                    if addr.is_empty() {
                        self.connect_msg = Some((false, "Type the other computer's address first".into()));
                    } else {
                        self.connect_msg = Some((true, "Connecting…".into()));
                        acts.push(Act::Connect(addr, if code.is_empty() { None } else { Some(code) }));
                    }
                }
            });
            if let Some((ok, msg)) = &self.connect_msg {
                ui.add_space(4.0);
                ui.label(RichText::new(msg).size(12.5).color(if *ok { p.good } else { p.bad }));
            }
        });
        ui.add_space(12.0);

        // Nearby
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Found nearby", Some("Native TwinDesk computers announcing themselves on this network."));
            if discovered.is_empty() {
                ui.label(RichText::new("No nearby native devices yet. Make sure both computers are on the same LAN and discovery is on — or connect by address above.").size(13.0).color(p.muted));
            }
            for d in &discovered {
                let is_paired = paired.iter().any(|x| x.id == d.id);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, if is_paired { p.good } else { p.warn });
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(theme::strong(d.name.clone(), 13.5, p.text));
                        ui.label(RichText::new(format!("{}:{} · {} · {}", d.address, d.tcp_port, d.platform, if d.pairing { "pairing mode on" } else { "pairing off" })).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_paired {
                            if theme::button(ui, &p, "Connect", true, false).clicked() {
                                acts.push(Act::Connect(format!("{}:{}", d.address, d.tcp_port), None));
                            }
                        } else if theme::button(ui, &p, "Use address", false, false).clicked() {
                            acts.push(Act::Fill(format!("{}:{}", d.address, d.tcp_port)));
                        }
                    });
                });
            }
        });
        ui.add_space(12.0);

        // Paired
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, "Paired computers", None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !paired.is_empty() && theme::button(ui, &p, "Copy list", false, false).clicked() {
                        let txt = paired.iter().map(|x| format!("{} — {}", x.name, x.endpoint())).collect::<Vec<_>>().join("\n");
                        self.copy_text(&txt, false);
                        self.toast("Paired list copied");
                    }
                    if !paired.is_empty() && theme::button(ui, &p, "Copy endpoints", false, false).clicked() {
                        let txt = paired.iter().map(|x| x.endpoint()).collect::<Vec<_>>().join("\n");
                        self.copy_text(&txt, false);
                        self.toast("Paired endpoints copied");
                    }
                });
            });
            if paired.is_empty() {
                ui.label(RichText::new("No paired computers yet.").size(13.0).color(p.muted));
            }
            for peer in &paired {
                let is_active = active.as_ref().map(|a| a.id == peer.id).unwrap_or(false);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.horizontal(|ui| {
                            ui.label(theme::strong(peer.name.clone(), 13.5, p.text));
                            if is_active { theme::badge(ui, &p, "CONNECTED", p.good); }
                        });
                        ui.label(RichText::new(format!("{} · paired {}", peer.endpoint(), crate::services::i18n_time::fmt_ago(&self.data.settings.language, peer.paired_at))).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, "Forget", false, true).clicked() {
                            acts.push(Act::Forget(peer.id.clone()));
                        }
                        if is_active {
                            if theme::button(ui, &p, "Disconnect", false, false).clicked() {
                                self.net.disconnect_peer(&peer.id);
                            }
                        } else if theme::button(ui, &p, "Connect", true, false).clicked() {
                            acts.push(Act::Connect(peer.endpoint(), None));
                        }
                    });
                });
            }
        });
        ui.add_space(12.0);

        ui.horizontal(|ui| {
            if theme::button(ui, &p, "← Back to Home", false, false).clicked() {
                self.page = Page::Home;
            }
        });

        for act in acts {
            match act {
                Act::Connect(addr, code) => {
                    self.connect_addr = addr.clone();
                    if code.is_some() {
                        self.connect_msg = Some((true, "Connecting and pairing…".into()));
                    } else {
                        self.connect_msg = Some((true, "Connecting…".into()));
                    }
                    self.net.connect(&addr, code);
                }
                Act::Forget(id) => {
                    let list = self.net.forget(&id);
                    self.data.peers = list;
                    self.data.push_activity("connection", "Forgot a paired computer");
                    self.save();
                    self.toast("Paired computer forgotten");
                }
                Act::Fill(addr) => {
                    self.connect_addr = addr;
                    self.connect_msg = None;
                }
            }
        }
    }
}
