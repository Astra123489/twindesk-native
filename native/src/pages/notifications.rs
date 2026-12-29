// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_notifications(&mut self, ui: &mut Ui) {
        let p = self.p;
        let items: Vec<AppNotification> = self.data.notifications.clone();
        let activity: Vec<ActivityItem> = self.data.activity.iter().take(30).cloned().collect();
        let unread = items.iter().filter(|n| !n.read).count();
        let mut mark_all = false;
        let mut clear = false;
        let mut clear_read = false;
        let mut mark_one: Option<String> = None;
        let mut copy_n: Option<String> = None;
        let mut copy_unread = false;
        let mut copy_all_n = false;
        let mut copy_titles = false;
        let mut copy_latest = false;
        let mut copy_filtered = false;
        let mut copy_summary_n = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Notifications", Some("One inbox for this computer and connected computers: notifications are shared across the mesh (toggle below), tagged by source and can be filtered by device. Phone notification mirroring, per-app rules and reply actions are not yet ported."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.notifications_enabled;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.notifications_enabled = on;
                        self.save();
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &format!("{} UNREAD", unread), if unread > 0 { p.accent } else { p.faint });
                theme::badge(ui, &p, &format!("{} TOTAL", items.len()), p.faint);
                theme::badge(ui, &p, "IN-APP + WINDOWS TOASTS · V0.2.4", p.good);
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if theme::button(ui, &p, "Mark all read", false, false).clicked() { mark_all = true; }
                if unread > 0 && theme::button(ui, &p, "Copy unread", false, false).clicked() { copy_unread = true; }
                if !items.is_empty() && theme::button(ui, &p, "Copy all", false, false).clicked() { copy_all_n = true; }
                if !items.is_empty() && theme::button(ui, &p, "Copy titles", false, false).clicked() { copy_titles = true; }
                if !items.is_empty() && theme::button(ui, &p, "Copy latest", false, false).clicked() { copy_latest = true; }
                if !items.is_empty() && theme::button(ui, &p, "Copy filtered", false, false).clicked() { copy_filtered = true; }
                if !items.is_empty() && theme::button(ui, &p, "Copy summary", false, false).clicked() { copy_summary_n = true; }
                if items.iter().any(|n| n.read) && theme::button(ui, &p, "Clear read", false, false).clicked() { clear_read = true; }
                if theme::button(ui, &p, "Clear all", false, true).clicked() { clear = true; }
                let mut unread_only = self.notif_unread_only;
                if theme::toggle(ui, &p, &mut unread_only, true) {
                    self.notif_unread_only = unread_only;
                }
                ui.label(RichText::new("Unread only").size(12.5).color(p.text));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let mut share = self.data.settings.notify_mesh;
                if theme::toggle(ui, &p, &mut share, true) {
                    self.data.settings.notify_mesh = share;
                    self.save();
                    self.toast(if share { "Notifications will be shared with connected computers" } else { "Notifications stay on this computer" });
                }
                ui.label(RichText::new("Share notifications with connected computers").size(12.5).color(p.text));
                ui.label(RichText::new("Events on this PC are sent to every connected peer and appear here tagged with the sender.").size(11.5).color(p.faint));
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut qh = self.data.settings.quiet_hours_enabled;
                if theme::toggle(ui, &p, &mut qh, true) {
                    self.data.settings.quiet_hours_enabled = qh;
                    self.save();
                }
                ui.label(RichText::new("Quiet hours").size(12.5).color(p.text));
                let mut s_hr = self.data.settings.quiet_start.min(23);
                let mut e_hr = self.data.settings.quiet_end.min(23);
                let sr = ui.add_enabled(qh, egui::DragValue::new(&mut s_hr).range(0..=23).suffix(":00").speed(1));
                ui.label(RichText::new("to").size(12.0).color(p.muted));
                let er = ui.add_enabled(qh, egui::DragValue::new(&mut e_hr).range(0..=23).suffix(":00").speed(1));
                if sr.changed() { self.data.settings.quiet_start = s_hr; self.save(); }
                if er.changed() { self.data.settings.quiet_end = e_hr; self.save(); }
                if self.quiet_now() {
                    theme::badge(ui, &p, "QUIET NOW", p.accent);
                }
                ui.label(RichText::new("During quiet hours events still land in the inbox, but Windows toasts and mesh sharing pause. Start = end disables the window.").size(11.5).color(p.faint));
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Inbox", None);
            ui.add(egui::TextEdit::singleline(&mut self.notif_query).hint_text("Search notifications by title or text…").desired_width(340.0).margin(Margin::symmetric(10, 6)));
            let mut sources: Vec<String> = items.iter().map(|n| n.source.clone()).collect();
            sources.sort();
            sources.dedup();
            if sources.len() > 1 || sources.iter().any(|s| s != "This PC") {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Source:").size(11.5).color(p.muted));
                    let all_sel = self.notif_source.is_empty();
                    if ui.add(egui::Button::new(RichText::new("All").size(11.5).color(if all_sel { p.on_accent } else { p.text }).strong()).fill(if all_sel { p.accent } else { p.card_hi }).stroke(if all_sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 24.0))).clicked() && !all_sel {
                        self.notif_source.clear();
                    }
                    for src in &sources {
                        let sel = &self.notif_source == src;
                        if ui.add(egui::Button::new(RichText::new(src.clone()).size(11.5).color(if sel { p.on_accent } else { p.text }).strong()).fill(if sel { p.accent } else { p.card_hi }).stroke(if sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 24.0))).clicked() && !sel {
                            self.notif_source = src.clone();
                        }
                    }
                });
            }
            ui.add_space(4.0);
            if items.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new("No notifications yet. Connect a computer, receive a file or get a clipboard item and it will show up here.").size(13.0).color(p.muted));
                ui.add_space(8.0);
            }
            let mut shown = 0usize;
            let nq = self.notif_query.trim().to_lowercase();
            for n in &items {
                if self.notif_unread_only && n.read { continue; }
                if !self.notif_source.is_empty() && n.source != self.notif_source { continue; }
                if !nq.is_empty() && !n.title.to_lowercase().contains(&nq) && !n.body.to_lowercase().contains(&nq) { continue; }
                shown += 1;
                let col = match n.kind.as_str() { "good" => p.good, "warn" => p.warn, "bad" => p.bad, _ => p.accent };
                egui::Frame::new().fill(if n.read { p.inset } else { p.accent_soft }).stroke(Stroke::new(1.0, if n.read { p.border } else { p.accent.linear_multiply(0.5) })).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, if n.read { p.faint } else { col });
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 90.0).max(120.0));
                            ui.label(theme::strong(n.title.clone(), 13.5, if n.read { p.muted } else { p.text }));
                            ui.add(egui::Label::new(RichText::new(n.body.clone()).size(12.5).color(p.muted)).wrap());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(fmt_ago(n.ts)).size(11.0).color(p.faint));
                            if n.source != "This PC" {
                                theme::badge(ui, &p, &n.source.to_uppercase(), p.accent);
                            }
                            if let Some(code) = crate::services::notify::extract_otp(&format!("{} {}", n.title, n.body)) {
                                if theme::small_button(ui, &p, &format!("Copy {}", code)).on_hover_text("Copy this verification code").clicked() { copy_n = Some(code); }
                            }
                            if theme::small_button(ui, &p, "Copy").clicked() { copy_n = Some(format!("{}\n{}", n.title, n.body)); }
                            if !n.read {
                                if theme::small_button(ui, &p, "Mark read").clicked() { mark_one = Some(n.id.clone()); }
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
            if shown == 0 && !items.is_empty() {
                ui.label(RichText::new(if self.notif_unread_only { "No unread notifications." } else if !self.notif_source.is_empty() { "No notifications from that source match the current filters." } else { "No notifications match that search." }).size(13.0).color(p.muted));
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Activity", Some("Everything the native core has done, newest first."));
            if activity.is_empty() {
                ui.label(RichText::new("No activity yet.").size(13.0).color(p.muted));
            }
            for a in &activity {
                ui.horizontal(|ui| {
                    let col = match a.kind.as_str() { "connection" => p.accent, "clipboard" => Color32::from_rgb(0x30, 0xb0, 0xc7), "files" => Color32::from_rgb(0x64, 0xd2, 0xff), "warn" => p.warn, _ => p.muted };
                    let (r, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.0, col);
                    ui.label(RichText::new(a.text.clone()).size(12.5).color(p.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{} · {}", fmt_time(a.ts), a.kind)).size(11.0).color(p.faint));
                    });
                });
            }
        });

        if copy_summary_n {
            let txt = format!("{} notifications — {} unread", items.len(), unread);
            self.copy_text(&txt, false);
            self.toast("Notification summary copied");
        }
        if copy_filtered {
            let nq = self.notif_query.trim().to_lowercase();
            let txt = items.iter().filter(|n| (!self.notif_unread_only || !n.read) && (self.notif_source.is_empty() || n.source == self.notif_source) && (nq.is_empty() || n.title.to_lowercase().contains(&nq) || n.body.to_lowercase().contains(&nq))).map(|n| format!("[{}] {} — {}", n.source, n.title, n.body)).collect::<Vec<_>>().join("\n");
            if txt.is_empty() { self.toast("Nothing matches the current filter"); } else { self.copy_text(&txt, false); self.toast("Filtered notifications copied"); }
        }
        if copy_latest {
            if let Some(n) = items.first() {
                let txt = format!("{}\n{}", n.title, n.body);
                self.copy_text(&txt, false);
                self.toast("Latest notification copied");
            }
        }
        if copy_titles {
            let txt = items.iter().map(|n| n.title.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Notification titles copied");
        }
        if copy_all_n {
            let txt = items.iter().map(|n| format!("{} — {}", n.title, n.body)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("All notifications copied");
        }
        if copy_unread {
            let txt = items.iter().filter(|n| !n.read).map(|n| format!("{} — {}", n.title, n.body)).collect::<Vec<_>>().join("\n");
            if !txt.is_empty() {
                self.copy_text(&txt, false);
                self.toast(format!("{unread} unread notification(s) copied"));
            }
        }
        if let Some(text) = copy_n {
            self.copy_text(&text, false);
            self.toast("Notification copied");
        }
        if mark_all {
            for n in self.data.notifications.iter_mut() { n.read = true; }
            self.save();
        }
        if clear_read {
            self.data.notifications.retain(|n| !n.read);
            self.save();
            self.toast("Read notifications cleared");
        }
        if clear {
            self.data.notifications.clear();
            self.save();
        }
        if let Some(id) = mark_one {
            if let Some(n) = self.data.notifications.iter_mut().find(|n| n.id == id) { n.read = true; self.save(); }
        }
    }
}
