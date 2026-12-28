// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::catalog::PAGES;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_explore(&mut self, ui: &mut Ui) {
        let p = self.p;
        let counts = |st: &str| PAGES.iter().filter(|x| x.status == st).count();
        let (working, partial, planned) = (counts("working"), counts("partial"), counts("planned"));
        let total = PAGES.len();
        let pct = if total > 0 { (working + partial) as f32 / total as f32 * 100.0 } else { 0.0 };

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "TwinDesk feature catalogue", Some("Every canonical page extracted from upstream TwinDesk 3.6.3, with its native port status. This is the same data as the Obsidian vault's Feature Inventory and Parity Matrix."));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &format!("{total} PAGES CATALOGUED"), p.accent);
                theme::badge(ui, &p, &format!("{working} WORKING"), p.good);
                theme::badge(ui, &p, &format!("{partial} PARTIAL"), p.warn);
                theme::badge(ui, &p, &format!("{planned} PLANNED"), p.faint);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Pages with a native equivalent").size(12.0).color(p.muted));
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
                ui.add(egui::TextEdit::singleline(&mut self.explore_query).hint_text("Filter pages: clipboard, calls, mesh, plugins…").desired_width(330.0).margin(Margin::symmetric(10, 8)));
                for (key, label) in [("all", "All"), ("working", "Working"), ("partial", "Partial"), ("planned", "Planned")] {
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
                    "working" => (p.good, "WORKING"),
                    "partial" => (p.warn, "PARTIAL"),
                    _ => (p.faint, "PLANNED"),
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
                            ui.label(RichText::new(format!("{} · {} labels · {} · phase {}", page.source, page.labels, if page.status == "planned" { "not yet ported" } else { page.note }, page.phase)).size(11.0).color(if page.status == "planned" { p.faint } else { p.muted }));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            theme::badge(ui, &p, label, col);
                        });
                    });
                });
                ui.add_space(6.0);
            }
            if shown == 0 {
                ui.label(RichText::new("No pages match that filter.").size(13.0).color(p.muted));
            }
            ui.add_space(4.0);
            ui.label(RichText::new("Full behaviour, every control label and source anchors live in TwinDesk-Vault/02 UI/Pages/ and 03 Features/. The native app cannot open .md links directly; open the vault in Obsidian.").size(11.5).color(p.faint));
        });
    }
}
