// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, Margin, RichText, Stroke, Ui, Vec2};

impl TwinDeskApp {
    pub(crate) fn page_notifications(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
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
                    theme::section_title(ui, &p, tr("ui.notif.title"), Some(tr("ui.notif.subtitle")));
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
                theme::badge(ui, &p, &tr("ui.notif.unread_badge").replace("{}", &unread.to_string()), if unread > 0 { p.accent } else { p.faint });
                theme::badge(ui, &p, &tr("ui.notif.total_badge").replace("{}", &items.len().to_string()), p.faint);
                theme::badge(ui, &p, tr("ui.notif.badge_inapp"), p.good);
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.notif.mark_all"), false, false).clicked() { mark_all = true; }
                if unread > 0 && theme::button(ui, &p, tr("ui.notif.copy_unread"), false, false).clicked() { copy_unread = true; }
                if !items.is_empty() && theme::button(ui, &p, tr("ui.notif.copy_all"), false, false).clicked() { copy_all_n = true; }
                if !items.is_empty() && theme::button(ui, &p, tr("ui.notif.copy_titles"), false, false).clicked() { copy_titles = true; }
                if !items.is_empty() && theme::button(ui, &p, tr("ui.notif.copy_latest"), false, false).clicked() { copy_latest = true; }
                if !items.is_empty() && theme::button(ui, &p, tr("ui.notif.copy_filtered"), false, false).clicked() { copy_filtered = true; }
                if !items.is_empty() && theme::button(ui, &p, tr("ui.notif.copy_summary"), false, false).clicked() { copy_summary_n = true; }
                if items.iter().any(|n| n.read) && theme::button(ui, &p, tr("ui.notif.clear_read"), false, false).clicked() { clear_read = true; }
                if theme::button(ui, &p, tr("ui.notif.clear_all"), false, true).clicked() { clear = true; }
                let mut unread_only = self.notif_unread_only;
                if theme::toggle(ui, &p, &mut unread_only, true) {
                    self.notif_unread_only = unread_only;
                }
                ui.label(RichText::new(tr("ui.notif.unread_only")).size(12.5).color(p.text));
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut share = self.data.settings.notify_mesh;
                if theme::toggle(ui, &p, &mut share, true) {
                    self.data.settings.notify_mesh = share;
                    self.save();
                    self.toast(tr(if share { "ui.toast.notif_share_on" } else { "ui.toast.notif_share_off" }).to_string());
                }
                ui.label(RichText::new(tr("ui.notif.share_mesh")).size(12.5).color(p.text));
                ui.add(egui::Label::new(RichText::new(tr("ui.notif.share_mesh_hint")).size(11.5).color(p.faint)).wrap());
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut qh = self.data.settings.quiet_hours_enabled;
                if theme::toggle(ui, &p, &mut qh, true) {
                    self.data.settings.quiet_hours_enabled = qh;
                    self.save();
                }
                ui.label(RichText::new(tr("ui.notif.quiet_hours")).size(12.5).color(p.text));
                let mut s_hr = self.data.settings.quiet_start.min(23);
                let mut e_hr = self.data.settings.quiet_end.min(23);
                let sr = ui.add_enabled(qh, egui::DragValue::new(&mut s_hr).range(0..=23).suffix(":00").speed(1));
                ui.label(RichText::new(tr("ui.notif.to")).size(12.0).color(p.muted));
                let er = ui.add_enabled(qh, egui::DragValue::new(&mut e_hr).range(0..=23).suffix(":00").speed(1));
                if sr.changed() { self.data.settings.quiet_start = s_hr; self.save(); }
                if er.changed() { self.data.settings.quiet_end = e_hr; self.save(); }
                if self.quiet_now() {
                    theme::badge(ui, &p, tr("ui.notif.quiet_now"), p.accent);
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.notif.quiet_hint")).size(11.5).color(p.faint)).wrap());
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.notif.inbox"), None);
            ui.add(egui::TextEdit::singleline(&mut self.notif_query).hint_text(tr("ui.notif.search")).desired_width(340.0).margin(Margin::symmetric(10, 6)));
            let mut sources: Vec<String> = items.iter().map(|n| n.source.clone()).collect();
            sources.sort();
            sources.dedup();
            if sources.len() > 1 || sources.iter().any(|s| s != "This PC") {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("ui.notif.source")).size(11.5).color(p.muted));
                    let all_sel = self.notif_source.is_empty();
                    if theme::chip_enabled(ui, &p, tr("ui.notif.all"), all_sel, true).clicked() && !all_sel {
                        self.notif_source.clear();
                    }
                    for src in &sources {
                        let sel = &self.notif_source == src;
                        if theme::chip_enabled(ui, &p, src, sel, true).clicked() && !sel {
                            self.notif_source = src.clone();
                        }
                    }
                });
            }
            ui.add_space(4.0);
            if items.is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(180.0, 112.0), egui::Sense::hover());
                    let screen = egui::Rect::from_min_size(egui::pos2(r.center().x - 64.0, r.top() + 8.0), Vec2::new(128.0, 82.0));
                    ui.painter().rect_filled(screen, CornerRadius::same(12), p.card_hi);
                    ui.painter().rect_stroke(screen, CornerRadius::same(12), Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
                    for i in 0..3 {
                        let y = screen.top() + 24.0 + i as f32 * 16.0;
                        let w = if i == 0 { 62.0 } else { 84.0 };
                        ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(screen.left() + 18.0, y), Vec2::new(w, 7.0)), CornerRadius::same(4), p.border_hi);
                    }
                    // Bell badge
                    let bc = egui::pos2(screen.right() - 6.0, screen.top() + 6.0);
                    ui.painter().circle_filled(bc, 15.0, p.bad);
                    ui.painter().text(bc, egui::Align2::CENTER_CENTER, "!", FontId::new(15.0, egui::FontFamily::Proportional), Color32::WHITE);
                    // Stand
                    ui.painter().rect_filled(egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() + 9.0), Vec2::new(34.0, 4.0)), CornerRadius::same(2), p.border_hi);
                    ui.add_space(10.0);
                    ui.label(theme::strong(tr("ui.notif.title"), 16.0, p.text));
                    ui.add(egui::Label::new(RichText::new(tr("ui.notif.empty")).size(13.0).color(p.muted)).wrap());
                    ui.add_space(8.0);
                    let mut on = self.data.settings.notifications_enabled;
                    if theme::button(ui, &p, if on { "On" } else { "Enable" }, !on, false).clicked() {
                        self.data.settings.notifications_enabled = !on;
                        on = !on;
                        self.save();
                    }
                });
                ui.add_space(30.0);
            }
            let mut shown = 0usize;
            let nq = self.notif_query.trim().to_lowercase();
            for n in &items {
                if self.notif_unread_only && n.read { continue; }
                if !self.notif_source.is_empty() && n.source != self.notif_source { continue; }
                if !nq.is_empty() && !n.title.to_lowercase().contains(&nq) && !n.body.to_lowercase().contains(&nq) { continue; }
                shown += 1;
                let col = match n.kind.as_str() { "good" => p.good, "warn" => p.warn, "bad" => p.bad, _ => p.accent };
                egui::Frame::new().fill(if n.read { p.card_hi } else { p.accent_soft }).stroke(Stroke::NONE).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| {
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
                            ui.label(RichText::new(crate::services::i18n_time::fmt_ago(&ui_lang, n.ts)).size(11.0).color(p.faint));
                            if n.source != "This PC" {
                                theme::badge(ui, &p, &n.source.to_uppercase(), p.accent);
                            }
                            if let Some(code) = crate::services::notify::extract_otp(&format!("{} {}", n.title, n.body)) {
                                if theme::small_button(ui, &p, &tr("ui.notif.copy_code").replace("{}", &code)).on_hover_text(tr("ui.notif.copy_code_hint")).clicked() { copy_n = Some(code); }
                            }
                            if theme::small_button(ui, &p, tr("ui.notif.copy")).clicked() { copy_n = Some(format!("{}\n{}", n.title, n.body)); }
                            if !n.read {
                                if theme::small_button(ui, &p, tr("ui.notif.mark_read")).clicked() { mark_one = Some(n.id.clone()); }
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
            if shown == 0 && !items.is_empty() {
                ui.add(egui::Label::new(RichText::new(if self.notif_unread_only { tr("ui.notif.no_unread") } else if !self.notif_source.is_empty() { tr("ui.notif.no_source_match") } else { tr("ui.notif.no_match") }).size(13.0).color(p.muted)).wrap());
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.notif.activity"), Some(tr("ui.notif.activity_sub")));
            if activity.is_empty() {
                ui.label(RichText::new(tr("ui.notif.no_activity")).size(13.0).color(p.muted));
            }
            for a in &activity {
                ui.horizontal(|ui| {
                    let col = match a.kind.as_str() { "connection" => p.accent, "clipboard" => Color32::from_rgb(0x30, 0xb0, 0xc7), "files" => Color32::from_rgb(0x64, 0xd2, 0xff), "warn" => p.warn, _ => p.muted };
                    let (r, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.0, col);
                    ui.label(RichText::new(a.display(&ui_lang)).size(12.5).color(p.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{} · {}", fmt_time(a.ts), a.kind)).size(11.0).color(p.faint));
                    });
                });
            }
        });

        if copy_summary_n {
            let txt = format!("{} notifications — {} unread", items.len(), unread);
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.notif_summary_copied").to_string());
        }
        if copy_filtered {
            let nq = self.notif_query.trim().to_lowercase();
            let txt = items.iter().filter(|n| (!self.notif_unread_only || !n.read) && (self.notif_source.is_empty() || n.source == self.notif_source) && (nq.is_empty() || n.title.to_lowercase().contains(&nq) || n.body.to_lowercase().contains(&nq))).map(|n| format!("[{}] {} — {}", n.source, n.title, n.body)).collect::<Vec<_>>().join("\n");
            if txt.is_empty() { self.toast(tr("ui.toast.notif_no_match").to_string()); } else { self.copy_text(&txt, false); self.toast(tr("ui.toast.notif_filtered_copied").to_string()); }
        }
        if copy_latest {
            if let Some(n) = items.first() {
                let txt = format!("{}\n{}", n.title, n.body);
                self.copy_text(&txt, false);
                self.toast(tr("ui.toast.notif_latest_copied").to_string());
            }
        }
        if copy_titles {
            let txt = items.iter().map(|n| n.title.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.notif_titles_copied").to_string());
        }
        if copy_all_n {
            let txt = items.iter().map(|n| format!("{} — {}", n.title, n.body)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.notif_all_copied").to_string());
        }
        if copy_unread {
            let txt = items.iter().filter(|n| !n.read).map(|n| format!("{} — {}", n.title, n.body)).collect::<Vec<_>>().join("\n");
            if !txt.is_empty() {
                self.copy_text(&txt, false);
                self.toast(tr("ui.toast.notif_unread_copied").replacen("{}", &unread.to_string(), 1));
            }
        }
        if let Some(text) = copy_n {
            self.copy_text(&text, false);
            self.toast(tr("ui.toast.notif_copied").to_string());
        }
        if mark_all {
            for n in self.data.notifications.iter_mut() { n.read = true; }
            self.save();
        }
        if clear_read {
            self.data.notifications.retain(|n| !n.read);
            self.save();
            self.toast(tr("ui.toast.notif_read_cleared").to_string());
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
