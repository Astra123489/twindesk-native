// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_files(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let pending: Vec<std::path::PathBuf> = self.pending_files.clone();
        let transfers: Vec<TransferRecord> = self.data.transfers.clone();
        let received_dir = self.paths.received_dir(&self.data);

        let mut pick_files = false;
        let mut clear_queue = false;
        let mut remove_idx: Option<usize> = None;
        let mut flick_idx: Option<usize> = None;
        let mut choose_flick = false;
        let mut choose_folder = false;
        let mut send_peer = false;
        let mut send_self = false;
        let mut cancel_id: Option<String> = None;
        let mut clear_done = false;
        let mut open_path: Option<String> = None;
        let mut show_path: Option<String> = None;
        let mut copy_path: Option<String> = None;
        let mut copy_queue = false;
        let mut copy_queue_names = false;
        let mut copy_queue_summary = false;
        let mut copy_received_paths = false;
        let mut copy_received_names = false;
        let mut copy_received_count = false;
        let mut copy_transfers = false;
        let mut copy_done_paths = false;
        let mut open_received = false;
        let mut change_received = false;
        let mut choose_drive = false;
        let mut sync_drive = false;
        let mut open_drive = false;
        let mut open_trash = false;
        let mut empty_trash = false;
        let mut add_shared = false;
        let mut remove_shared: Option<(Option<String>, usize)> = None;
        let mut send_shared: Option<(Option<String>, usize)> = None;
        let mut open_shared: Option<(Option<String>, usize)> = None;
        let mut shelf_move: Option<(usize, usize)> = None;
        let mut copy_qr_url = false;

        let ftabs = [("send", "Send & receive"), ("drive", "TwinDesk Drive"), ("shared", "Shared folders"), ("qr", "QR share"), ("smb", "SMB")];
        let fcur = ftabs[self.files_tab.min(4)].0;
        if let Some(v) = theme::segmented(ui, &p, &ftabs, fcur) {
            self.files_tab = ftabs.iter().position(|(k, _)| *k == v).unwrap_or(0);
        }
        ui.add_space(16.0);
        if self.files_tab == 0 {
        // Send card
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(theme::strong(tr("ui.files.send_title"), 14.0, p.text));
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if let Some(a) = &active {
                        theme::badge(ui, &p, &tr("ui.files.ready").replace("{}", &a.name.to_uppercase()), p.good);
                    } else {
                        theme::badge(ui, &p, tr("ui.files.no_device"), p.warn);
                    }
                });
            });
            ui.add_space(4.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("⇧").size(26.0).color(p.accent));
                    ui.label(RichText::new(tr("ui.files.drop_here")).size(14.0).color(p.text).strong());
                    ui.label(RichText::new(tr("ui.files.or_choose")).size(12.0).color(p.muted));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if theme::button(ui, &p, tr("ui.files.choose_files"), true, false).clicked() {
                            pick_files = true;
                        }
                        if theme::button(ui, &p, tr("ui.files.choose_flick"), false, false).on_hover_text(tr("ui.files.choose_flick_hint")).clicked() {
                            choose_flick = true;
                        }
                    });
                    ui.label(RichText::new(if active.is_some() { tr("ui.files.flick_hint_on") } else { tr("ui.files.flick_hint_off") }).size(11.5).color(p.faint));
                });
            });
            ui.add_space(8.0);
            if pending.is_empty() {
                ui.label(RichText::new(tr("ui.files.shelf_empty")).size(12.5).color(p.muted));
            } else {
                for (i, path) in pending.iter().enumerate() {
                    let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| path.display().to_string());
                    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                    let row_id = egui::Id::new(("files_shelf_row", i));
                    let frame = egui::Frame::new().inner_margin(Margin::symmetric(0, 1));
                    let (_, dropped) = ui.dnd_drop_zone::<usize, ()>(frame, |ui| {
                        ui.horizontal(|ui| {
                            ui.dnd_drag_source(row_id, i, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("⠿").size(13.0).color(p.faint)).on_hover_text(tr("ui.files.drag_hint"));
                                    ui.label(RichText::new("▤").size(13.0).color(p.accent));
                                    ui.label(RichText::new(&name).size(13.0).color(p.text));
                                    ui.label(RichText::new(fmt_bytes(size)).size(11.5).color(p.faint));
                                });
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if theme::small_button(ui, &p, tr("ui.files.remove")).clicked() {
                                    remove_idx = Some(i);
                                }
                                if active.is_some() && theme::small_button(ui, &p, tr("ui.files.flick_btn")).on_hover_text(tr("ui.files.flick_btn_hint")).clicked() {
                                    flick_idx = Some(i);
                                }
                            });
                        });
                    });
                    if let Some(from) = dropped {
                        let from = *from;
                        if from != i { shelf_move = Some((from, i)); }
                    }
                }
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let can_send = !pending.is_empty() && active.is_some();
                let label = if let Some(a) = &active { tr("ui.files.send_to").replace("{}", &a.name) } else { tr("ui.files.connect_to_send").to_string() };
                let resp = theme::primary_enabled(ui, &p, &label, can_send, 0.0, 30.0);
                if resp.clicked() {
                    send_peer = true;
                }
                if theme::button(ui, &p, tr("ui.files.send_test"), false, false).on_hover_text(tr("ui.files.send_test_hint")).clicked() {
                    send_self = true;
                }
                if active.is_some() && theme::button(ui, &p, tr("ui.files.send_folder"), false, false).on_hover_text(tr("ui.files.send_folder_hint")).clicked() {
                    choose_folder = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, tr("ui.files.copy_paths"), false, false).clicked() {
                    copy_queue = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, tr("ui.files.copy_names"), false, false).clicked() {
                    copy_queue_names = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, tr("ui.drop.copy_summary"), false, false).clicked() {
                    copy_queue_summary = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, tr("ui.files.clear_queue"), false, false).clicked() {
                    clear_queue = true;
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let mut flick = self.data.settings.flick_auto_send;
                if theme::toggle(ui, &p, &mut flick, true) {
                    self.data.settings.flick_auto_send = flick;
                    self.save();
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(tr("ui.files.flick_auto")).size(13.0).color(p.text));
                    ui.label(RichText::new(tr("ui.files.flick_auto_hint")).size(11.5).color(p.muted));
                });
            });
        });
        ui.add_space(12.0);

        // Transfers
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, tr("ui.files.transfers_title"), Some(tr("ui.files.transfers_sub")));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !transfers.is_empty() && theme::button(ui, &p, tr("ui.files.clear_finished"), false, false).clicked() {
                        clear_done = true;
                    }
                    if !transfers.is_empty() && theme::button(ui, &p, tr("ui.dev.copy_list"), false, false).clicked() {
                        copy_transfers = true;
                    }
                    if transfers.iter().any(|t| t.status == "done" && !t.path.is_empty()) && theme::button(ui, &p, tr("ui.files.copy_done_paths"), false, false).clicked() {
                        copy_done_paths = true;
                    }
                });
            });
            if transfers.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(tr("ui.files.no_transfers")).size(13.0).color(p.muted));
                ui.add_space(6.0);
            }
            for t in &transfers {
                let frac = if t.total > 0 { t.bytes as f32 / t.total as f32 } else { 0.0 };
                let (col, status_txt) = match t.status.as_str() {
                    "done" => (p.good, tr("ui.files.st_done").to_string()),
                    "failed" => (p.bad, if t.error.is_empty() { tr("ui.files.st_failed").to_string() } else { tr("ui.files.st_failed_why").replace("{}", &t.error) }),
                    "canceled" => (p.warn, tr("ui.files.st_canceled").to_string()),
                    _ => (p.accent, tr("ui.files.st_sending").replacen("{}", &fmt_bytes(t.bytes), 1).replacen("{}", &fmt_bytes(t.total), 1)),
                };
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if t.direction == "out" { "↑" } else { "↓" }).size(15.0).color(col).strong());
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 100.0).max(120.0));
                            ui.add(egui::Label::new(RichText::new(t.name.clone()).size(13.0).color(p.text)).truncate());
                            ui.label(RichText::new(format!("{} · {} · {}", if t.direction == "out" { tr("ui.files.dir_out") } else { tr("ui.files.dir_in") }, fmt_bytes(t.total), status_txt)).size(11.0).color(if t.status == "failed" { p.bad } else { p.faint }));
                            if t.status == "sending" || t.status == "queued" {
                                theme::progress_bar(ui, &p, frac, ui.available_width(), col);
                            }
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if t.status == "sending" && t.direction == "out" {
                                if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() {
                                    cancel_id = Some(t.id.clone());
                                }
                            }
                            if t.status == "done" && !t.path.is_empty() && std::path::Path::new(&t.path).exists() {
                                if theme::small_button(ui, &p, tr("ui.files.open")).on_hover_text(tr("ui.files.open_hint")).clicked() {
                                    open_path = Some(t.path.clone());
                                }
                                if theme::small_button(ui, &p, tr("ui.files.folder")).on_hover_text(tr("ui.files.folder_hint")).clicked() {
                                    show_path = Some(t.path.clone());
                                }
                                if theme::small_button(ui, &p, tr("ui.files.path")).on_hover_text(tr("ui.files.path_hint")).clicked() {
                                    copy_path = Some(t.path.clone());
                                }
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
        });
        ui.add_space(12.0);
        }

        if self.files_tab == 1 {
        // TwinDesk Drive (basic, one-way push)
        let drive_dir = self.data.settings.drive_dir.clone();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.files.drive_title"), Some(tr("ui.files.drive_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.files.drive_badge"), p.warn);
                });
            });
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(if drive_dir.is_empty() { tr("ui.files.drive_none").to_string() } else { drive_dir.clone() }).size(12.5).color(if drive_dir.is_empty() { p.muted } else { p.text }).monospace());
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.files.choose_folder"), false, false).clicked() { choose_drive = true; }
                let can_sync = !drive_dir.is_empty() && active.is_some();
                let btn_label = if active.is_some() { tr("ui.files.sync_now") } else { tr("ui.files.connect_to_sync") };
                if theme::primary_enabled(ui, &p, btn_label, can_sync, 0.0, 30.0).clicked() { sync_drive = true; }
                if !drive_dir.is_empty() && theme::button(ui, &p, tr("ui.api.open_folder"), false, false).clicked() { open_drive = true; }
                if !drive_dir.is_empty() && theme::button(ui, &p, tr("ui.files.open_trash"), false, false).clicked() { open_trash = true; }
                if !drive_dir.is_empty() {
                    let label = if self.drive_trash_confirm { tr("ui.files.confirm_trash") } else { tr("ui.files.empty_trash") };
                    if theme::button(ui, &p, label, false, true).clicked() { empty_trash = true; }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let mut auto = self.data.settings.drive_auto;
                if theme::toggle(ui, &p, &mut auto, true) {
                    self.data.settings.drive_auto = auto;
                    self.save();
                }
                ui.label(RichText::new(tr("ui.files.drive_auto")).size(12.5).color(p.text));
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.files.drive_howto")).size(11.5).color(p.faint));
        });
        ui.add_space(12.0);
        }

        let active_name = active.as_ref().map(|a| a.name.clone());
        if self.files_tab == 2 {
        // Shared folders: global ones ("Any computer") plus per-computer ones added while connected to that computer
        let mut rows: Vec<(Option<String>, usize, String)> = self.data.settings.shared_folders.iter().enumerate().map(|(i, d)| (None, i, d.clone())).collect();
        for (dev, list) in &self.data.settings.device_shared_folders {
            for (i, d) in list.iter().enumerate() {
                rows.push((Some(dev.clone()), i, d.clone()));
            }
        }
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.files.shared_title"), Some(tr("ui.files.shared_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, tr("ui.files.add_folder"), false, false).clicked() { add_shared = true; }
                });
            });
            if rows.is_empty() {
                ui.label(RichText::new(tr("ui.files.shared_empty")).size(12.5).color(p.muted));
            }
            for (device, i, dir) in &rows {
                let connected = device.is_none() || active_name.as_deref() == device.as_deref();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("▸").size(13.0).color(if connected { p.accent } else { p.faint }));
                    ui.add(egui::Label::new(RichText::new(dir.clone()).size(12.0).color(p.text).monospace()).truncate());
                    let badge = device.clone().unwrap_or_else(|| tr("ui.files.shared_all").to_string());
                    theme::badge(ui, &p, &badge, if connected { p.good } else { p.faint });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::small_button(ui, &p, tr("ui.files.remove")).clicked() { remove_shared = Some((device.clone(), *i)); }
                        if connected && active.is_some() && theme::small_button(ui, &p, tr("ui.drop.send")).clicked() { send_shared = Some((device.clone(), *i)); }
                        if theme::small_button(ui, &p, tr("ui.files.open")).clicked() { open_shared = Some((device.clone(), *i)); }
                    });
                });
            }
        });
        ui.add_space(12.0);
        }

        // QR share values are needed by the handlers below even when another tab is open.
        let qr_port = self.web.as_ref().map(|w| w.port).unwrap_or(self.data.settings.web_port);
        let qr_scheme = if self.data.settings.web_https { "https" } else { "http" };
        let qr_url = format!("{qr_scheme}://{}:{}?k={}", self.last_ip, qr_port, self.data.settings.web_token);
        let qr_web_on = self.data.settings.web_enabled;
        if self.files_tab == 3 {
        // QR share: a phone on the same Wi-Fi scans the TwinDesk Web URL to browse Received files, upload and Drop
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.files.qr_title"), Some(tr("ui.files.qr_hint")));
            if qr_web_on {
                ui.horizontal(|ui| {
                    crate::pages::iphone::draw_qr(ui, &qr_url, 150.0, tr("ui.iphone.qr_fail"));
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(RichText::new(qr_url.clone()).size(12.0).color(p.text).monospace()).wrap());
                        if theme::button(ui, &p, tr("ui.web.copy_url"), false, false).clicked() { copy_qr_url = true; }
                        ui.label(RichText::new(tr("ui.files.resume_hint")).size(11.5).color(p.faint));
                    });
                });
            } else {
                ui.label(RichText::new(tr("ui.files.qr_off")).size(12.5).color(p.muted));
                ui.label(RichText::new(tr("ui.files.resume_hint")).size(11.5).color(p.faint));
            }
        });
        ui.add_space(12.0);
        }

        if self.files_tab == 0 {
        // Received folder
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let n_recv = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).count()).unwrap_or(0);
            theme::section_title(ui, &p, tr("ui.files.received_title"), Some(&tr("ui.files.received_sub").replace("{}", &n_recv.to_string())));
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(received_dir.display().to_string()).size(12.5).color(p.text).monospace());
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.api.open_folder"), false, false).clicked() { open_received = true; }
                if theme::button(ui, &p, tr("ui.files.copy_paths"), false, false).clicked() { copy_received_paths = true; }
                if theme::button(ui, &p, tr("ui.files.copy_names"), false, false).clicked() { copy_received_names = true; }
                if theme::button(ui, &p, tr("ui.files.copy_count"), false, false).clicked() { copy_received_count = true; }
                if theme::button(ui, &p, tr("ui.files.change_folder"), false, false).clicked() { change_received = true; }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.files.more_note")).size(11.5).color(p.faint));
        });
        }

        // Apply actions
        if pick_files {
            if let Some(paths) = rfd::FileDialog::new().set_title("Choose files to send").pick_files() {
                for path in paths {
                    if !self.pending_files.contains(&path) {
                        self.pending_files.push(path);
                    }
                }
                self.save_pending();
            }
        }
        if choose_flick {
            if let Some(paths) = rfd::FileDialog::new().set_title("Choose files to Flick").pick_files() {
                self.flick_files(paths);
            }
        }
        if choose_folder {
            if let Some(dir) = rfd::FileDialog::new().set_title("Choose a folder to send").pick_folder() {
                self.send_folder_to_peer(dir);
            }
        }
        if let Some(i) = remove_idx {
            if i < self.pending_files.len() {
                self.pending_files.remove(i);
                self.save_pending();
            }
        }
        if copy_qr_url {
            self.copy_text(&qr_url, false);
            self.toast(tr("ui.toast.web_url_copied").to_string());
        }
        if let Some((from, to)) = shelf_move {
            if reorder_item(&mut self.pending_files, from, to) {
                self.save_pending();
            }
        }
        if clear_queue {
            self.pending_files.clear();
            self.save_pending();
        }
        if clear_done {
            self.data.transfers.retain(|t| t.status == "sending" || t.status == "queued");
            self.save();
        }
        if let Some(id) = cancel_id {
            self.net.cancel_file(&id);
        }
        if self.files_tab == 4 {
        // SMB share helper
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.files.smb_title"), Some(tr("ui.files.smb_sub")));
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr("ui.files.smb_name")).size(12.5).color(p.muted));
                ui.add(egui::TextEdit::singleline(&mut self.smb_share_name).hint_text(crate::services::smb::DEFAULT_SHARE).desired_width(170.0).margin(Margin::symmetric(8, 6)));
                let typed = self.smb_share_name.trim().to_string();
                if typed.is_empty() {
                    ui.label(RichText::new(tr("ui.files.smb_hint")).size(11.5).color(p.faint));
                } else if crate::services::smb::valid_share_name(&typed) {
                    ui.label(RichText::new(tr("ui.files.smb_valid")).size(11.5).color(p.good));
                } else {
                    ui.label(RichText::new(tr("ui.files.smb_invalid").replace("{}", crate::services::smb::DEFAULT_SHARE)).size(11.5).color(p.warn));
                }
            });
            let name = {
                let typed = self.smb_share_name.trim();
                if crate::services::smb::valid_share_name(typed) { typed.to_string() } else { crate::services::smb::DEFAULT_SHARE.to_string() }
            };
            let (create, remove) = crate::services::smb::share_commands_named(&received_dir, &name);
            let unc = crate::services::smb::unc_path(&name);
            let fw = crate::services::smb::firewall_command(&name);
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(create.clone()).size(11.0).color(p.muted).monospace()).wrap());
                if theme::small_button(ui, &p, tr("ui.files.copy_share_cmd")).clicked() {
                    self.copy_text(&create, false);
                    self.toast(tr("ui.toast.f_smb_cmd_copied").to_string());
                }
            });
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(fw.clone()).size(11.0).color(p.muted).monospace()).wrap());
                if theme::small_button(ui, &p, tr("ui.files.copy_fw_cmd")).clicked() {
                    self.copy_text(&fw, false);
                    self.toast(tr("ui.toast.f_fw_cmd_copied").to_string());
                }
            });
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(remove.clone()).size(11.0).color(p.muted).monospace()).wrap());
                if theme::small_button(ui, &p, tr("ui.files.copy_rm_cmd")).clicked() {
                    self.copy_text(&remove, false);
                    self.toast(tr("ui.toast.f_smb_remove_copied").to_string());
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr("ui.files.unc_label").replace("{}", &unc)).size(12.0).color(p.text).monospace());
                if theme::small_button(ui, &p, tr("ui.files.copy_unc")).clicked() {
                    self.copy_text(&unc, false);
                    self.toast(tr("ui.toast.f_unc_copied").to_string());
                }
                if theme::small_button(ui, &p, tr("ui.files.open_explorer")).on_hover_text(tr("ui.files.open_explorer_hint")).clicked() {
                    if let Err(e) = crate::platform::open_external(&unc) {
                        self.toast(tr("ui.toast.f_explorer_failed").replacen("{}", &format!("{e}"), 1));
                    }
                }
            });
            ui.label(RichText::new(tr("ui.files.smb_note").replace("{}", &unc)).size(11.0).color(p.faint));
        });
        ui.add_space(12.0);
        }
        // SMB share manager: list, create and remove folder shares directly (changes need elevation)
        let mut smb_refresh = false;
        let mut smb_create = false;
        let mut smb_remove: Option<String> = None;
        let mut smb_cancel = false;
        let mut smb_arm: Option<String> = None;
        if !self.smb_shares_loaded {
            self.smb_shares_loaded = true;
            match crate::services::smb::list_shares() {
                Ok(list) => self.smb_shares = list,
                Err(e) => self.smb_msg = Some((false, e)),
            }
        }
        let share_name_now = {
            let typed = self.smb_share_name.trim();
            if crate::services::smb::valid_share_name(typed) { typed.to_string() } else { crate::services::smb::DEFAULT_SHARE.to_string() }
        };
        if self.files_tab == 4 {
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.files.shares_title"), Some(tr("ui.files.shares_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, tr("ui.files.shares_create"), true, false).on_hover_text(format!("net share {share_name_now}=\"{}\" /GRANT:Everyone,READ", received_dir.display())).clicked() { smb_create = true; }
                    if theme::button(ui, &p, tr("ui.phone.refresh"), false, false).clicked() { smb_refresh = true; }
                });
            });
            ui.add_space(6.0);
            if self.smb_shares.is_empty() {
                ui.label(RichText::new(tr("ui.files.shares_none")).size(13.0).color(p.muted));
            }
            for (sname, spath) in &self.smb_shares {
                ui.horizontal(|ui| {
                    theme::badge(ui, &p, sname, if sname.ends_with('$') { p.faint } else { p.accent });
                    ui.add(egui::Label::new(RichText::new(spath.clone()).size(11.5).color(p.muted).monospace()).truncate());
                    if !sname.ends_with('$') {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if self.smb_remove_confirm.as_deref() == Some(sname.as_str()) {
                                if theme::small_button(ui, &p, tr("ui.files.shares_confirm")).clicked() { smb_remove = Some(sname.clone()); }
                                if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() { smb_cancel = true; }
                            } else if theme::small_button(ui, &p, tr("ui.files.remove")).clicked() {
                                smb_arm = Some(sname.clone());
                            }
                        });
                    }
                });
                ui.add_space(2.0);
            }
            if let Some((ok, msg)) = &self.smb_msg {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
        });
        }
        if let Some(n) = smb_arm { self.smb_remove_confirm = Some(n); }
        if smb_cancel { self.smb_remove_confirm = None; }
        if smb_refresh {
            match crate::services::smb::list_shares() {
                Ok(list) => { let n = list.len(); self.smb_shares = list; self.smb_msg = Some((true, tr("ui.files.shares_count").replace("{}", &n.to_string()))); }
                Err(e) => self.smb_msg = Some((false, e)),
            }
        }
        if smb_create {
            match crate::services::smb::create_share(&share_name_now, &received_dir) {
                Ok(_) => {
                    self.smb_msg = Some((true, format!("{} {share_name_now}", tr("ui.files.shares_create"))));
                    self.data.push_activity_key("files", "ui.act.smb_created", &[&share_name_now]);
                    self.save();
                    if let Ok(list) = crate::services::smb::list_shares() { self.smb_shares = list; }
                }
                Err(e) => self.smb_msg = Some((false, e)),
            }
        }
        if let Some(sname) = smb_remove {
            self.smb_remove_confirm = None;
            match crate::services::smb::remove_share(&sname) {
                Ok(_) => {
                    self.smb_shares.retain(|(n, _)| n != &sname);
                    self.smb_msg = Some((true, format!("{} {sname}", tr("ui.files.remove"))));
                    self.data.push_activity_key("files", "ui.act.smb_removed", &[&sname]);
                    self.save();
                }
                Err(e) => self.smb_msg = Some((false, e)),
            }
        }
        ui.add_space(12.0);

        if let Some(i) = flick_idx {
            if i < self.pending_files.len() {
                let path = self.pending_files.remove(i);
                self.save_pending();
                self.flick_files(vec![path]);
            }
        }
        if send_peer {
            let files: Vec<_> = self.pending_files.drain(..).collect();
            self.save_pending();
            self.send_files_to_peer(files);
        }
        if send_self {
            let dir = self.paths.received_dir(&self.data);
            let _ = std::fs::create_dir_all(&dir);
            let files: Vec<_> = self.pending_files.drain(..).collect();
            self.save_pending();
            for path in files {
                let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
                let target = crate::net::unique_path(&dir, &name);
                let total = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let id = new_id("f");
                match std::fs::copy(&path, &target) {
                    Ok(_) => {
                        self.data.transfers.insert(0, TransferRecord { id, name: name.clone(), direction: "in".into(), bytes: total, total, status: "done".into(), path: target.to_string_lossy().to_string(), ts: now_ms(), error: String::new() });
                        self.data.push_activity_key("files", "ui.act.copied_local_test", &[&name]);
                        self.toast(tr("ui.toast.f_copied_received").replacen("{}", &name, 1));
                    }
                    Err(e) => {
                        self.data.transfers.insert(0, TransferRecord { id, name: name.clone(), direction: "in".into(), bytes: 0, total, status: "failed".into(), path: String::new(), ts: now_ms(), error: e.to_string() });
                        self.toast(tr("ui.toast.f_copy_failed").replacen("{}", &format!("{e}"), 1));
                    }
                }
            }
            self.data.transfers.truncate(50);
            self.save();
        }
        if choose_drive {
            if let Some(dir) = rfd::FileDialog::new().set_title("Choose the TwinDesk Drive folder").pick_folder() {
                self.data.settings.drive_dir = dir.to_string_lossy().to_string();
                self.net.set_drive_dir(dir.clone());
                self.data.push_activity_key("files", "ui.act.drive_dir_set", &[&dir.display().to_string()]);
                self.save();
                self.toast(tr("ui.toast.f_drive_saved").to_string());
            }
        }
        if sync_drive {
            let dir = std::path::PathBuf::from(self.data.settings.drive_dir.clone());
            if !dir.is_dir() {
                self.toast(tr("ui.toast.f_drive_missing").to_string());
            } else if !self.connected() {
                self.toast(tr("ui.toast.f_drive_need_peer").to_string());
            } else {
                self.net.set_drive_dir(dir);
                let target = self.route_peer("drive").map(|a| a.id);
                match self.net.start_drive_sync_to(target) {
                    Ok(_) => {
                        self.data.push_activity_key("files", "ui.act.drive_sync_started", &[]);
                        self.save();
                        self.toast(tr("ui.toast.f_drive_started").to_string());
                    }
                    Err(e) => self.toast(e),
                }
            }
        }
        if open_drive {
            crate::store::open_folder(&std::path::PathBuf::from(self.data.settings.drive_dir.clone()));
        }
        if open_trash {
            let trash = std::path::PathBuf::from(&self.data.settings.drive_dir).join(".trash");
            let _ = std::fs::create_dir_all(&trash);
            crate::store::open_folder(&trash);
        }
        if empty_trash {
            if !self.drive_trash_confirm {
                self.drive_trash_confirm = true;
                self.toast(tr("ui.toast.f_trash_confirm").to_string());
            } else {
                let trash = std::path::PathBuf::from(&self.data.settings.drive_dir).join(".trash");
                let mut removed = 0usize;
                if let Ok(rd) = std::fs::read_dir(&trash) {
                    for e in rd.flatten() {
                        let p = e.path();
                        let ok = if p.is_dir() { std::fs::remove_dir_all(&p).is_ok() } else { std::fs::remove_file(&p).is_ok() };
                        if ok { removed += 1; }
                    }
                }
                self.drive_trash_confirm = false;
                self.data.push_activity_key("files", "ui.act.trash_emptied", &[&removed.to_string()]);
                self.save();
                self.toast(tr("ui.toast.f_trash_emptied").replacen("{}", &removed.to_string(), 1));
            }
        }
        if add_shared {
            // While connected to a computer the new folder belongs to that computer; otherwise it is shared with any computer.
            let target = active_name.clone();
            let count = match &target {
                Some(d) => self.data.settings.device_shared_folders.get(d).map(|v| v.len()).unwrap_or(0),
                None => self.data.settings.shared_folders.len(),
            };
            if count >= 10 {
                self.toast(tr("ui.toast.f_shared_limit").to_string());
            } else if let Some(dir) = rfd::FileDialog::new().set_title("Add a shared folder").pick_folder() {
                let p = dir.to_string_lossy().to_string();
                match &target {
                    Some(d) => {
                        let list = self.data.settings.device_shared_folders.entry(d.clone()).or_default();
                        if !list.contains(&p) {
                            list.push(p);
                            self.save();
                            self.toast(tr("ui.toast.f_shared_added").to_string());
                        }
                    }
                    None => {
                        if !self.data.settings.shared_folders.contains(&p) {
                            self.data.settings.shared_folders.push(p);
                            self.save();
                            self.toast(tr("ui.toast.f_shared_added").to_string());
                        }
                    }
                }
            }
        }
        if let Some((device, i)) = remove_shared {
            match device {
                Some(d) => {
                    let mut empty = false;
                    if let Some(list) = self.data.settings.device_shared_folders.get_mut(&d) {
                        if i < list.len() { list.remove(i); }
                        empty = list.is_empty();
                    }
                    if empty { self.data.settings.device_shared_folders.remove(&d); }
                    self.save();
                }
                None => {
                    if i < self.data.settings.shared_folders.len() {
                        self.data.settings.shared_folders.remove(i);
                        self.save();
                    }
                }
            }
        }
        if let Some((device, i)) = send_shared {
            let dir = match &device {
                Some(d) => self.data.settings.device_shared_folders.get(d).and_then(|v| v.get(i)).cloned(),
                None => self.data.settings.shared_folders.get(i).cloned(),
            };
            if let Some(dir) = dir {
                let path = std::path::PathBuf::from(&dir);
                if path.is_dir() {
                    self.data.push_activity_key("files", "ui.act.shared_folder_send", &[&dir]);
                    self.save();
                    self.send_folder_to_peer(path);
                } else {
                    self.toast(tr("ui.toast.f_shared_missing").to_string());
                }
            }
        }
        if let Some((device, i)) = open_shared {
            let dir = match &device {
                Some(d) => self.data.settings.device_shared_folders.get(d).and_then(|v| v.get(i)).cloned(),
                None => self.data.settings.shared_folders.get(i).cloned(),
            };
            if let Some(dir) = dir {
                crate::store::open_folder(&std::path::PathBuf::from(dir));
            }
        }
        if copy_done_paths {
            let txt = transfers.iter().filter(|t| t.status == "done" && !t.path.is_empty()).map(|t| t.path.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.f_done_paths_copied").to_string());
        }
        if copy_transfers {
            let txt = transfers.iter().map(|t| format!("{} · {} · {} · {}", t.name, t.direction, t.status, t.path)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.f_transfer_copied").to_string());
        }
        if copy_received_count {
            let n = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).count()).unwrap_or(0);
            let txt = format!("{n} file(s) in Received");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.f_recv_count_copied").to_string());
        }
        if copy_received_names {
            let mut names: Vec<String> = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
            names.sort();
            if names.is_empty() { self.toast(tr("ui.toast.f_recv_empty").to_string()); } else { let txt = names.join("\n"); self.copy_text(&txt, false); self.toast(tr("ui.toast.f_recv_names_copied").replacen("{}", &names.len().to_string(), 1)); }
        }
        if copy_received_paths {
            let mut paths: Vec<String> = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.path().to_string_lossy().to_string()).collect()).unwrap_or_default();
            paths.sort();
            if paths.is_empty() { self.toast(tr("ui.toast.f_recv_empty").to_string()); } else {
                let txt = paths.join("\n");
                self.copy_text(&txt, false);
                self.toast(tr("ui.toast.f_recv_paths_copied").replacen("{}", &paths.len().to_string(), 1));
            }
        }
        if copy_queue_summary {
            let total: u64 = pending.iter().map(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)).sum();
            let txt = format!("File Shelf: {} file(s), {} total", pending.len(), fmt_bytes(total));
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.f_queue_summary_copied").to_string());
        }
        if copy_queue_names {
            let txt = pending.iter().map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.f_queued_names_copied").to_string());
        }
        if copy_queue {
            let txt = pending.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>().join("\n");
            if !txt.is_empty() {
                self.copy_text(&txt, false);
                self.toast(tr("ui.toast.f_queued_paths_copied").replacen("{}", &pending.len().to_string(), 1));
            }
        }
        if let Some(path) = copy_path {
            self.copy_text(&path, false);
            self.toast(tr("ui.toast.f_path_copied").to_string());
        }
        if let Some(path) = show_path {
            crate::platform::show_in_folder(&path);
        }
        if let Some(path) = open_path {
            if let Err(e) = crate::platform::open_external(&path) {
                self.toast(tr("ui.toast.rez_open_failed").replacen("{}", &format!("{e}"), 1));
            }
        }
        if open_received {
            crate::store::open_folder(&received_dir);
        }
        if change_received {
            if let Some(dir) = rfd::FileDialog::new().set_title("Choose the Received files folder").pick_folder() {
                self.data.settings.received_dir = dir.to_string_lossy().to_string();
                self.net.set_received_dir(dir);
                self.save();
                self.toast(tr("ui.toast.f_recv_changed").to_string());
            }
        }
    }
}

/// Move the item at `from` to index `to` (draggable File Shelf rows). Returns false when nothing moved.
pub(crate) fn reorder_item<T>(list: &mut Vec<T>, from: usize, to: usize) -> bool {
    if from >= list.len() || to >= list.len() || from == to {
        return false;
    }
    let item = list.remove(from);
    list.insert(to, item);
    true
}

#[cfg(test)]
mod tests {
    use super::reorder_item;

    #[test]
    fn shelf_reorder_moves_items_and_ignores_bad_indices() {
        let mut v = vec!["a", "b", "c", "d"];
        assert!(reorder_item(&mut v, 0, 2));
        assert_eq!(v, vec!["b", "c", "a", "d"]);
        assert!(reorder_item(&mut v, 3, 0));
        assert_eq!(v, vec!["d", "b", "c", "a"]);
        assert!(!reorder_item(&mut v, 1, 1));
        assert!(!reorder_item(&mut v, 9, 0));
        assert!(!reorder_item(&mut v, 0, 9));
        assert_eq!(v, vec!["d", "b", "c", "a"]);
    }
}
