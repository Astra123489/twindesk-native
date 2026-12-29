// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::services::terminal;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_terminal(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        if self.term_remote && active.is_none() {
            self.term_remote = false;
        }
        if self.term_ssh {
            self.term_remote = false;
        }
        let log = self.term_log.clone();
        let mut run = false;
        let mut clear = false;
        let mut copy_out: Option<String> = None;
        let mut copy_last_out = false;
        let mut copy_all_out = false;
        let mut copy_cmds = false;
        let mut copy_errors = false;
        let mut clear_ok = false;
        let mut copy_last_cmd = false;
        let mut copy_exit_codes = false;
        let mut copy_summary_t = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.term.title"), Some(tr("ui.term.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let (bt, bc) = if self.term_ssh { (tr("ui.term.badge_ssh"), p.good) } else if self.term_remote { (tr("ui.term.badge_remote"), p.accent) } else { (tr("ui.term.badge_local"), p.warn) };
                    theme::badge(ui, &p, bt, bc);
                });
            });
            ui.add_space(6.0);

            // Target selector
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.term.run_on")).size(12.5).color(p.muted));
                let local_sel = !self.term_remote && !self.term_ssh;
                if ui.add(egui::Button::new(RichText::new(tr("ui.term.this_pc")).size(12.5).color(if local_sel { p.on_accent } else { p.text }).strong()).fill(if local_sel { p.accent } else { p.card_hi }).stroke(if local_sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0))).clicked() {
                    self.term_remote = false;
                    self.term_ssh = false;
                }
                let remote_label = match &active {
                    Some(a) => tr("ui.term.remote_with").replace("{}", a.name.as_str()),
                    None => tr("ui.term.remote_disabled").to_string(),
                };
                let resp = ui.add_enabled(active.is_some(), egui::Button::new(RichText::new(remote_label).size(12.5).color(if self.term_remote { p.on_accent } else if active.is_some() { p.text } else { p.faint }).strong()).fill(if self.term_remote { p.accent } else { p.card_hi }).stroke(if self.term_remote { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0)));
                if resp.clicked() {
                    self.term_remote = true;
                    self.term_ssh = false;
                }
                let ssh_sel = self.term_ssh;
                if ui.add(egui::Button::new(RichText::new(tr("ui.term.ssh")).size(12.5).color(if ssh_sel { p.on_accent } else { p.text }).strong()).fill(if ssh_sel { p.accent } else { p.card_hi }).stroke(if ssh_sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0))).on_hover_text(tr("ui.term.ssh_hover")).clicked() {
                    self.term_ssh = true;
                    self.term_remote = false;
                }
                if self.term_ssh {
                    theme::badge(ui, &p, tr("ui.term.runs_ssh"), p.good);
                } else if self.term_remote {
                    theme::badge(ui, &p, tr("ui.term.runs_remote"), p.accent);
                }
            });
            ui.add_space(6.0);

            // SSH target fields
            if self.term_ssh {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("ui.term.host")).size(12.5).color(p.muted));
                    let h = ui.add(egui::TextEdit::singleline(&mut self.data.settings.ssh_host).hint_text("192.168.1.20").desired_width(170.0).margin(Margin::symmetric(10, 6)));
                    ui.label(RichText::new(tr("ui.term.user")).size(12.5).color(p.muted));
                    let u = ui.add(egui::TextEdit::singleline(&mut self.data.settings.ssh_user).hint_text(tr("ui.term.user_hint")).desired_width(150.0).margin(Margin::symmetric(10, 6)));
                    ui.label(RichText::new(tr("ui.term.port")).size(12.5).color(p.muted));
                    let mut port = self.data.settings.ssh_port as u32;
                    let pr = ui.add(egui::DragValue::new(&mut port).range(1..=65535).speed(1));
                    if pr.changed() { self.data.settings.ssh_port = port as u16; }
                    if h.changed() || u.changed() || pr.changed() { self.save(); }
                });
                ui.add(egui::Label::new(RichText::new(tr("ui.term.ssh_note")).size(11.5).color(p.faint)).wrap());
                if self.ssh_status.is_none() {
                    self.ssh_status = Some(crate::services::ssh::detect(&crate::services::ssh::ssh_dir()));
                }
                let ssh_dir = crate::services::ssh::ssh_dir();
                let st = self.ssh_status.clone().unwrap_or_default();
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    theme::badge(ui, &p, if st.client { tr("ui.term.client_ok") } else { tr("ui.term.no_client") }, if st.client { p.good } else { p.bad });
                    theme::badge(ui, &p, if st.sshd_exe { tr("ui.term.sshd_ok") } else { tr("ui.term.no_sshd") }, if st.sshd_exe { p.good } else { p.warn });
                    theme::badge(ui, &p, if st.port_open { tr("ui.term.port_open") } else { tr("ui.term.port_closed") }, if st.port_open { p.good } else { p.faint });
                    theme::badge(ui, &p, if st.key_ready { tr("ui.term.key_ready") } else { tr("ui.term.no_key") }, if st.key_ready { p.good } else { p.warn });
                    if st.authorized { theme::badge(ui, &p, tr("ui.term.auth_ok"), p.good); }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.term.check_again"), false, false).clicked() {
                        self.ssh_status = Some(crate::services::ssh::detect(&ssh_dir));
                    }
                    if theme::button(ui, &p, tr("ui.term.create_key"), true, false).on_hover_text(tr("ui.term.create_key_hint")).clicked() {
                        match crate::services::ssh::ensure_key(&ssh_dir) {
                            Ok(k) => {
                                self.ssh_msg = Some((true, format!("{} — {}", if k.created { tr("ui.term.key_created") } else { tr("ui.term.key_exists") }, k.path.display())));
                                self.data.push_activity("terminal", if k.created { "SSH ed25519 key created and authorized" } else { "SSH key checked" });
                                self.save();
                            }
                            Err(e) => self.ssh_msg = Some((false, e)),
                        }
                        self.ssh_status = Some(crate::services::ssh::detect(&ssh_dir));
                    }
                    if theme::button(ui, &p, tr("ui.term.copy_admin"), false, false).on_hover_text(tr("ui.term.copy_admin_hint")).clicked() {
                        let txt = format!("# Run in an elevated admin shell on the computer you want to connect to:\n{}", crate::services::ssh::setup_commands().join("\n"));
                        self.copy_text(&txt, false);
                        self.toast(tr("ui.toast.ssh_copied").to_string());
                    }
                    if theme::button(ui, &p, tr("ui.term.open_ssh"), false, false).clicked() {
                        crate::store::open_folder(&ssh_dir);
                    }
                });
                if let Some((ok, msg)) = &self.ssh_msg {
                    ui.label(RichText::new(msg.clone()).size(11.5).color(if *ok { p.good } else { p.bad }));
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.term.sshd_note")).size(11.5).color(p.faint)).wrap());
                ui.add_space(6.0);
            }

            // Consent switch: allow the peer to run commands here
            if !self.term_ssh {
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
                    ui.add(egui::Label::new(RichText::new(tr("ui.term.allow_remote")).size(13.0).color(p.text)).wrap());
                    ui.add(egui::Label::new(RichText::new(tr("ui.term.allow_remote_hint")).size(11.5).color(p.muted)).wrap());
                });
            });
            }
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::singleline(&mut self.term_input).hint_text(if self.term_ssh { tr("ui.term.hint_ssh") } else if self.term_remote { tr("ui.term.hint_remote") } else { tr("ui.term.hint_local") }).font(egui::FontId::new(13.0, egui::FontFamily::Monospace)).desired_width(ui.available_width() - 104.0).margin(Margin::symmetric(10, 8)));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let can_run = !self.term_running && !self.term_input.trim().is_empty() && (!self.term_ssh || !self.data.settings.ssh_host.trim().is_empty());
                let btn = ui.add_enabled(can_run, egui::Button::new(RichText::new(if self.term_running { tr("ui.term.running") } else { tr("ui.term.run") }).size(13.0).color(p.on_accent).strong()).fill(p.accent).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(84.0, 32.0)));
                if (btn.clicked() || enter) && can_run {
                    run = true;
                }
            });
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(if self.term_ssh { tr("ui.term.note_ssh") } else { tr("ui.term.note_other") }).size(11.5).color(p.faint)).wrap());
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, tr("ui.term.output"), None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !log.is_empty() && theme::button(ui, &p, tr("ui.term.copy_cmds"), false, false).clicked() { copy_cmds = true; }
                    if log.iter().any(|e| e.code != 0) && theme::button(ui, &p, tr("ui.term.copy_errors"), false, false).clicked() { copy_errors = true; }
                    if !log.is_empty() && theme::button(ui, &p, tr("ui.term.copy_last_cmd"), false, false).clicked() { copy_last_cmd = true; }
                    if !log.is_empty() && theme::button(ui, &p, tr("ui.term.copy_exit_codes"), false, false).clicked() { copy_exit_codes = true; }
                    if !log.is_empty() && theme::button(ui, &p, tr("ui.term.copy_summary"), false, false).clicked() { copy_summary_t = true; }
                    if log.iter().any(|e| e.code == 0) && theme::button(ui, &p, tr("ui.term.clear_ok"), false, false).clicked() { clear_ok = true; }
                    if !log.is_empty() && theme::button(ui, &p, tr("ui.term.copy_all"), false, false).clicked() { copy_all_out = true; }
                    if !log.is_empty() && theme::button(ui, &p, tr("ui.term.copy_last"), false, false).clicked() { copy_last_out = true; }
                    if !log.is_empty() && theme::button(ui, &p, tr("ui.term.clear"), false, false).clicked() { clear = true; }
                });
            });
            if log.is_empty() && !self.term_running {
                ui.add_space(8.0);
                ui.label(RichText::new(tr("ui.term.empty")).size(13.0).color(p.muted));
                ui.add_space(8.0);
            }
            egui::ScrollArea::vertical().id_salt("term-scroll").max_height(430.0).stick_to_bottom(true).show(ui, |ui| {
                for entry in &log {
                    ui.horizontal(|ui| {
                        let (icon, col, badge) = if entry.ssh { ("⇢", p.good, "SSH") } else if entry.remote { ("⇄", p.accent, tr("ui.term.badge_remote_log")) } else { ("›", p.good, tr("ui.term.badge_local_log")) };
                        ui.label(RichText::new(icon).size(14.0).color(col).strong());
                        ui.label(RichText::new(entry.command.clone()).size(13.0).color(p.text).monospace());
                        theme::badge(ui, &p, badge, col);
                        ui.label(RichText::new(fmt_time(entry.ts)).size(11.0).color(p.faint));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            theme::badge(ui, &p, &tr("ui.term.exit").replace("{}", &entry.code.to_string()), if entry.code == 0 { p.good } else { p.warn });
                            if theme::small_button(ui, &p, tr("ui.term.copy")).clicked() { copy_out = Some(entry.output.clone()); }
                        });
                    });
                    egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(10)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if entry.output.trim().is_empty() {
                            ui.label(RichText::new(tr("ui.term.no_output")).size(12.0).color(p.faint).monospace());
                        } else {
                            ui.add(egui::Label::new(RichText::new(entry.output.trim_end()).size(12.5).color(p.text).monospace()).wrap());
                        }
                    });
                    ui.add_space(8.0);
                }
                if self.term_running {
                    let label = match &self.term_pending_remote {
                        Some(c) => tr("ui.term.waiting_remote").replace("{}", c.as_str()),
                        None if self.term_ssh => tr("ui.term.running_ssh").to_string(),
                        None => tr("ui.term.running").to_string(),
                    };
                    ui.label(RichText::new(label).size(12.5).color(p.muted));
                }
            });
        });

        if copy_summary_t {
            let failed = log.iter().filter(|e| e.code != 0).count();
            let txt = format!("{} command(s) run — {} failed", log.len(), failed);
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.term_summary_copied").to_string());
        }
        if copy_exit_codes {
            let txt = log.iter().map(|e| format!("{} → {}", e.command, e.code)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.exit_codes_copied").to_string());
        }
        if copy_last_cmd {
            if let Some(e) = log.last() {
                let c = e.command.clone();
                self.copy_text(&c, false);
                self.toast(tr("ui.toast.last_cmd_copied").to_string());
            }
        }
        if clear_ok {
            let before = log.len();
            self.term_log.retain(|e| e.code != 0);
            self.toast(tr("ui.toast.cleared_success").replacen("{}", &(before - self.term_log.len()).to_string(), 1));
        }
        if copy_errors {
            let txt = log.iter().filter(|e| e.code != 0).map(|e| format!("> {} (exit {})\n{}", e.command, e.code, e.output)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.failed_copied").to_string());
        }
        if copy_cmds {
            let txt = log.iter().map(|e| e.command.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.commands_copied").to_string());
        }
        if copy_all_out {
            let txt = log.iter().map(|e| format!("> {}\n{}", e.command, e.output)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.all_output_copied").to_string());
        }
        if copy_last_out {
            if let Some(last) = log.last() {
                let out = last.output.clone();
                self.copy_text(&out, false);
                self.toast(tr("ui.toast.last_output_copied").to_string());
            }
        }
        if let Some(out) = copy_out {
            self.copy_text(&out, false);
            self.toast(tr("ui.toast.output_copied").to_string());
        }
        if clear {
            self.term_log.clear();
        }
        if run {
            let cmd = self.term_input.trim().to_string();
            self.term_input.clear();
            if self.term_ssh {
                let host = self.data.settings.ssh_host.trim().to_string();
                if host.is_empty() {
                    self.toast(tr("ui.toast.need_ssh_host").to_string());
                } else {
                    self.term_running = true;
                    self.term_pending_remote = None;
                    terminal::run_ssh_async(host, self.data.settings.ssh_port, self.data.settings.ssh_user.clone(), cmd, self.events_tx.clone(), ui.ctx().clone());
                }
            } else if self.term_remote {
                let target = self.route_peer("terminal").map(|a| a.id);
                let sent = match &target { Some(id) => self.net.run_remote_to(id, &cmd), None => self.net.run_remote(&cmd) };
                if sent {
                    self.term_running = true;
                    self.term_pending_remote = Some(cmd);
                } else {
                    self.toast(tr("ui.toast.remote_not_sent").to_string());
                }
            } else {
                self.term_running = true;
                self.term_pending_remote = None;
                terminal::run_async(cmd, self.events_tx.clone(), ui.ctx().clone());
            }
        }
    }
}
