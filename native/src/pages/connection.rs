// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui, Vec2};

enum Act {
    Connect(String, Option<String>),
    Forget(String),
    Fill(String),
    UpstreamPair(bool, String),
    UpstreamForget(String),
}

impl TwinDeskApp {
    pub(crate) fn page_connection(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let own_port = self.net.own_port();
        let pairing_code = self.net.pairing_code();
        let paired = self.net.paired();
        let discovered = self.net.discovered();
        let active = self.net.active();
        let mut acts: Vec<Act> = Vec::new();

        // Electron Connection layout: in-page section nav (170 px) + the open section on the right.
        let csecs = [
            (0usize, tr("ui.conn.nearby_title")),
            (1, tr("ui.conn.paired_title")),
            (2, tr("ui.conn.pairing_title")),
            (3, tr("ui.conn.this_pc_title")),
            (4, tr("ui.conn.android_title")),
        ];
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            ui.allocate_ui_with_layout(Vec2::new(170.0, 560.0), Layout::top_down(Align::LEFT), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (id, label) in csecs {
                    if theme::section_link(ui, &p, label, self.conn_section == id).clicked() {
                        self.conn_section = id;
                    }
                }
            });
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());

        // Compatibility warning
        theme::note(ui, &p, p.warn, tr("ui.conn.proto_title"), tr("ui.conn.proto_body"));
        ui.add_space(16.0);

        if let Some(err) = self.net.bind_error() {
            ui.label(RichText::new(format!("⚠ {err}")).size(12.5).color(p.warn));
            ui.add_space(6.0);
        }
        if let Some(err) = self.net.discovery_error() {
            ui.label(RichText::new(format!("⚠ {err}")).size(12.5).color(p.warn));
            ui.add_space(6.0);
        }
        ui.horizontal_wrapped(|ui| {
            if theme::button(ui, &p, tr("ui.diag.copy_firewall"), false, false).on_hover_text(tr("ui.diag.firewall_hint")).clicked() {
                let txt = crate::services::shell_integration::firewall_script(self.data.settings.udp_port, self.data.settings.tcp_port, self.data.settings.udp_lane_port);
                self.copy_text(&txt, false);
                self.toast(tr("ui.toast.fw_copied").to_string());
            }
        });
        ui.add_space(4.0);

        if self.conn_section == 3 {
        // This computer
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.conn.this_pc_title"), Some(tr("ui.conn.this_pc_sub")));
            theme::kv(ui, &p, tr("ui.conn.kv_name"), &self.data.settings.device_name.clone());
            theme::kv(ui, &p, tr("ui.conn.kv_address"), &format!("{}:{}", self.last_ip, own_port));
            theme::kv(ui, &p, tr("ui.conn.kv_device_id"), &self.data.device_id.clone());
            theme::kv(ui, &p, tr("ui.conn.kv_discovery"), if self.data.settings.discovery_enabled { tr("ui.conn.disc_on") } else { tr("ui.conn.disc_off") });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.conn.copy_address"), true, false).clicked() {
                    self.copy_address();
                }
                if theme::button(ui, &p, tr("ui.conn.copy_device_id"), false, false).clicked() {
                    let id = self.data.device_id.clone();
                    self.copy_text(&id, false);
                    self.toast(tr("ui.toast.device_id_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.conn.copy_endpoint"), false, false).clicked() {
                    let ep = format!("{}:{}", self.last_ip, self.net.own_port());
                    self.copy_text(&ep, false);
                    self.toast(tr("ui.toast.endpoint_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.conn.copy_network"), false, false).clicked() {
                    let txt = format!("TwinDesk Native network\nIP: {}\nTCP: {}\nUDP discovery: {} ({})\nProfile: {}", self.last_ip, self.net.own_port(), self.data.settings.udp_port, if self.data.settings.discovery_enabled { "on" } else { "off" }, self.paths.profile);
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.netinfo_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.conn.copy_pairing_state"), false, false).clicked() {
                    let txt = format!("Allow pairing: {}", if self.allow_pairing { "on" } else { "off" });
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.pairstate_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.conn.copy_ports"), false, false).clicked() {
                    let txt = format!("TCP {} · UDP {}", self.net.own_port(), self.data.settings.udp_port);
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.ports_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.conn.copy_discovery"), false, false).clicked() {
                    let txt = format!("UDP {} · discovery {} · pairing {}", self.data.settings.udp_port, if self.data.settings.discovery_enabled { "on" } else { "off" }, if self.allow_pairing { "on" } else { "off" });
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.discovery_copied").to_string());
                }
                let mut disc = self.data.settings.discovery_enabled;
                if theme::toggle(ui, &p, &mut disc, true) {
                    self.data.settings.discovery_enabled = disc;
                    self.net.set_discovery(disc);
                    self.save();
                }
                ui.label(RichText::new(tr("ui.conn.discovery")).size(12.5).color(p.muted));
            });
        });
        ui.add_space(12.0);
        }

        if self.conn_section == 2 {
        // Pairing mode
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.conn.pairing_title"), Some(tr("ui.conn.pairing_sub")));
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
                            ui.label(RichText::new(tr("ui.conn.pairing_code_label")).size(10.5).color(p.faint).strong());
                            ui.label(RichText::new(code.chars().map(|c| c.to_string()).collect::<Vec<_>>().join("  ")).size(34.0).color(p.text).strong().monospace());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::button(ui, &p, tr("ui.conn.new_code"), false, false).clicked() {
                                self.allow_pairing_on();
                            }
                            if theme::button(ui, &p, tr("ui.conn.copy_code"), false, false).clicked() {
                                let c = code.clone();
                                self.copy_text(&c, false);
                                self.toast(tr("ui.toast.paircode_copied").to_string());
                            }
                        });
                    });
                });
                ui.add_space(4.0);
                ui.label(RichText::new(tr("ui.conn.waiting").replacen("{}", self.last_ip.as_str(), 1).replacen("{}", &own_port.to_string(), 1)).size(12.0).color(p.muted));
            } else {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(tr("ui.conn.pairing_off")).size(12.5).color(p.muted)).wrap());
            }
        });
        ui.add_space(12.0);
        }

        if self.conn_section == 0 {
        // Connect by address
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.conn.connect_title"), Some(tr("ui.conn.connect_sub")));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.connect_addr).hint_text(tr("ui.conn.addr_hint")).desired_width(300.0).margin(Margin::symmetric(10, 8)));
                ui.add(egui::TextEdit::singleline(&mut self.connect_code).hint_text(tr("ui.conn.code_hint")).desired_width(180.0).margin(Margin::symmetric(10, 8)));
                let addr = self.connect_addr.trim().to_string();
                let code = self.connect_code.trim().to_string();
                if theme::button(ui, &p, tr("ui.conn.connect"), true, false).clicked() {
                    if addr.is_empty() {
                        self.connect_msg = Some((false, tr("ui.conn.msg_type_addr").into()));
                    } else {
                        self.connect_msg = Some((true, tr("ui.conn.msg_connecting").into()));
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
        }

        if self.conn_section == 0 {
        // Nearby
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.conn.nearby_title"), Some(tr("ui.conn.nearby_sub")));
            if discovered.is_empty() {
                ui.add(egui::Label::new(RichText::new(tr("ui.conn.nearby_empty")).size(13.0).color(p.muted)).wrap());
            }
            for d in &discovered {
                let is_paired = paired.iter().any(|x| x.id == d.id);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, if is_paired { p.good } else { p.warn });
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(theme::strong(d.name.clone(), 13.5, p.text));
                        ui.label(RichText::new(format!("{}:{} · {} · {}", d.address, d.tcp_port, d.platform, if d.pairing { tr("ui.conn.pairing_on_short") } else { tr("ui.conn.pairing_off_short") })).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_paired {
                            if theme::button(ui, &p, tr("ui.conn.connect"), true, false).clicked() {
                                acts.push(Act::Connect(format!("{}:{}", d.address, d.tcp_port), None));
                            }
                        } else if theme::button(ui, &p, tr("ui.conn.use_address"), false, false).clicked() {
                            acts.push(Act::Fill(format!("{}:{}", d.address, d.tcp_port)));
                        }
                    });
                });
            }
        });
        ui.add_space(12.0);
        }

        if self.conn_section == 1 {
        // Paired
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, tr("ui.conn.paired_title"), None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !paired.is_empty() && theme::button(ui, &p, tr("ui.conn.copy_list"), false, false).clicked() {
                        let txt = paired.iter().map(|x| format!("{} — {}", x.name, x.endpoint())).collect::<Vec<_>>().join("\n");
                        self.copy_text(&txt, false);
                        self.toast(tr("ui.toast.paired_copied").to_string());
                    }
                    if !paired.is_empty() && theme::button(ui, &p, tr("ui.conn.copy_endpoints"), false, false).clicked() {
                        let txt = paired.iter().map(|x| x.endpoint()).collect::<Vec<_>>().join("\n");
                        self.copy_text(&txt, false);
                        self.toast(tr("ui.toast.paired_eps_copied").to_string());
                    }
                });
            });
            if paired.is_empty() {
                ui.label(RichText::new(tr("ui.conn.no_paired")).size(13.0).color(p.muted));
            }
            for peer in &paired {
                let is_active = active.as_ref().map(|a| a.id == peer.id).unwrap_or(false);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.horizontal(|ui| {
                            ui.label(theme::strong(peer.name.clone(), 13.5, p.text));
                            if is_active { theme::badge(ui, &p, tr("ui.conn.connected"), p.good); }
                        });
                        ui.label(RichText::new(tr("ui.dev.paired_at").replacen("{}", peer.endpoint().as_str(), 1).replacen("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, peer.paired_at), 1)).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, tr("ui.conn.forget"), false, true).clicked() {
                            acts.push(Act::Forget(peer.id.clone()));
                        }
                        if is_active {
                            if theme::button(ui, &p, tr("ui.conn.disconnect"), false, false).clicked() {
                                self.net.disconnect_peer(&peer.id);
                            }
                        } else if theme::button(ui, &p, tr("ui.conn.connect"), true, false).clicked() {
                            acts.push(Act::Connect(peer.endpoint(), None));
                        }
                    });
                });
            }
        });
        ui.add_space(12.0);
        }

        if self.conn_section == 4 {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.conn.android_title"), Some(tr("ui.conn.android_sub")));
                ui.add_space(8.0);
                let mut enabled = self.data.settings.upstream_android_enabled;
                if theme::toggle(ui, &p, &mut enabled, true) {
                    self.data.settings.upstream_android_enabled = enabled;
                    if let Some(u) = &self.upstream { u.set_enabled(enabled); }
                    self.save();
                }
                ui.label(RichText::new(tr("ui.conn.android_enable")).size(12.5).color(p.muted));
                ui.add_space(8.0);
                theme::note(ui, &p, p.accent, tr("ui.conn.android_title"), tr("ui.conn.android_hint"));
                ui.add_space(10.0);
                if let Some(u) = &self.upstream {
                    let st = u.status();
                    theme::kv(ui, &p, tr("ui.conn.android_port"), &format!("{} / {}", crate::net::upstream::DISCOVERY_PORT, st.port));
                    if !st.last_error.is_empty() {
                        ui.label(RichText::new(format!("⚠ {}", st.last_error)).size(12.5).color(p.warn));
                    }
                    if !st.pending_code.is_empty() {
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(theme::strong(format!("{}: {}", tr("ui.conn.android_code"), st.pending_code), 18.0, p.accent_ink));
                            if theme::primary_enabled(ui, &p, tr("ui.conn.android_allow"), true, 72.0, 28.0).clicked() {
                                acts.push(Act::UpstreamPair(true, st.pending_device.clone()));
                            }
                            if theme::button(ui, &p, tr("ui.conn.android_deny"), false, false).clicked() {
                                acts.push(Act::UpstreamPair(false, st.pending_device.clone()));
                            }
                        });
                    } else if !st.pending_device.is_empty() {
                        ui.label(RichText::new(format!("{}: {}", st.pending_device, tr("ui.conn.android_waiting"))).size(12.5).color(p.muted));
                    }
                    if !st.connected_device.is_empty() {
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(theme::strong(st.connected_device.clone(), 14.0, p.text));
                            theme::badge(ui, &p, tr("ui.conn.android_connected"), p.good);
                        });
                    }
                    ui.add_space(10.0);
                    let paired = u.paired_list();
                    if paired.is_empty() {
                        ui.label(RichText::new(tr("ui.conn.android_none")).size(13.0).color(p.muted));
                    } else {
                        for dev in paired {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(theme::strong(dev.name.clone(), 13.5, p.text));
                                    ui.label(RichText::new(dev.os.clone()).size(11.5).color(p.muted));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if theme::button(ui, &p, tr("ui.conn.android_forget"), false, true).clicked() {
                                        acts.push(Act::UpstreamForget(dev.id.clone()));
                                    }
                                });
                            });
                        }
                    }
                }
            });
        }
            });
        });

        ui.horizontal(|ui| {
            if theme::button(ui, &p, tr("ui.conn.back_home"), false, false).clicked() {
                self.page = Page::Home;
            }
        });

        for act in acts {
            match act {
                Act::Connect(addr, code) => {
                    self.connect_addr = addr.clone();
                    if code.is_some() {
                        self.connect_msg = Some((true, tr("ui.conn.msg_pairing").into()));
                    } else {
                        self.connect_msg = Some((true, tr("ui.conn.msg_connecting").into()));
                    }
                    self.net.connect(&addr, code);
                }
                Act::Forget(id) => {
                    let list = self.net.forget(&id);
                    self.data.peers = list;
                    self.data.push_activity_key("connection", "ui.act.forgot_peer", &[]);
                    self.save();
                    self.toast(tr("ui.toast.paired_forgotten").to_string());
                }
                Act::Fill(addr) => {
                    self.connect_addr = addr;
                    self.connect_msg = None;
                }
                Act::UpstreamPair(allow, device) => {
                    if let Some(u) = &self.upstream {
                        u.allow_pair(allow);
                        self.toast(if allow { format!("Android pairing allowed: {device}") } else { format!("Android pairing denied: {device}") });
                    }
                }
                Act::UpstreamForget(id) => {
                    if let Some(u) = &self.upstream { u.forget(&id); }
                    self.toast(tr("ui.toast.paired_forgotten").to_string());
                }
            }
        }
    }
}
