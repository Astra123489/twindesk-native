// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::{TwinDeskApp, ELECTRON_BASELINE_PRIVATE_MB, ELECTRON_BASELINE_WS_MB, ELECTRON_PROCESSES, VERSION};
use crate::catalog::PAGES;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_about(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ws_mb = self.mem.working_set as f64 / 1_048_576.0;
        let priv_mb = self.mem.private_bytes as f64 / 1_048_576.0;
        let ws_cut = (1.0 - ws_mb / ELECTRON_BASELINE_WS_MB).clamp(0.0, 1.0) * 100.0;
        let ratio = ELECTRON_BASELINE_WS_MB / ws_mb.max(0.1);
        let working = PAGES.iter().filter(|x| x.status == "working").count();
        let partial = PAGES.iter().filter(|x| x.status == "partial").count();
        let planned = PAGES.iter().filter(|x| x.status == "planned").count();

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("TWINDESK NATIVE").size(10.5).color(p.faint).strong());
                    ui.label(theme::strong(format!("Version {VERSION} · native core"), 26.0, p.text));
                    ui.label(RichText::new("A low-RAM, single-process Rust + egui reimplementation of TwinDesk's desktop core. GPL-3.0, like upstream.").size(13.0).color(p.muted));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        theme::badge(ui, &p, "RUST + EGUI 0.38", p.accent);
                        theme::badge(ui, &p, "NO CHROMIUM · NO NODE", p.good);
                        theme::badge(ui, &p, "1 PROCESS", p.good);
                        if theme::button(ui, &p, "Open data folder", false, false).clicked() {
                            crate::store::open_folder(&self.paths.dir);
                        }
                        if theme::button(ui, &p, "Copy catalogue", false, false).clicked() {
                            let txt = format!("{} working / {} partial / {} planned of {} pages", working, partial, planned, PAGES.len());
                            self.copy_text(&txt, false);
                            self.toast("Catalogue counts copied");
                        }
                        if theme::button(ui, &p, "Copy memory", false, false).clicked() {
                            let txt = format!("Working set: {ws_mb:.1} MB · Private: {priv_mb:.1} MB · Electron baseline: {ELECTRON_BASELINE_WS_MB:.1} MB WS / {ELECTRON_BASELINE_PRIVATE_MB:.1} MB private");
                            self.copy_text(&txt, false);
                            self.toast("Memory figures copied");
                        }
                        if theme::button(ui, &p, "Copy license", false, false).clicked() {
                            let txt = "TwinDesk Native — GPL-3.0-or-later\nDerived from TwinDesk (GPL-3.0). Upstream notices and licenses are bundled under THIRD_PARTY_NOTICES and upstream/.".to_string();
                            self.copy_text(&txt, false);
                            self.toast("License info copied");
                        }
                        if theme::button(ui, &p, "Copy version info", false, false).clicked() {
                            let txt = format!("TwinDesk Native {VERSION}\nRust + egui 0.38 (glow) · single process\nWorking set: {ws_mb:.1} MB · Private: {priv_mb:.1} MB\nElectron baseline: {ELECTRON_BASELINE_WS_MB:.1} MB WS / {ELECTRON_BASELINE_PRIVATE_MB:.1} MB private\nCatalogue: {} working / {} partial / {} planned of {} pages", working, partial, planned, PAGES.len());
                            self.copy_text(&txt, false);
                            self.toast("Version info copied");
                        }
                    });
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Live RAM comparison", Some("This process right now vs the installed Electron TwinDesk 3.5.1 measured on this PC, idle with the main window open."));
            ui.add_space(4.0);
            for (label, cur, base, col) in [
                ("Working set", ws_mb, ELECTRON_BASELINE_WS_MB, p.good),
                ("Private bytes", priv_mb, ELECTRON_BASELINE_PRIVATE_MB, p.accent),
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
                theme::badge(ui, &p, &format!("-{ws_cut:.0}% WORKING SET"), p.good);
                theme::badge(ui, &p, &format!("{ratio:.1}× SMALLER"), p.good);
                theme::badge(ui, &p, &format!("{ELECTRON_PROCESSES} → 1 PROCESSES"), p.accent);
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Working set includes GPU/OpenGL driver allocations on this machine; private bytes are the process's own committed memory. Numbers update live once per second.").size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Parity at a glance", None);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &format!("{working} WORKING"), p.good);
                theme::badge(ui, &p, &format!("{partial} PARTIAL"), p.warn);
                theme::badge(ui, &p, &format!("{planned} PLANNED"), p.faint);
                theme::badge(ui, &p, &format!("{} UPSTREAM PAGES", PAGES.len()), p.accent);
            });
            ui.add_space(4.0);
            ui.label(RichText::new("The native app is a working core, not a full replacement yet. The Obsidian vault catalogues every page, control and behaviour of TwinDesk 3.6.3; the parity matrix tracks what is ported, partial or planned.").size(12.5).color(p.muted));
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Credits & licence", None);
            ui.label(RichText::new("TwinDesk Native is a derivative work of TwinDesk by inukaasith, licensed under GNU GPL-3.0. Upstream copyright notices are preserved. This program comes with ABSOLUTELY NO WARRANTY.").size(12.5).color(p.muted));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink_to("Upstream repository", "https://github.com/InukaAsith/TwinDesk");
                ui.separator();
                ui.hyperlink_to("TwinDesk website", "https://twindesk.org");
                ui.separator();
                ui.hyperlink_to("GPL-3.0 licence", "https://www.gnu.org/licenses/gpl-3.0.html");
            });
            ui.add_space(6.0);
            if theme::button(ui, &p, if self.show_licenses { "Hide licence notice" } else { "Show licence notice" }, false, false).clicked() {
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
            theme::section_title(ui, &p, "Built with", None);
            ui.label(RichText::new("eframe / egui 0.38 (immediate-mode UI, OpenGL via glow) · arboard (clipboard) · rfd (native file dialogs) · image (PNG/icon) · serde / serde_json (persistence & protocol) · tray-icon / muda (tray menu) · windows-sys (GDI capture, process memory) · chrono (time).").size(12.5).color(p.muted));
            ui.add_space(4.0);
            ui.label(RichText::new(format!("Profile '{}' · data folder: {}", self.paths.profile, self.paths.dir.display())).size(11.5).color(p.faint));
        });
        let _ = (p.dark,);
    }
}
