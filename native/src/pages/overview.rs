// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Overview page: this computer, connected computers, desk counters, quick jumps and the newest events.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

fn kind_color(kind: &str, p: &crate::theme::Palette) -> Color32 {
    match kind {
        "files" => Color32::from_rgb(0x64, 0xd2, 0xff),
        "clipboard" => Color32::from_rgb(0x30, 0xb0, 0xc7),
        "drop" => p.accent,
        "screen" | "input" => Color32::from_rgb(0xbf, 0x5a, 0xf2),
        "phone" | "rezume" => Color32::from_rgb(0xff, 0x9f, 0x0a),
        "api" | "terminal" => Color32::from_rgb(0x30, 0xd1, 0x58),
        "multi" | "connection" | "web" => Color32::from_rgb(0x5e, 0x9b, 0xff),
        "warn" | "security" => p.warn,
        "updates" => Color32::from_rgb(0xff, 0x45, 0x3a),
        _ => p.muted,
    }
}

impl TwinDeskApp {
    pub(crate) fn page_overview(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let actives = self.net.actives();
        let paired_n = self.net.paired().len();
        let nearby_n = self.net.discovered().len();
        let own_port = self.net.own_port();
        let recent: Vec<ActivityItem> = self.data.activity.iter().take(6).cloned().collect();
        let mut goto: Option<Page> = None;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.overview.title"), Some(tr("ui.overview.subtitle")));
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                theme::card_frame(&p).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr("ui.overview.this_pc")).size(10.5).color(p.faint).strong());
                    ui.label(theme::strong(self.data.settings.device_name.clone(), 17.0, p.text));
                    ui.label(RichText::new(format!("{}:{} · {}", self.last_ip, own_port, self.paths.profile)).size(11.5).color(p.muted).monospace());
                });
                theme::card_frame(&p).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr("ui.overview.totals_title")).size(10.5).color(p.faint).strong());
                    ui.horizontal_wrapped(|ui| {
                        let stats = [
                            (tr("ui.overview.kpi_paired"), paired_n),
                            (tr("ui.overview.kpi_nearby"), nearby_n),
                            (tr("ui.overview.kpi_clipboard"), self.data.clipboard.len()),
                            (tr("ui.overview.kpi_notifications"), self.data.notifications.len()),
                            (tr("ui.overview.kpi_transfers"), self.data.transfers.len()),
                            (tr("ui.overview.kpi_events"), self.data.activity.len()),
                        ];
                        for (label, n) in stats {
                            theme::badge(ui, &p, &format!("{n} {label}"), p.faint);
                        }
                    });
                    ui.label(RichText::new(tr("ui.overview.totals_sub")).size(11.0).color(p.muted));
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.overview.peers_title"), Some(tr("ui.overview.peers_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, &format!("{}", actives.len()), if actives.is_empty() { p.faint } else { p.good });
                });
            });
            if actives.is_empty() {
                ui.label(RichText::new(tr("ui.overview.no_peers")).size(12.5).color(p.muted));
            }
            for a in &actives {
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, p.good);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.horizontal(|ui| {
                                ui.label(theme::strong(a.name.clone(), 13.5, p.text));
                                for (channel, key) in [("files", "ui.mesh.ch_files"), ("terminal", "ui.mesh.ch_terminal"), ("input", "ui.mesh.ch_input"), ("drive", "ui.mesh.ch_drive")] {
                                    let routed = crate::net::resolve_route(&actives, &self.route_setting(channel).to_string(), self.target_peer.as_deref()).map(|x| x.id == a.id).unwrap_or(false);
                                    if routed {
                                        theme::badge(ui, &p, tr(key), p.accent_soft);
                                    }
                                }
                            });
                            ui.label(RichText::new(tr("ui.mesh.connected_secs").replacen("{}", &a.address, 1).replacen("{}", &a.since.elapsed().as_secs().to_string(), 1)).size(11.5).color(p.muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::button(ui, &p, tr("ui.mesh.disconnect"), false, true).clicked() { self.net.disconnect_peer(&a.id); }
                        });
                    });
                });
                ui.add_space(6.0);
            }
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.overview.quick_title")).size(11.5).color(p.faint));
            ui.horizontal_wrapped(|ui| {
                for (page, key) in [
                    (Page::Files, "ui.overview.go_files"), (Page::Drop, "ui.overview.go_drop"), (Page::Screen, "ui.overview.go_screen"),
                    (Page::PhoneFiles, "ui.pfiles.title"), (Page::Activity, "ui.overview.go_activity"), (Page::Connection, "ui.overview.go_connection"), (Page::Devices, "ui.overview.go_devices"),
                ] {
                    if theme::button(ui, &p, tr(key), false, false).clicked() {
                        goto = Some(page);
                    }
                }
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.overview.recent_title"), Some(tr("ui.overview.recent_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, tr("ui.overview.open_activity"), false, false).clicked() {
                        goto = Some(Page::Activity);
                    }
                });
            });
            if recent.is_empty() {
                ui.label(RichText::new(tr("ui.overview.no_activity")).size(12.5).color(p.muted));
            }
            for a in &recent {
                let col = kind_color(&a.kind, &p);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, col);
                    ui.label(RichText::new(fmt_time(a.ts)).size(11.0).color(p.faint).monospace());
                    ui.label(RichText::new(a.kind.clone()).size(10.5).color(col).strong());
                    ui.add(egui::Label::new(RichText::new(a.display(&ui_lang)).size(12.5).color(p.text)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if let Some(page) = goto {
            self.page = page;
        }
    }
}
