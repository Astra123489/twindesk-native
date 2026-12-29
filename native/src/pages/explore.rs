// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::catalog::PAGES;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_explore(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let counts = |st: &str| PAGES.iter().filter(|x| x.status == st).count();
        let (working, partial, planned) = (counts("working"), counts("partial"), counts("planned"));
        let total = PAGES.len();
        let pct = if total > 0 { (working + partial) as f32 / total as f32 * 100.0 } else { 0.0 };

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.explore.title"), Some(tr("ui.explore.subtitle")));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &tr("ui.explore.badge_pages").replace("{}", &total.to_string()), p.accent);
                theme::badge(ui, &p, &tr("ui.explore.badge_working").replace("{}", &working.to_string()), p.good);
                theme::badge(ui, &p, &tr("ui.explore.badge_partial").replace("{}", &partial.to_string()), p.warn);
                theme::badge(ui, &p, &tr("ui.explore.badge_planned").replace("{}", &planned.to_string()), p.faint);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.explore.coverage")).size(12.0).color(p.muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.0}%", pct)).size(12.0).color(p.text).strong());
                });
            });
            theme::progress_bar(ui, &p, pct / 100.0, ui.available_width(), p.accent);
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.explore_query).hint_text(tr("ui.explore.search")).desired_width(330.0).margin(Margin::symmetric(10, 8)));
                for (key, label) in [
                    ("all", tr("ui.explore.filter_all")),
                    ("working", tr("ui.explore.filter_working")),
                    ("partial", tr("ui.explore.filter_partial")),
                    ("planned", tr("ui.explore.filter_planned")),
                ] {
                    let sel = self.explore_status == key;
                    let btn = egui::Button::new(RichText::new(label).size(12.5).color(if sel { p.on_accent } else { p.text }).strong())
                        .fill(if sel { p.accent } else { p.card_hi })
                        .stroke(if sel { Stroke::NONE } else { Stroke::new(1.0, p.border) })
                        .corner_radius(CornerRadius::same(8))
                        .min_size(egui::vec2(0.0, 28.0));
                    if ui.add(btn).clicked() {
                        self.explore_status = key.into();
                    }
                }
            });
            ui.add_space(6.0);
            let q = self.explore_query.trim().to_lowercase();
            let status = self.explore_status.clone();
            let mut shown = 0;
            for page in PAGES.iter() {
                if status != "all" && page.status != status {
                    continue;
                }
                if !q.is_empty() {
                    let hay = format!("{} {} {} {} {}", page.title, page.id, page.group, page.desc, page.note).to_lowercase();
                    if !hay.contains(&q) {
                        continue;
                    }
                }
                shown += 1;
                let (col, label) = match page.status {
                    "working" => (p.good, tr("ui.explore.status_working")),
                    "partial" => (p.warn, tr("ui.explore.status_partial")),
                    _ => (p.faint, tr("ui.explore.status_planned")),
                };
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 130.0).max(200.0));
                            ui.horizontal(|ui| {
                                ui.label(theme::strong(page.title, 13.5, p.text));
                                ui.label(RichText::new(format!("`{}` · {}", page.id, page.group)).size(11.5).color(p.faint).monospace());
                            });
                            if !page.desc.is_empty() {
                                ui.label(RichText::new(page.desc).size(12.0).color(p.muted));
                            }
                            ui.label(RichText::new(format!("{} · {} labels · {} · phase {}", page.source, page.labels, if page.status == "planned" { tr("ui.explore.not_ported") } else { page.note }, page.phase)).size(11.0).color(if page.status == "planned" { p.faint } else { p.muted }));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            theme::badge(ui, &p, label, col);
                        });
                    });
                });
                ui.add_space(6.0);
            }
            if shown == 0 {
                ui.label(RichText::new(tr("ui.explore.no_match")).size(13.0).color(p.muted));
            }
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(tr("ui.explore.footer")).size(11.5).color(p.faint)).wrap());
        });
    }
}
