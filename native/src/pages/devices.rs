// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{Align, Layout, RichText, Ui};

impl TwinDeskApp {
    pub(crate) fn page_devices(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let paired = self.net.paired();
        let mut disconnect = false;
        let mut forget: Option<String> = None;
        let mut send_clip = false;

        match &active {
            None => {
                theme::card_frame(&p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(theme::strong(tr("ui.dev.no_device"), 17.0, p.text));
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(tr("ui.dev.empty_hint")).size(13.0).color(p.muted)).wrap());
                    ui.add_space(10.0);
                    if theme::button(ui, &p, tr("ui.dev.go_connect"), true, false).clicked() {
                        self.page = Page::Connection;
                    }
                });
            }
            Some(a) => {
                theme::card_frame(&p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(tr("ui.dev.connected_label")).size(10.5).color(p.faint).strong());
                            ui.label(theme::strong(a.name.clone(), 24.0, p.text));
                            ui.label(RichText::new(tr("ui.dev.connected_since").replacen("{}", a.address.as_str(), 1).replacen("{}", &a.since.elapsed().as_secs().to_string(), 1)).size(12.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            theme::badge(ui, &p, tr("ui.dev.online"), p.good);
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::button(ui, &p, tr("ui.dev.open_drop"), true, false).clicked() {
                            self.page = Page::Drop;
                        }
                        if theme::button(ui, &p, tr("ui.dev.send_files"), false, false).clicked() {
                            self.page = Page::Files;
                        }
                        if theme::button(ui, &p, tr("ui.dev.send_clip"), false, false).clicked() {
                            send_clip = true;
                        }
                        if theme::button(ui, &p, tr("ui.dev.copy_links"), false, false).clicked() {
                    let txt = self.net.actives().iter().map(|x| format!("{} — {}", x.name, x.address)).collect::<Vec<_>>().join("\n");
                    if txt.is_empty() { self.toast(tr("ui.toast.no_active_links").to_string()); } else { self.copy_text(&txt, false); self.toast(tr("ui.toast.active_links_copied").to_string()); }
                }
                if theme::button(ui, &p, tr("ui.dev.copy_perms"), false, false).clicked() {
                            let txt = format!("TwinDesk Native — sharing with {}\nClipboard: {}\nDrop: on\nFiles: on\nIn-app notifications: {}\nRemote screen: planned\nMouse/keyboard: planned\nAudio/camera: planned\nPhone calls/texts: planned", a.name, self.data.settings.clipboard_sync, self.data.settings.notifications_enabled);
                            self.copy_text(&txt, false);
                            self.toast(tr("ui.toast.permissions_copied").to_string());
                        }
                        if theme::button(ui, &p, tr("ui.dev.disconnect"), false, true).clicked() {
                            disconnect = true;
                        }
                        if theme::button(ui, &p, tr("ui.dev.copy_overview"), false, false).clicked() {
                            let txt = format!("TwinDesk Native — connected device\nName: {}\nAddress: {}\nPaired: {}\nClipboard items: {}\nTransfers done: {}\nUnread notifications: {}", a.name, a.address, paired.len(), self.data.clipboard.len(), self.data.transfers.iter().filter(|t| t.status == "done").count(), self.data.unread_notifications());
                            self.copy_text(&txt, false);
                            self.toast(tr("ui.toast.device_overview_copied").to_string());
                        }
                    });
                });
                ui.add_space(12.0);

                theme::card_frame(&p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    theme::section_title(ui, &p, tr("ui.dev.shared_title"), Some(tr("ui.dev.shared_sub")));
                    let working = tr("ui.dev.status_working");
                    let p5 = tr("ui.dev.status_planned5");
                    let p6 = tr("ui.dev.status_planned6");
                    let rows: [(&str, bool, &str); 11] = [
                        (tr("ui.dev.row_clip"), self.data.settings.clipboard_sync, working),
                        (tr("ui.dev.row_drop"), true, working),
                        (tr("ui.dev.row_files"), true, working),
                        (tr("ui.dev.row_notif"), self.data.settings.notifications_enabled, working),
                        (tr("ui.dev.row_screen"), true, working),
                        (tr("ui.dev.row_mouse"), true, working),
                        (tr("ui.dev.row_terminal"), true, working),
                        (tr("ui.dev.row_rezume"), true, working),
                        (tr("ui.dev.row_audio"), false, p5),
                        (tr("ui.dev.row_phone"), false, p5),
                        (tr("ui.dev.row_mesh"), false, p6),
                    ];
                    for (name, on, note) in rows {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if on { "●" } else { "○" }).size(12.0).color(if on { p.good } else { p.faint }));
                            ui.label(RichText::new(name).size(13.0).color(if on { p.text } else { p.muted }));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                theme::badge(ui, &p, note, if on { p.good } else { p.faint });
                            });
                        });
                    }
                });
            }
        }
        ui.add_space(12.0);

        if active.is_some() {
            let clips_from_peer = self.data.clipboard.iter().filter(|c| c.source != "This PC").count();
            let drops = self.data.drop_messages.len();
            let sent = self.data.transfers.iter().filter(|t| t.direction == "out" && t.status == "done").count();
            let recv = self.data.transfers.iter().filter(|t| t.direction == "in" && t.status == "done").count();
            let notes = self.data.notifications.len();
            let bytes_sent: u64 = self.data.transfers.iter().filter(|t| t.direction == "out" && t.status == "done").map(|t| t.total).sum();
            let bytes_recv: u64 = self.data.transfers.iter().filter(|t| t.direction == "in" && t.status == "done").map(|t| t.total).sum();
            let links = self.net.actives().len();
            let uptime = self.net.actives().first().map(|a| {
                let s = a.since.elapsed().as_secs();
                if s >= 3600 { format!("{}h {}m", s / 3600, (s % 3600) / 60) } else if s >= 60 { format!("{}m {}s", s / 60, s % 60) } else { format!("{s}s") }
            }).unwrap_or_else(|| "—".into());
            let last_act = self.data.activity.first().map(|a| format!("{} · {}", a.kind, crate::services::i18n_time::fmt_ago(&self.data.settings.language, a.ts))).unwrap_or_else(|| "—".into());
            let peer_notes = self.data.notifications.iter().filter(|n| n.source != "This PC").count();
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.dev.overview_title"), Some(tr("ui.dev.overview_sub")));
                ui.columns(5, |cols| {
                    for (i, (label, value, col)) in [
                        (tr("ui.dev.kpi_clip"), clips_from_peer.to_string(), p.accent),
                        (tr("ui.dev.kpi_drops"), drops.to_string(), p.warn),
                        (tr("ui.dev.kpi_sent"), sent.to_string(), p.good),
                        (tr("ui.dev.kpi_recv"), recv.to_string(), p.good),
                        (tr("ui.dev.kpi_notes"), notes.to_string(), p.muted),
                    ].iter().enumerate() {
                        cols[i].vertical_centered(|c| {
                            c.label(RichText::new(*label).size(9.5).color(p.faint).strong());
                            c.label(RichText::new(value.clone()).size(24.0).color(*col).strong());
                        });
                    }
                });
                ui.add_space(8.0);
                ui.columns(5, |cols| {
                    for (i, (label, value, col)) in [
                        (tr("ui.dev.kpi_data_sent"), crate::model::fmt_bytes(bytes_sent), p.good),
                        (tr("ui.dev.kpi_data_recv"), crate::model::fmt_bytes(bytes_recv), p.good),
                        (tr("ui.dev.kpi_links"), links.to_string(), p.accent),
                        (tr("ui.dev.kpi_uptime"), uptime, p.accent),
                        (tr("ui.dev.kpi_from_peers"), peer_notes.to_string(), p.muted),
                    ].iter().enumerate() {
                        cols[i].vertical_centered(|c| {
                            c.label(RichText::new(*label).size(9.5).color(p.faint).strong());
                            c.label(RichText::new(value.clone()).size(15.0).color(*col).strong());
                        });
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new(tr("ui.dev.last_activity").replace("{}", last_act.as_str())).size(11.0).color(p.faint));
            });
            ui.add_space(12.0);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, tr("ui.dev.paired_title"), None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !paired.is_empty() && theme::button(ui, &p, tr("ui.dev.copy_list"), false, false).clicked() {
                        let txt = paired.iter().map(|x| format!("{} — {}", x.name, x.endpoint())).collect::<Vec<_>>().join("\n");
                        self.copy_text(&txt, false);
                        self.toast(tr("ui.toast.paired_copied").to_string());
                    }
                    if !paired.is_empty() && theme::button(ui, &p, tr("ui.dev.copy_names"), false, false).clicked() {
                        let txt = paired.iter().map(|x| x.name.clone()).collect::<Vec<_>>().join(", ");
                        self.copy_text(&txt, false);
                        self.toast(tr("ui.toast.paired_names_copied").to_string());
                    }
                    if let Some(first) = self.net.actives().first() {
                        if theme::button(ui, &p, tr("ui.dev.copy_primary"), false, false).clicked() {
                            let txt = format!("{} — {}", first.name, first.address);
                            self.copy_text(&txt, false);
                            self.toast(tr("ui.toast.primary_link_copied").to_string());
                        }
                    }
                });
            });
            if paired.is_empty() {
                ui.label(RichText::new(tr("ui.dev.none_yet")).size(13.0).color(p.muted));
            }
            for peer in &paired {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(theme::strong(peer.name.clone(), 13.5, p.text));
                        ui.label(RichText::new(tr("ui.dev.paired_at").replacen("{}", peer.endpoint().as_str(), 1).replacen("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, peer.paired_at), 1)).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, tr("ui.dev.forget"), false, true).clicked() {
                            forget = Some(peer.id.clone());
                        }
                    });
                });
            }
        });

        if send_clip {
            if let Some(item) = self.data.clipboard.first().cloned() {
                if self.net.send_clip(&item.text) {
                    self.data.push_activity_key("clipboard", "ui.act.latest_clip_sent", &[]);
                    self.save();
                    self.toast(tr("ui.toast.latest_clip_sent").to_string());
                }
            } else {
                self.toast(tr("ui.toast.clip_empty").to_string());
            }
        }
        if disconnect {
            self.net.disconnect();
        }
        if let Some(id) = forget {
            self.data.peers = self.net.forget(&id);
            self.data.push_activity_key("connection", "ui.act.forgot_peer", &[]);
            self.save();
        }
    }
}
