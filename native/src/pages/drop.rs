// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_drop(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let msgs: Vec<DropMessage> = self.data.drop_messages.clone();
        let mut send = false;
        let mut clear_chat = false;
        let mut export_chat = false;
        let mut copy_msg: Option<String> = None;
        let mut copy_last = false;
        let mut copy_all_chat = false;
        let mut copy_mine = false;
        let mut copy_received = false;
        let mut copy_summary = false;
        let mut copy_peer = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.drop.title"), Some(tr("ui.drop.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if let Some(a) = &active {
                        theme::badge(ui, &p, &format!("WITH {}", a.name.to_uppercase()), p.good);
                    } else {
                        theme::badge(ui, &p, "NOT CONNECTED", p.warn);
                    }
                });
            });
            // Toolbar on its own wrapped row so longer translations still fit.
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if !msgs.is_empty() && theme::button(ui, &p, tr("ui.drop.copy_last"), false, false).clicked() {
                    copy_last = true;
                }
                if !msgs.is_empty() && theme::button(ui, &p, tr("ui.drop.copy_all"), false, false).clicked() {
                    copy_all_chat = true;
                }
                if msgs.iter().any(|m| m.outgoing) && theme::button(ui, &p, tr("ui.drop.copy_mine"), false, false).clicked() {
                    copy_mine = true;
                }
                if msgs.iter().any(|m| !m.outgoing) && theme::button(ui, &p, tr("ui.drop.copy_received"), false, false).clicked() {
                    copy_received = true;
                }
                if !msgs.is_empty() && theme::button(ui, &p, tr("ui.drop.copy_summary"), false, false).clicked() {
                    copy_summary = true;
                }
                if msgs.iter().any(|m| !m.outgoing) && theme::button(ui, &p, tr("ui.drop.copy_peer"), false, false).clicked() {
                    copy_peer = true;
                }
                if !msgs.is_empty() && theme::button(ui, &p, tr("ui.drop.export"), false, false).clicked() {
                    export_chat = true;
                }
                if !msgs.is_empty() && theme::button(ui, &p, tr("ui.drop.clear_chat"), false, true).clicked() {
                    clear_chat = true;
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.drop_query).hint_text(tr("ui.drop.search")).desired_width(300.0).margin(Margin::symmetric(10, 6)));
                if !self.drop_query.trim().is_empty() {
                    let q = self.drop_query.trim().to_lowercase();
                    let n = msgs.iter().filter(|m| m.text.to_lowercase().contains(&q)).count();
                    ui.label(RichText::new(format!("{n} of {} match", msgs.len())).size(11.5).color(p.muted));
                    if theme::small_button(ui, &p, tr("ui.drop.clear")).clicked() { self.drop_query.clear(); }
                }
            });
            ui.add_space(4.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical().id_salt("drop-scroll").max_height(360.0).stick_to_bottom(true).show(ui, |ui| {
                    if msgs.is_empty() {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("✉").size(26.0).color(p.faint));
                            ui.label(RichText::new(if active.is_some() { tr("ui.drop.empty_connected") } else { tr("ui.drop.empty_disconnected") }).size(13.0).color(p.muted));
                            ui.add_space(8.0);
                            if active.is_none() && theme::button(ui, &p, tr("ui.drop.go_connect"), false, false).clicked() {
                                self.page = Page::Connection;
                            }
                        });
                        ui.add_space(40.0);
                    }
                    let query = self.drop_query.trim().to_lowercase();
                    let mut shown = 0usize;
                    for m in &msgs {
                        if !query.is_empty() && !m.text.to_lowercase().contains(&query) { continue; }
                        shown += 1;
                        let (fill, tcol) = if m.outgoing {
                            (p.accent, p.on_accent)
                        } else {
                            (if p.dark { p.card_hi } else { Color32::from_rgb(0xee, 0xf1, 0xf6) }, p.text)
                        };
                        let align = if m.outgoing { Align::Max } else { Align::Min };
                        ui.with_layout(Layout::top_down(align), |ui| {
                            ui.set_max_width(520.0);
                            egui::Frame::new().fill(fill).corner_radius(CornerRadius::same(12)).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_max_width(480.0);
                                ui.add(egui::Label::new(RichText::new(m.text.clone()).size(13.5).color(tcol)).wrap());
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("{} · {}", if m.outgoing { tr("ui.drop.you") } else { m.peer.as_str() }, fmt_time(m.ts))).size(10.5).color(p.faint));
                                if theme::small_button(ui, &p, tr("ui.drop.copy")).clicked() { copy_msg = Some(m.text.clone()); }
                            });
                        });
                        ui.add_space(4.0);
                    }
                    if shown == 0 && !msgs.is_empty() {
                        ui.label(RichText::new(tr("ui.drop.no_match")).size(12.5).color(p.muted));
                    }
                });
            });
            ui.add_space(8.0);
            let enabled = active.is_some();
            ui.horizontal(|ui| {
                let resp = ui.add_enabled(enabled, egui::TextEdit::singleline(&mut self.drop_input).hint_text(if enabled { tr("ui.drop.input_hint") } else { tr("ui.drop.input_disabled") }).desired_width(ui.available_width() - 96.0).margin(Margin::symmetric(10, 8)));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let btn = ui.add_enabled(enabled && !self.drop_input.trim().is_empty(), egui::Button::new(RichText::new(tr("ui.drop.send")).size(13.0).color(p.on_accent).strong()).fill(p.accent).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(76.0, 32.0)));
                if (btn.clicked() || enter) && enabled && !self.drop_input.trim().is_empty() {
                    send = true;
                }
            });
        });

        if copy_peer {
            if let Some(peer) = msgs.iter().rev().find(|m| !m.outgoing).map(|m| m.peer.clone()) {
                self.copy_text(&peer, false);
                self.toast(tr("ui.toast.peer_name_copied").to_string());
            }
        }
        if copy_summary {
            let mine = msgs.iter().filter(|m| m.outgoing).count();
            let theirs = msgs.len() - mine;
            let txt = format!("Drop: {} message(s) — {} sent, {} received", msgs.len(), mine, theirs);
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.drop_summary_copied").to_string());
        }
        if copy_received {
            let txt = msgs.iter().filter(|m| !m.outgoing).map(|m| m.text.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.received_copied").to_string());
        }
        if copy_mine {
            let txt = msgs.iter().filter(|m| m.outgoing).map(|m| m.text.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.yours_copied").to_string());
        }
        if copy_all_chat {
            let txt = msgs.iter().map(|m| format!("[{}] {}: {}", fmt_datetime(m.ts), if m.outgoing { "You" } else { m.peer.as_str() }, m.text)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.conversation_copied").to_string());
        }
        if copy_last {
            if let Some(m) = msgs.last() {
                let t = m.text.clone();
                self.copy_text(&t, false);
                self.toast(tr("ui.toast.last_msg_copied").to_string());
            }
        }
        if let Some(text) = copy_msg {
            self.copy_text(&text, false);
            self.toast(tr("ui.toast.message_copied").to_string());
        }
        if export_chat {
            if let Some(path) = rfd::FileDialog::new().set_title("Export Drop conversation").set_file_name("twindesk-drop.txt").add_filter("Text", &["txt"]).save_file() {
                let mut out = String::from("TwinDesk Native — Drop export\n\n");
                for m in &msgs {
                    out.push_str(&format!("[{}] {}: {}\n", fmt_datetime(m.ts), if m.outgoing { "You" } else { m.peer.as_str() }, m.text));
                }
                match std::fs::write(&path, out) {
                    Ok(_) => self.toast(tr("ui.toast.conversation_exported").replacen("{}", &path.display().to_string(), 1)),
                    Err(e) => self.toast(tr("ui.toast.export_failed").replacen("{}", &e.to_string(), 1)),
                }
            }
        }
        if clear_chat {
            self.data.drop_messages.clear();
            self.data.push_activity_key("drop", "ui.act.drop_cleared_local", &[]);
            self.save();
            self.toast(tr("ui.toast.drop_cleared").to_string());
        }
        if send {
            let text = self.drop_input.trim().to_string();
            if !text.is_empty() && self.net.send_drop(&text) {
                let peer = self.net.active().map(|a| a.name).unwrap_or_default();
                self.data.drop_messages.push(DropMessage { id: new_id("d"), text, ts: now_ms(), outgoing: true, peer });
                self.data.drop_messages.truncate(200);
                self.drop_input.clear();
                self.save();
            } else {
                self.toast(tr("ui.toast.not_connected").to_string());
            }
        }
        let _ = (p.border, Color32::WHITE);
    }
}
