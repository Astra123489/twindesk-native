// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::{TwinDeskApp, ELECTRON_BASELINE_PRIVATE_MB, ELECTRON_BASELINE_WS_MB, ELECTRON_PROCESSES, VERSION};
use crate::catalog::PAGES;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_about(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let ws_mb = self.mem.working_set as f64 / 1_048_576.0;
        let priv_mb = self.mem.private_bytes as f64 / 1_048_576.0;
        let ws_cut = (1.0 - ws_mb / ELECTRON_BASELINE_WS_MB).clamp(0.0, 1.0) * 100.0;
        let ratio = ELECTRON_BASELINE_WS_MB / ws_mb.max(0.1);
        let working = PAGES.iter().filter(|x| x.status == "working").count();
        let partial = PAGES.iter().filter(|x| x.status == "partial").count();
        let planned = PAGES.iter().filter(|x| x.status == "planned").count();

        // Electron About hero: 96 px app icon, 20 px name, muted version and tagline, centred.
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(96.0, 96.0), egui::Sense::hover());
                if let Some(tex) = &self.icon_tex {
                    ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                } else {
                    ui.painter().rect_filled(r, CornerRadius::same(22), p.accent);
                }
                ui.add_space(10.0);
                ui.label(theme::strong("TwinDesk Native", 20.0, p.text));
                ui.label(RichText::new(tr("ui.about.version").replace("{}", VERSION)).size(13.0).color(p.muted));
                ui.label(RichText::new(tr("ui.about.subtitle")).size(12.0).color(p.muted));
            });
        });
        ui.add_space(16.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &p, tr("ui.about.badge_rust"), p.accent);
                        theme::badge(ui, &p, tr("ui.about.badge_no_chromium"), p.good);
                        theme::badge(ui, &p, tr("ui.about.badge_one_process"), p.good);
                        if theme::button(ui, &p, tr("ui.about.open_data"), false, false).clicked() {
                            crate::store::open_folder(&self.paths.dir);
                        }
                        if theme::button(ui, &p, tr("ui.about.copy_catalogue"), false, false).clicked() {
                            let txt = format!("{} working / {} partial / {} planned of {} pages", working, partial, planned, PAGES.len());
                            self.copy_text(&txt, false);
                            self.toast("Catalogue counts copied");
                        }
                        if theme::button(ui, &p, tr("ui.about.copy_memory"), false, false).clicked() {
                            let txt = format!("Working set: {ws_mb:.1} MB · Private: {priv_mb:.1} MB · Electron baseline: {ELECTRON_BASELINE_WS_MB:.1} MB WS / {ELECTRON_BASELINE_PRIVATE_MB:.1} MB private");
                            self.copy_text(&txt, false);
                            self.toast("Memory figures copied");
                        }
                        if theme::button(ui, &p, tr("ui.about.copy_license"), false, false).clicked() {
                            let txt = "TwinDesk Native — GPL-3.0-or-later\nDerived from TwinDesk (GPL-3.0). Upstream notices and licenses are bundled under THIRD_PARTY_NOTICES and upstream/.".to_string();
                            self.copy_text(&txt, false);
                            self.toast("License info copied");
                        }
                        if theme::button(ui, &p, tr("ui.about.copy_version"), false, false).clicked() {
                            let txt = format!("TwinDesk Native {VERSION}\nRust + egui 0.38 (glow) · single process\nWorking set: {ws_mb:.1} MB · Private: {priv_mb:.1} MB\nElectron baseline: {ELECTRON_BASELINE_WS_MB:.1} MB WS / {ELECTRON_BASELINE_PRIVATE_MB:.1} MB private\nCatalogue: {} working / {} partial / {} planned of {} pages", working, partial, planned, PAGES.len());
                            self.copy_text(&txt, false);
                            self.toast("Version info copied");
                        }
                    });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.about.ram_title"), Some(tr("ui.about.ram_sub")));
            ui.add_space(4.0);
            for (label, cur, base, col) in [
                (tr("ui.about.working_set"), ws_mb, ELECTRON_BASELINE_WS_MB, p.good),
                (tr("ui.about.private_bytes"), priv_mb, ELECTRON_BASELINE_PRIVATE_MB, p.accent),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).size(13.0).color(p.muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{cur:.1} MB  vs  {base:.1} MB")).size(13.0).color(p.text).strong());
                    });
                });
                theme::progress_bar(ui, &p, (cur / base) as f32, ui.available_width(), col);
                ui.add_space(4.0);
            }
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &tr("ui.about.badge_ws_cut").replace("{}", &format!("{ws_cut:.0}")), p.good);
                theme::badge(ui, &p, &tr("ui.about.badge_smaller").replace("{}", &format!("{ratio:.1}")), p.good);
                theme::badge(ui, &p, &tr("ui.about.badge_processes").replace("{}", &ELECTRON_PROCESSES.to_string()), p.accent);
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.about.ram_note")).size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.about.parity_title"), None);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &tr("ui.about.badge_working").replace("{}", &working.to_string()), p.good);
                theme::badge(ui, &p, &tr("ui.about.badge_partial").replace("{}", &partial.to_string()), p.warn);
                theme::badge(ui, &p, &tr("ui.about.badge_planned").replace("{}", &planned.to_string()), p.faint);
                theme::badge(ui, &p, &tr("ui.about.badge_upstream").replace("{}", &PAGES.len().to_string()), p.accent);
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.about.parity_note")).size(12.5).color(p.muted));
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.about.credits_title"), None);
            ui.label(RichText::new(tr("ui.about.credits_body")).size(12.5).color(p.muted));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink_to(tr("ui.about.link_upstream"), "https://github.com/InukaAsith/TwinDesk");
                ui.separator();
                ui.hyperlink_to(tr("ui.about.link_website"), "https://twindesk.org");
                ui.separator();
                ui.hyperlink_to(tr("ui.about.link_gpl"), "https://www.gnu.org/licenses/gpl-3.0.html");
            });
            ui.add_space(6.0);
            if theme::button(ui, &p, if self.show_licenses { tr("ui.about.hide_licence") } else { tr("ui.about.show_licence") }, false, false).clicked() {
                self.show_licenses = !self.show_licenses;
            }
            if self.show_licenses {
                ui.add_space(6.0);
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(RichText::new("TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors; upstream TwinDesk (C) 2026 inukaasith.\n\nThis program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.\n\nThis program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details. You should have received a copy of the GNU General Public License along with this program; see upstream/LICENSE.").size(12.0).color(p.muted).monospace()).wrap());
                });
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.about.built_title"), None);
            ui.label(RichText::new(tr("ui.about.built_body")).size(12.5).color(p.muted));
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.about.profile_line").replacen("{}", &self.paths.profile, 1).replacen("{}", &self.paths.dir.display().to_string(), 1)).size(11.5).color(p.faint));
        });
        let _ = (p.dark,);
    }
}
