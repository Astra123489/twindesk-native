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
                    theme::section_title(ui, &p, "Shell", Some("Run commands on this computer, on the connected TwinDesk Native computer over the TLS peer session, or over SSH with the system OpenSSH client."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let (bt, bc) = if self.term_ssh { ("SSH · OPENSSH CLIENT", p.good) } else if self.term_remote { ("REMOTE · VIA TLS PEER", p.accent) } else { ("LOCAL · V0.3", p.warn) };
                    theme::badge(ui, &p, bt, bc);
                });
            });
            ui.add_space(6.0);

            // Target selector
            ui.horizontal(|ui| {
                ui.label(RichText::new("Run on").size(12.5).color(p.muted));
                let local_sel = !self.term_remote && !self.term_ssh;
                if ui.add(egui::Button::new(RichText::new("This computer").size(12.5).color(if local_sel { p.on_accent } else { p.text }).strong()).fill(if local_sel { p.accent } else { p.card_hi }).stroke(if local_sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0))).clicked() {
                    self.term_remote = false;
                    self.term_ssh = false;
                }
                let remote_label = match &active {
                    Some(a) => format!("Remote · {}", a.name),
                    None => "Remote (connect a device first)".to_string(),
                };
                let resp = ui.add_enabled(active.is_some(), egui::Button::new(RichText::new(remote_label).size(12.5).color(if self.term_remote { p.on_accent } else if active.is_some() { p.text } else { p.faint }).strong()).fill(if self.term_remote { p.accent } else { p.card_hi }).stroke(if self.term_remote { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0)));
                if resp.clicked() {
                    self.term_remote = true;
                    self.term_ssh = false;
                }
                let ssh_sel = self.term_ssh;
                if ui.add(egui::Button::new(RichText::new("SSH").size(12.5).color(if ssh_sel { p.on_accent } else { p.text }).strong()).fill(if ssh_sel { p.accent } else { p.card_hi }).stroke(if ssh_sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 28.0))).on_hover_text("Run through the system OpenSSH client (key/agent auth, no password prompt)").clicked() {
                    self.term_ssh = true;
                    self.term_remote = false;
                }
                if self.term_ssh {
                    theme::badge(ui, &p, "RUNS OVER SSH", p.good);
                } else if self.term_remote {
                    theme::badge(ui, &p, "RUNS ON THE OTHER COMPUTER", p.accent);
                }
            });
            ui.add_space(6.0);

            // SSH target fields
            if self.term_ssh {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Host").size(12.5).color(p.muted));
                    let h = ui.add(egui::TextEdit::singleline(&mut self.data.settings.ssh_host).hint_text("192.168.1.20").desired_width(170.0).margin(Margin::symmetric(10, 6)));
                    ui.label(RichText::new("User").size(12.5).color(p.muted));
                    let u = ui.add(egui::TextEdit::singleline(&mut self.data.settings.ssh_user).hint_text("Windows user name").desired_width(150.0).margin(Margin::symmetric(10, 6)));
                    ui.label(RichText::new("Port").size(12.5).color(p.muted));
                    let mut port = self.data.settings.ssh_port as u32;
                    let pr = ui.add(egui::DragValue::new(&mut port).range(1..=65535).speed(1));
                    if pr.changed() { self.data.settings.ssh_port = port as u16; }
                    if h.changed() || u.changed() || pr.changed() { self.save(); }
                });
                ui.add(egui::Label::new(RichText::new("Uses the system ssh client with BatchMode=yes, ConnectTimeout=6 and StrictHostKeyChecking=accept-new. Key or ssh-agent auth is required; the target needs an SSH server (OpenSSH Server on Windows).").size(11.5).color(p.faint)).wrap());
                if self.ssh_status.is_none() {
                    self.ssh_status = Some(crate::services::ssh::detect(&crate::services::ssh::ssh_dir()));
                }
                let ssh_dir = crate::services::ssh::ssh_dir();
                let st = self.ssh_status.clone().unwrap_or_default();
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    theme::badge(ui, &p, if st.client { "SSH CLIENT OK" } else { "NO SSH CLIENT" }, if st.client { p.good } else { p.bad });
                    theme::badge(ui, &p, if st.sshd_exe { "SSHD INSTALLED" } else { "SSHD NOT INSTALLED" }, if st.sshd_exe { p.good } else { p.warn });
                    theme::badge(ui, &p, if st.port_open { "PORT 22 OPEN" } else { "PORT 22 CLOSED" }, if st.port_open { p.good } else { p.faint });
                    theme::badge(ui, &p, if st.key_ready { "KEY READY" } else { "NO KEY" }, if st.key_ready { p.good } else { p.warn });
                    if st.authorized { theme::badge(ui, &p, "AUTHORIZED_KEYS OK", p.good); }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, "Check again", false, false).clicked() {
                        self.ssh_status = Some(crate::services::ssh::detect(&ssh_dir));
                    }
                    if theme::button(ui, &p, "Create / check key", true, false).on_hover_text("Runs ssh-keygen for an ed25519 key in ~/.ssh and adds it to authorized_keys").clicked() {
                        match crate::services::ssh::ensure_key(&ssh_dir) {
                            Ok(k) => {
                                self.ssh_msg = Some((true, format!("{} — {}", if k.created { "Created ed25519 key" } else { "Key already exists" }, k.path.display())));
                                self.data.push_activity("terminal", if k.created { "SSH ed25519 key created and authorized" } else { "SSH key checked" });
                                self.save();
                            }
                            Err(e) => self.ssh_msg = Some((false, e)),
                        }
                        self.ssh_status = Some(crate::services::ssh::detect(&ssh_dir));
                    }
                    if theme::button(ui, &p, "Copy admin setup", false, false).on_hover_text("Elevated shell commands to install and start OpenSSH Server on the target computer").clicked() {
                        let txt = format!("# Run in an elevated admin shell on the computer you want to connect to:\n{}", crate::services::ssh::setup_commands().join("\n"));
                        self.copy_text(&txt, false);
                        self.toast("SSH setup commands copied");
                    }
                    if theme::button(ui, &p, "Open .ssh folder", false, false).clicked() {
                        crate::store::open_folder(&ssh_dir);
                    }
                });
                if let Some((ok, msg)) = &self.ssh_msg {
                    ui.label(RichText::new(msg.clone()).size(11.5).color(if *ok { p.good } else { p.bad }));
                }
                ui.add(egui::Label::new(RichText::new("Installing/starting sshd needs Administrator rights, so it is not run from the app — copy the commands into an elevated admin shell on the target computer. Key generation and authorized_keys are handled here (no admin needed).").size(11.5).color(p.faint)).wrap());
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
                    ui.label(RichText::new("Allow the connected computer to run commands here").size(13.0).color(p.text));
                    ui.label(RichText::new("Off by default. The other side must be paired and connected; every command runs with your Windows user privileges over the TLS peer session.").size(11.5).color(p.muted));
                });
            });
            }
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                let resp = ui.add(egui::TextEdit::singleline(&mut self.term_input).hint_text(if self.term_ssh { "e.g. hostname   ·   whoami   ·   systeminfo (runs over SSH)" } else if self.term_remote { "e.g. hostname   ·   ipconfig /all   ·   dir (runs on the other computer)" } else { "e.g. ipconfig /all   ·   whoami   ·   dir" }).font(egui::FontId::new(13.0, egui::FontFamily::Monospace)).desired_width(ui.available_width() - 104.0).margin(Margin::symmetric(10, 8)));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let can_run = !self.term_running && !self.term_input.trim().is_empty() && (!self.term_ssh || !self.data.settings.ssh_host.trim().is_empty());
                let btn = ui.add_enabled(can_run, egui::Button::new(RichText::new(if self.term_running { "Running…" } else { "Run" }).size(13.0).color(p.on_accent).strong()).fill(p.accent).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(84.0, 32.0)));
                if (btn.clicked() || enter) && can_run {
                    run = true;
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(if self.term_ssh { "SSH mode runs the system ssh client; host key prompts are disabled with accept-new and password prompts fail fast (BatchMode)." } else { "Output is capped at 200 KB per command. Remote mode sends the command as a TerminalReq on the TLS peer link and waits for the other computer's reply." }).size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, "Output", None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !log.is_empty() && theme::button(ui, &p, "Copy cmds", false, false).clicked() { copy_cmds = true; }
                    if log.iter().any(|e| e.code != 0) && theme::button(ui, &p, "Copy errors", false, false).clicked() { copy_errors = true; }
                    if !log.is_empty() && theme::button(ui, &p, "Copy last cmd", false, false).clicked() { copy_last_cmd = true; }
                    if !log.is_empty() && theme::button(ui, &p, "Copy exit codes", false, false).clicked() { copy_exit_codes = true; }
                    if !log.is_empty() && theme::button(ui, &p, "Copy summary", false, false).clicked() { copy_summary_t = true; }
                    if log.iter().any(|e| e.code == 0) && theme::button(ui, &p, "Clear ok", false, false).clicked() { clear_ok = true; }
                    if !log.is_empty() && theme::button(ui, &p, "Copy all", false, false).clicked() { copy_all_out = true; }
                    if !log.is_empty() && theme::button(ui, &p, "Copy last", false, false).clicked() { copy_last_out = true; }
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
                        let (icon, col, badge) = if entry.ssh { ("⇢", p.good, "SSH") } else if entry.remote { ("⇄", p.accent, "REMOTE") } else { ("›", p.good, "LOCAL") };
                        ui.label(RichText::new(icon).size(14.0).color(col).strong());
                        ui.label(RichText::new(entry.command.clone()).size(13.0).color(p.text).monospace());
                        theme::badge(ui, &p, badge, col);
                        ui.label(RichText::new(fmt_time(entry.ts)).size(11.0).color(p.faint));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            theme::badge(ui, &p, &format!("EXIT {}", entry.code), if entry.code == 0 { p.good } else { p.warn });
                            if theme::small_button(ui, &p, "Copy").clicked() { copy_out = Some(entry.output.clone()); }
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
                        None if self.term_ssh => "Running over SSH…".to_string(),
                        None => "Running…".to_string(),
                    };
                    ui.label(RichText::new(label).size(12.5).color(p.muted));
                }
            });
        });

        if copy_summary_t {
            let failed = log.iter().filter(|e| e.code != 0).count();
            let txt = format!("{} command(s) run — {} failed", log.len(), failed);
            self.copy_text(&txt, false);
            self.toast("Terminal summary copied");
        }
        if copy_exit_codes {
            let txt = log.iter().map(|e| format!("{} → {}", e.command, e.code)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Exit codes copied");
        }
        if copy_last_cmd {
            if let Some(e) = log.last() {
                let c = e.command.clone();
                self.copy_text(&c, false);
                self.toast("Last command copied");
            }
        }
        if clear_ok {
            let before = log.len();
            self.term_log.retain(|e| e.code != 0);
            self.toast(format!("Cleared {} successful command(s)", before - self.term_log.len()));
        }
        if copy_errors {
            let txt = log.iter().filter(|e| e.code != 0).map(|e| format!("> {} (exit {})\n{}", e.command, e.code, e.output)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Failed commands copied");
        }
        if copy_cmds {
            let txt = log.iter().map(|e| e.command.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Commands copied");
        }
        if copy_all_out {
            let txt = log.iter().map(|e| format!("> {}\n{}", e.command, e.output)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("All output copied");
        }
        if copy_last_out {
            if let Some(last) = log.last() {
                let out = last.output.clone();
                self.copy_text(&out, false);
                self.toast("Last output copied");
            }
        }
        if let Some(out) = copy_out {
            self.copy_text(&out, false);
            self.toast("Output copied");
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
                    self.toast("Enter an SSH host first");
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
