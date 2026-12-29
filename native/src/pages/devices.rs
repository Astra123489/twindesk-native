// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{Align, Layout, RichText, Ui};

impl TwinDeskApp {
    pub(crate) fn page_devices(&mut self, ui: &mut Ui) {
        let p = self.p;
        let active = self.net.active();
        let paired = self.net.paired();
        let mut disconnect = false;
        let mut forget: Option<String> = None;
        let mut send_clip = false;

        match &active {
            None => {
                theme::card_frame(&p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(theme::strong("No device connected", 17.0, p.text));
                    ui.add_space(4.0);
                    ui.label(RichText::new("Pair another computer running TwinDesk Native, then its Overview will appear here. Phones, browsers and upstream Electron peers are not supported yet.").size(13.0).color(p.muted));
                    ui.add_space(10.0);
                    if theme::button(ui, &p, "Go to Connection", true, false).clicked() {
                        self.page = Page::Connection;
                    }
                });
            }
            Some(a) => {
                theme::card_frame(&p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("CONNECTED COMPUTER").size(10.5).color(p.faint).strong());
                            ui.label(theme::strong(a.name.clone(), 24.0, p.text));
                            ui.label(RichText::new(format!("{} · connected {}s ago", a.address, a.since.elapsed().as_secs())).size(12.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            theme::badge(ui, &p, "ONLINE", p.good);
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::button(ui, &p, "Open Drop", true, false).clicked() {
                            self.page = Page::Drop;
                        }
                        if theme::button(ui, &p, "Send files", false, false).clicked() {
                            self.page = Page::Files;
                        }
                        if theme::button(ui, &p, "Send latest clipboard", false, false).clicked() {
                            send_clip = true;
                        }
                        if theme::button(ui, &p, "Copy active links", false, false).clicked() {
                    let txt = self.net.actives().iter().map(|x| format!("{} — {}", x.name, x.address)).collect::<Vec<_>>().join("\n");
                    if txt.is_empty() { self.toast("No active links"); } else { self.copy_text(&txt, false); self.toast("Active links copied"); }
                }
                if theme::button(ui, &p, "Copy permissions", false, false).clicked() {
                            let txt = format!("TwinDesk Native — sharing with {}\nClipboard: {}\nDrop: on\nFiles: on\nIn-app notifications: {}\nRemote screen: planned\nMouse/keyboard: planned\nAudio/camera: planned\nPhone calls/texts: planned", a.name, self.data.settings.clipboard_sync, self.data.settings.notifications_enabled);
                            self.copy_text(&txt, false);
                            self.toast("Permissions copied");
                        }
                        if theme::button(ui, &p, "Disconnect", false, true).clicked() {
                            disconnect = true;
                        }
                        if theme::button(ui, &p, "Copy overview", false, false).clicked() {
                            let txt = format!("TwinDesk Native — connected device\nName: {}\nAddress: {}\nPaired: {}\nClipboard items: {}\nTransfers done: {}\nUnread notifications: {}", a.name, a.address, paired.len(), self.data.clipboard.len(), self.data.transfers.iter().filter(|t| t.status == "done").count(), self.data.unread_notifications());
                            self.copy_text(&txt, false);
                            self.toast("Device overview copied");
                        }
                    });
                });
                ui.add_space(12.0);

                theme::card_frame(&p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    theme::section_title(ui, &p, "What is shared with this computer", Some("Native v0.1 only implements the first four rows. Everything else is on the roadmap."));
                    let rows: [(&str, bool, &str); 11] = [
                        ("Clipboard (text)", self.data.settings.clipboard_sync, "Working"),
                        ("Drop (messages & links)", true, "Working"),
                        ("Files (chunked transfer)", true, "Working"),
                        ("In-app notifications", self.data.settings.notifications_enabled, "Working"),
                        ("Remote screen", false, "Planned · phase 4"),
                        ("Mouse & keyboard sharing", false, "Planned · phase 4"),
                        ("Remote terminal (SSH)", false, "Planned · phase 4"),
                        ("Audio, microphone & camera", false, "Planned · phase 5"),
                        ("Phone calls, texts & notifications", false, "Planned · phase 5"),
                        ("ReZume & Deck", false, "Planned · phase 5"),
                        ("Mesh managers & Login/UAC", false, "Planned · phase 6"),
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
                theme::section_title(ui, &p, "Overview at a glance", Some("What has moved between this computer and the connected one in this profile."));
                ui.columns(5, |cols| {
                    for (i, (label, value, col)) in [
                        ("CLIPBOARD FROM PEER", clips_from_peer.to_string(), p.accent),
                        ("DROP MESSAGES", drops.to_string(), p.warn),
                        ("FILES SENT", sent.to_string(), p.good),
                        ("FILES RECEIVED", recv.to_string(), p.good),
                        ("NOTIFICATIONS", notes.to_string(), p.muted),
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
                        ("DATA SENT", crate::model::fmt_bytes(bytes_sent), p.good),
                        ("DATA RECEIVED", crate::model::fmt_bytes(bytes_recv), p.good),
                        ("ACTIVE LINKS", links.to_string(), p.accent),
                        ("SESSION UPTIME", uptime, p.accent),
                        ("FROM PEERS", peer_notes.to_string(), p.muted),
                    ].iter().enumerate() {
                        cols[i].vertical_centered(|c| {
                            c.label(RichText::new(*label).size(9.5).color(p.faint).strong());
                            c.label(RichText::new(value.clone()).size(15.0).color(*col).strong());
                        });
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Last activity: {}", last_act)).size(11.0).color(p.faint));
            });
            ui.add_space(12.0);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, "All paired computers", None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !paired.is_empty() && theme::button(ui, &p, "Copy list", false, false).clicked() {
                        let txt = paired.iter().map(|x| format!("{} — {}", x.name, x.endpoint())).collect::<Vec<_>>().join("\n");
                        self.copy_text(&txt, false);
                        self.toast("Paired list copied");
                    }
                    if !paired.is_empty() && theme::button(ui, &p, "Copy names", false, false).clicked() {
                        let txt = paired.iter().map(|x| x.name.clone()).collect::<Vec<_>>().join(", ");
                        self.copy_text(&txt, false);
                        self.toast("Paired names copied");
                    }
                    if let Some(first) = self.net.actives().first() {
                        if theme::button(ui, &p, "Copy primary", false, false).clicked() {
                            let txt = format!("{} — {}", first.name, first.address);
                            self.copy_text(&txt, false);
                            self.toast("Primary link copied");
                        }
                    }
                });
            });
            if paired.is_empty() {
                ui.label(RichText::new("None yet.").size(13.0).color(p.muted));
            }
            for peer in &paired {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(theme::strong(peer.name.clone(), 13.5, p.text));
                        ui.label(RichText::new(format!("{} · paired {}", peer.endpoint(), crate::services::i18n_time::fmt_ago(&self.data.settings.language, peer.paired_at))).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, "Forget", false, true).clicked() {
                            forget = Some(peer.id.clone());
                        }
                    });
                });
            }
        });

        if send_clip {
            if let Some(item) = self.data.clipboard.first().cloned() {
                if self.net.send_clip(&item.text) {
                    self.data.push_activity("clipboard", "Sent latest clipboard item");
                    self.save();
                    self.toast("Latest clipboard item sent");
                }
            } else {
                self.toast("Clipboard history is empty");
            }
        }
        if disconnect {
            self.net.disconnect();
        }
        if let Some(id) = forget {
            self.data.peers = self.net.forget(&id);
            self.data.push_activity("connection", "Forgot a paired computer");
            self.save();
        }
    }
}
