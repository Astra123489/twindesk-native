// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Mesh manager page: let paired computers lock/sleep/restart/shut down this PC (opt-in), and ask connected ones to do the same.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_mesh_manager(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let actives = self.net.actives();
        let allowed = self.data.settings.allow_mesh_manager;
        let recent: Vec<ActivityItem> = self.data.activity.iter().filter(|a| matches!(a.kind.as_str(), "multi" | "connection")).take(8).cloned().collect();
        let mut toggle_allowed: Option<bool> = None;
        let mut arm: Option<(String, String)> = None;
        let mut disarm = false;
        let mut send: Option<(String, String)> = None;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.mm.title"), Some(tr("ui.mm.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, if allowed { tr("ui.mm.allowed") } else { tr("ui.mm.off") }, if allowed { p.warn } else { p.faint });
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let mut on = allowed;
                if theme::toggle(ui, &p, &mut on, true) {
                    toggle_allowed = Some(on);
                }
                ui.label(RichText::new(tr("ui.mm.allow_title")).size(13.0).color(p.text).strong());
            });
            ui.add(egui::Label::new(RichText::new(tr("ui.mm.allow_hint")).size(11.5).color(p.muted)).wrap());
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(tr("ui.mm.actions_sub")).size(11.5).color(p.faint)).wrap());
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.mm.peers_title"), Some(tr("ui.mm.peers_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, &format!("{}", actives.len()), if actives.is_empty() { p.faint } else { p.good });
                });
            });
            if actives.is_empty() {
                ui.label(RichText::new(tr("ui.mm.no_peers")).size(12.5).color(p.muted));
            }
            for a in &actives {
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, p.good);
                        ui.label(theme::strong(a.name.clone(), 13.5, p.text));
                        ui.label(RichText::new(tr("ui.mesh.connected_secs").replacen("{}", &a.address, 1).replacen("{}", &a.since.elapsed().as_secs().to_string(), 1)).size(11.0).color(p.muted));
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (action, key) in [("lock", "ui.mm.lock"), ("sleep", "ui.mm.sleep"), ("restart", "ui.mm.restart"), ("shutdown", "ui.mm.shutdown"), ("elevate", "ui.mm.elevate")] {
                            let armed = self.mesh_power_arm.as_ref().map(|(pid, act)| pid == &a.id && act == action).unwrap_or(false);
                            let tip = if action == "elevate" { tr("ui.mm.elevate_hint") } else { "" };
                            if armed {
                                let label = tr("ui.mm.confirm").replace("{}", tr(key));
                                if theme::button(ui, &p, &label, false, true).clicked() { send = Some((a.id.clone(), action.to_string())); }
                                if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() { disarm = true; }
                            } else if theme::button(ui, &p, tr(key), false, false).on_hover_text(tip).clicked() {
                                arm = Some((a.id.clone(), action.to_string()));
                            }
                        }
                    });
                });
                ui.add_space(6.0);
            }
            if let Some((ok, msg)) = &self.mesh_power_msg {
                ui.add_space(2.0);
                ui.add(egui::Label::new(RichText::new(msg).size(12.0).color(if *ok { p.good } else { p.warn })).wrap());
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.mm.log_title"), Some(tr("ui.mm.log_sub")));
            if recent.is_empty() {
                ui.label(RichText::new(tr("ui.mm.log_empty")).size(12.5).color(p.muted));
            }
            for a in &recent {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, if a.kind == "connection" { p.accent } else { p.muted });
                    ui.label(RichText::new(fmt_time(a.ts)).size(11.0).color(p.faint).monospace());
                    ui.label(RichText::new(a.kind.clone()).size(10.5).color(p.faint).strong());
                    ui.add(egui::Label::new(RichText::new(a.display(&ui_lang)).size(12.5).color(p.text)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if let Some(on) = toggle_allowed {
            self.data.settings.allow_mesh_manager = on;
            self.net.set_allow_mesh_manager(on);
            self.data.push_activity("multi", if on { "Mesh manager actions allowed on this computer" } else { "Mesh manager actions turned off on this computer" });
            self.save();
            self.toast(if on { "This computer now allows mesh manager actions" } else { "Mesh manager actions turned off" });
        }
        if disarm {
            self.mesh_power_arm = None;
        }
        if let Some((peer_id, action)) = arm {
            self.mesh_power_arm = Some((peer_id, action));
        }
        if let Some((peer_id, action)) = send {
            self.mesh_power_arm = None;
            let peer_name = actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
            let label_key = match action.as_str() { "lock" => "ui.mm.lock", "sleep" => "ui.mm.sleep", "restart" => "ui.mm.restart", "elevate" => "ui.mm.elevate", _ => "ui.mm.shutdown" };
            let label = tr(label_key).to_string();
            match self.net.send_mesh_power(&peer_id, &action) {
                Some(id) => {
                    self.mesh_power_pending = Some(id);
                    let msg = tr("ui.mm.sent").replacen("{}", &label, 1).replacen("{}", &peer_name, 1);
                    self.mesh_power_msg = Some((true, msg.clone()));
                    self.data.push_activity("multi", format!("Asked {peer_name} to {action} (mesh manager)"));
                    self.save();
                    self.toast(msg);
                }
                None => {
                    self.mesh_power_msg = Some((false, tr("ui.st.mesh_send_failed").replacen("{}", &action, 1).replacen("{}", &peer_name, 1)));
                }
            }
        }
    }
}
