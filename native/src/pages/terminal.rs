// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::services::terminal;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_terminal(&mut self, ui: &mut Ui) {
        let p = self.p;
        let active = self.net.active();
        if self.term_remote && active.is_none() {
            self.term_remote = false;
        }
        let log = self.term_log.clone();
        let mut run = false;
        let mut clear = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Shell", Some("Run commands on this computer (cmd /C) or on the connected TwinDesk Native computer over the peer session. Upstream's passwordless SSH terminal is still on the roadmap."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, if self.term_remote { "REMOTE · VIA PEER" } else { "LOCAL · V0.2" }, if self.term_remote { p.accent } else { p.warn });
                });
            });
            ui.add_space(6.0);

            // Target selector
            ui.horizontal(|ui| {
                ui.label(RichText::new("Run on").size(12.5).color(p.muted));
                let local_sel = !self.term_remote;
                if ui.add(egui::Button::new(RichText::new("This computer").size(12.5).color(if local_sel { p.on_accent } else { p.text }).strong()).fill(if local_sel { p.accent } else { p.card_hi }).stroke(if local_sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0))).clicked() {
                    self.term_remote = false;
                }
                let remote_label = match &active {
                    Some(a) => format!("Remote · {}", a.name),
                    None => "Remote (connect a device first)".to_string(),
                };
                let resp = ui.add_enabled(active.is_some(), egui::Button::new(RichText::new(remote_label).size(12.5).color(if self.term_remote { p.on_accent } else if active.is_some() { p.text } else { p.faint }).strong()).fill(if self.term_remote { p.accent } else { p.card_hi }).stroke(if self.term_remote { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0)));
                if resp.clicked() {
                    self.term_remote = true;
                }
                if self.term_remote {
                    theme::badge(ui, &p, "RUNS ON THE OTHER COMPUTER", p.accent);
                }
            });
            ui.add_space(6.0);

            // Consent switch: allow the peer to run commands here
            ui.horizontal(|ui| {
                let mut allow = self.data.settings.allow_remote_terminal;
                if theme::toggle(ui, &p, &mut allow, true) {
                    self.data.settings.allow_remote_terminal = allow;
                    self.net.set_allow_remote_terminal(allow);
                    self.data.push_activity("terminal", if allow { "Remote commands allowed" } else { "Remote commands turned off" });
                    self.save();
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new("Allow the connected computer to run commands here").size(13.0).color(p.text));
                    ui.label(RichText::new("Off by default. The other side must be paired and connected; every command runs with your Windows user privileges. The prototype session has no TLS yet, so use it on a trusted LAN only.").size(11.5).color(p.muted));
                });
            });
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::singleline(&mut self.term_input).hint_text(if self.term_remote { "e.g. hostname   ·   ipconfig /all   ·   dir (runs on the other computer)" } else { "e.g. ipconfig /all   ·   whoami   ·   dir" }).font(egui::FontId::new(13.0, egui::FontFamily::Monospace)).desired_width(ui.available_width() - 104.0).margin(Margin::symmetric(10, 8)));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let btn = ui.add_enabled(!self.term_running && !self.term_input.trim().is_empty(), egui::Button::new(RichText::new(if self.term_running { "Running…" } else { "Run" }).size(13.0).color(p.on_accent).strong()).fill(p.accent).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(84.0, 32.0)));
                if (btn.clicked() || enter) && !self.term_running && !self.term_input.trim().is_empty() {
                    run = true;
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Output is capped at 200 KB per command. Remote mode sends the command as a TerminalReq on the native peer link and waits for the other computer's reply.").size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, "Output", None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !log.is_empty() && theme::button(ui, &p, "Clear", false, false).clicked() { clear = true; }
                });
            });
            if log.is_empty() && !self.term_running {
                ui.add_space(8.0);
                ui.label(RichText::new("No commands run yet.").size(13.0).color(p.muted));
                ui.add_space(8.0);
            }
            egui::ScrollArea::vertical().id_salt("term-scroll").max_height(430.0).stick_to_bottom(true).show(ui, |ui| {
                for entry in &log {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if entry.remote { "⇄" } else { "›" }).size(14.0).color(if entry.remote { p.accent } else { p.good }).strong());
                        ui.label(RichText::new(entry.command.clone()).size(13.0).color(p.text).monospace());
                        theme::badge(ui, &p, if entry.remote { "REMOTE" } else { "LOCAL" }, if entry.remote { p.accent } else { p.faint });
                        ui.label(RichText::new(fmt_time(entry.ts)).size(11.0).color(p.faint));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            theme::badge(ui, &p, &format!("EXIT {}", entry.code), if entry.code == 0 { p.good } else { p.warn });
                        });
                    });
                    egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(10)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if entry.output.trim().is_empty() {
                            ui.label(RichText::new("(no output)").size(12.0).color(p.faint).monospace());
                        } else {
                            ui.add(egui::Label::new(RichText::new(entry.output.trim_end()).size(12.5).color(p.text).monospace()).wrap());
                        }
                    });
                    ui.add_space(8.0);
                }
                if self.term_running {
                    let label = match &self.term_pending_remote {
                        Some(c) => format!("Waiting for the other computer to run: {c}"),
                        None => "Running…".to_string(),
                    };
                    ui.label(RichText::new(label).size(12.5).color(p.muted));
                }
            });
        });

        if clear {
            self.term_log.clear();
        }
        if run {
            let cmd = self.term_input.trim().to_string();
            self.term_input.clear();
            if self.term_remote {
                if self.net.run_remote(&cmd) {
                    self.term_running = true;
                    self.term_pending_remote = Some(cmd);
                } else {
                    self.toast("Remote command could not be sent — not connected");
                }
            } else {
                self.term_running = true;
                self.term_pending_remote = None;
                terminal::run_async(cmd, self.events_tx.clone(), ui.ctx().clone());
            }
        }
    }
}
