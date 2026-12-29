// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Diagnostics: ports, paths, live memory and recent events, with one-click copy for bug reports.
use crate::app::{TwinDeskApp, ELECTRON_BASELINE_WS_MB, VERSION};
use crate::catalog::PAGES;
use crate::model::*;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_diagnostics(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let ws_mb = self.mem.working_set as f64 / 1_048_576.0;
        let priv_mb = self.mem.private_bytes as f64 / 1_048_576.0;
        let data_size = std::fs::metadata(&self.paths.data_file).map(|m| m.len()).unwrap_or(0);
        let received = self.paths.received_dir(&self.data);
        let active = self.net.active();
        let paired = self.net.paired().len();
        let discovered = self.net.discovered().len();
        let activity: Vec<ActivityItem> = self.data.activity.iter().take(25).cloned().collect();
        let working = PAGES.iter().filter(|x| x.status == "working").count();
        let partial = PAGES.iter().filter(|x| x.status == "partial").count();
        let planned = PAGES.iter().filter(|x| x.status == "planned").count();
        let mut copy = false;
        let mut test_toast = false;
        let mut open_data = false;
        let mut open_recv = false;
        let mut disconnect = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.diag.title"), Some(tr("ui.diag.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, &format!("v{VERSION} · UPTIME {}", platform::uptime_text(self.started)), p.accent);
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.diag.copy_diag"), true, false).clicked() { copy = true; }
                if theme::button(ui, &p, tr("ui.diag.copy_sys"), false, false).clicked() {
                    let txt = format!("TwinDesk Native {VERSION}\nOS: {} {}\nProfile: {}\nLanguage: {}\nComputer: {}\nEncryption at rest: {}\nUptime: {}\nWorking set: {ws_mb:.1} MB\nPrivate: {priv_mb:.1} MB", std::env::consts::OS, std::env::consts::ARCH, self.paths.profile, self.data.settings.language, self.data.settings.device_name, if self.data.settings.clipboard_encrypt { "DPAPI on" } else { "off (plain text)" }, platform::uptime_text(self.started));
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.sys_info_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.diag.copy_events"), false, false).clicked() {
                    let txt = activity.iter().map(|a| format!("[{}] {} — {}", fmt_time(a.ts), a.kind, a.text)).collect::<Vec<_>>().join("\n");
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.recent_events_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.diag.copy_data"), false, false).clicked() {
                    let d = self.paths.dir.to_string_lossy().to_string();
                    self.copy_text(&d, false);
                    self.toast(tr("ui.toast.data_path_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.diag.copy_api"), false, false).clicked() {
                    let port = self.api.as_ref().map(|a| a.port).unwrap_or(self.data.settings.local_api_port);
                    let txt = format!("http://127.0.0.1:{port} (Local API {})", if self.data.settings.local_api_enabled { "on" } else { "off" });
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.api_url_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.diag.copy_firewall"), false, false).on_hover_text(tr("ui.diag.firewall_hint")).clicked() {
                    let txt = crate::services::shell_integration::firewall_script(self.data.settings.udp_port, self.data.settings.tcp_port, self.data.settings.udp_lane_port);
                    self.copy_text(&txt, false);
                    self.toast(tr("ui.toast.fw_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.diag.test_toast"), false, false).clicked() { test_toast = true; }
                if theme::button(ui, &p, tr("ui.diag.open_data"), false, false).clicked() { open_data = true; }
                if theme::button(ui, &p, tr("ui.diag.open_app"), false, false).clicked() {
                    if let Ok(exe) = std::env::current_exe() {
                        if let Some(dir) = exe.parent() { crate::store::open_folder(dir); }
                    }
                }
                if theme::button(ui, &p, tr("ui.diag.open_recv"), false, false).clicked() { open_recv = true; }
                if active.is_some() && theme::button(ui, &p, tr("ui.diag.disconnect"), false, true).clicked() { disconnect = true; }
            });
        });
        ui.add_space(12.0);

        ui.columns(2, |cols| {
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.diag.system"), None);
                theme::kv(ui, &p, tr("ui.diag.version"), &format!("TwinDesk Native {VERSION}"));
                theme::kv(ui, &p, "OS", &format!("{} {}", std::env::consts::OS, std::env::consts::ARCH));
                theme::kv(ui, &p, tr("ui.diag.profile"), &self.paths.profile);
                theme::kv(ui, &p, tr("ui.diag.computer_name"), &self.data.settings.device_name);
                theme::kv(ui, &p, tr("ui.diag.device_id"), &self.data.device_id);
                theme::kv(ui, &p, tr("ui.diag.data_file"), &format!("data.json ({})", fmt_bytes(data_size)));
                ui.add(egui::Label::new(RichText::new(self.paths.data_file.display().to_string()).size(10.5).color(p.faint).monospace()).wrap());
                let recv_name = received.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "received".into());
                theme::kv(ui, &p, tr("ui.diag.received_folder"), &recv_name);
                ui.add(egui::Label::new(RichText::new(received.display().to_string()).size(10.5).color(p.faint).monospace()).wrap());
                theme::kv(ui, &p, tr("ui.diag.catalogue"), &format!("{working} working · {partial} partial · {planned} planned"));
            });
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.diag.network"), None);
                theme::kv(ui, &p, tr("ui.diag.protocol"), "twindesk-native/1 (plain TCP prototype)");
                theme::kv(ui, &p, tr("ui.diag.tcp_listening"), &format!("0.0.0.0:{}", self.net.own_port()));
                theme::kv(ui, &p, tr("ui.diag.udp_discovery"), &format!("{} ({})", self.data.settings.udp_port, if self.data.settings.discovery_enabled { tr("ui.diag.state_on") } else { tr("ui.diag.state_off") }));
                theme::kv(ui, &p, tr("ui.diag.paired_computers"), &paired.to_string());
                theme::kv(ui, &p, tr("ui.diag.nearby_now"), &discovered.to_string());
                theme::kv(ui, &p, tr("ui.diag.connected_peer"), &active.as_ref().map(|a| format!("{} ({})", a.name, a.address)).unwrap_or_else(|| tr("ui.diag.state_none").to_string()));
                theme::kv(ui, &p, tr("ui.diag.remote_commands"), if self.data.settings.allow_remote_terminal { tr("ui.diag.state_allowed") } else { tr("ui.diag.state_off") });
                theme::kv(ui, &p, "TLS", "rustls 1.2/1.3 · self-signed · client pinning");
                if let Some(e) = self.net.bind_error() { ui.label(RichText::new(format!("⚠ {e}")).size(11.5).color(p.warn)); }
                if let Some(e) = self.net.discovery_error() { ui.label(RichText::new(format!("⚠ {e}")).size(11.5).color(p.warn)); }
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.diag.live_memory"), Some(tr("ui.diag.live_memory_sub")));
            ui.horizontal(|ui| {
                ui.label(theme::strong(format!("{ws_mb:.1} {}", tr("ui.diag.working_set")), 16.0, p.text));
                ui.label(RichText::new(format!("· {priv_mb:.1} MB private · {:.0} MB Electron baseline", ELECTRON_BASELINE_WS_MB)).size(12.5).color(p.muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let cut = (1.0 - ws_mb / ELECTRON_BASELINE_WS_MB).clamp(0.0, 1.0) * 100.0;
                    ui.label(theme::strong(format!("−{cut:.0}%"), 15.0, p.good));
                });
            });
            theme::progress_bar(ui, &p, (ws_mb / ELECTRON_BASELINE_WS_MB) as f32, ui.available_width(), p.good);
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.diag.recent_events"), Some(tr("ui.diag.recent_events_sub")));
            if activity.is_empty() {
                ui.label(RichText::new(tr("ui.diag.no_events")).size(13.0).color(p.muted));
            }
            egui::ScrollArea::vertical().id_salt("diag-scroll").max_height(260.0).show(ui, |ui| {
                for a in &activity {
                    let col = match a.kind.as_str() { "connection" => p.accent, "clipboard" => Color32::from_rgb(0x30, 0xb0, 0xc7), "files" => Color32::from_rgb(0x64, 0xd2, 0xff), "warn" => p.warn, _ => p.muted };
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.0, col);
                        ui.label(RichText::new(format!("{} · {}", fmt_time(a.ts), a.kind)).size(11.0).color(p.faint).monospace());
                        ui.label(RichText::new(a.display(&ui_lang)).size(12.5).color(p.text));
                    });
                }
            });
        });

        if copy {
            let report = format!(
                "TwinDesk Native diagnostics\nversion: {VERSION}\nos: {} {}\nprofile: {}\ncomputer: {}\ndevice_id: {}\ntcp_port: {}\nudp_port: {} (discovery {})\npaired: {paired}\nnearby: {discovered}\nconnected: {}\nremote_terminal_allowed: {}\nworking_set_mb: {ws_mb:.1}\nprivate_mb: {priv_mb:.1}\nelectron_baseline_ws_mb: {ELECTRON_BASELINE_WS_MB}\ndata_file: {data_file}\ndata_bytes: {data_size}\nreceived: {received_path}\ncatalogue: {working} working / {partial} partial / {planned} planned\n",
                std::env::consts::OS, std::env::consts::ARCH, self.paths.profile, self.data.settings.device_name, self.data.device_id,
                self.net.own_port(), self.data.settings.udp_port, self.data.settings.discovery_enabled,
                active.as_ref().map(|a| format!("{} @ {}", a.name, a.address)).unwrap_or_else(|| "none".into()),
                self.data.settings.allow_remote_terminal,
                data_file = self.paths.data_file.display(), received_path = received.display()
            );
            self.copy_text(&report, false);
            self.toast(tr("ui.toast.diag_copied").to_string());
        }
        if test_toast {
            platform::show_toast("TwinDesk Native", "Test notification — OS toasts are working.");
            self.toast(tr("ui.toast.toast_sent").to_string());
        }
        if open_data { crate::store::open_folder(&self.paths.dir); }
        if open_recv { crate::store::open_folder(&received); }
        if disconnect { self.net.disconnect(); }
        let _ = (CornerRadius::same(0), Margin::same(0), Stroke::NONE);
    }
}
