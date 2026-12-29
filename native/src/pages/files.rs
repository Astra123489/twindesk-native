// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_files(&mut self, ui: &mut Ui) {
        let p = self.p;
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
        let mut remove_shared: Option<usize> = None;
        let mut send_shared: Option<usize> = None;
        let mut open_shared: Option<usize> = None;

        // Send card
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Send files", Some("Pick files, drop them anywhere on this window, or Flick them straight to the connected computer. Queued files are sent in 128 KB chunks."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if let Some(a) = &active {
                        theme::badge(ui, &p, &format!("READY · {}", a.name.to_uppercase()), p.good);
                    } else {
                        theme::badge(ui, &p, "NO DEVICE CONNECTED", p.warn);
                    }
                });
            });
            ui.add_space(4.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("⇧").size(26.0).color(p.accent));
                    ui.label(RichText::new("Drop files here").size(14.0).color(p.text).strong());
                    ui.label(RichText::new("or choose them from disk").size(12.0).color(p.muted));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if theme::button(ui, &p, "Choose files…", true, false).clicked() {
                            pick_files = true;
                        }
                        if theme::button(ui, &p, "Choose & Flick ⚡", false, false).on_hover_text("Pick files and send them straight to the connected computer with the Flick animation").clicked() {
                            choose_flick = true;
                        }
                    });
                    ui.label(RichText::new(if active.is_some() { "Flick sends straight to the connected computer; the queue below is your File Shelf." } else { "Connect a computer to Flick; files wait on the File Shelf below." }).size(11.5).color(p.faint));
                });
            });
            ui.add_space(8.0);
            if pending.is_empty() {
                ui.label(RichText::new("File Shelf is empty — queued files survive restarts.").size(12.5).color(p.muted));
            } else {
                for (i, path) in pending.iter().enumerate() {
                    let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| path.display().to_string());
                    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("▤").size(13.0).color(p.accent));
                        ui.label(RichText::new(name).size(13.0).color(p.text));
                        ui.label(RichText::new(fmt_bytes(size)).size(11.5).color(p.faint));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::small_button(ui, &p, "Remove").clicked() {
                                remove_idx = Some(i);
                            }
                            if active.is_some() && theme::small_button(ui, &p, "Flick ⚡").on_hover_text("Send this file to the connected computer right now (native Flick quick-send; edge-throw animation is still planned)").clicked() {
                                flick_idx = Some(i);
                            }
                        });
                    });
                }
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let can_send = !pending.is_empty() && active.is_some();
                let label = if let Some(a) = &active { format!("Send to {}", a.name) } else { "Connect to send files".to_string() };
                let resp = ui.add_enabled(can_send, egui::Button::new(RichText::new(label).size(13.0).color(if can_send { p.on_accent } else { p.faint }).strong()).fill(if can_send { p.accent } else { p.card_hi }).stroke(if can_send { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 30.0)));
                if resp.clicked() {
                    send_peer = true;
                }
                if theme::button(ui, &p, "Send to this PC (test)", false, false).on_hover_text("Copies the queued files into the Received folder — useful for trying the queue without a peer.").clicked() {
                    send_self = true;
                }
                if active.is_some() && theme::button(ui, &p, "Send folder…", false, false).on_hover_text("Pick a folder and send all its files recursively (max 200) to the connected computer").clicked() {
                    choose_folder = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, "Copy paths", false, false).clicked() {
                    copy_queue = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, "Copy names", false, false).clicked() {
                    copy_queue_names = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, "Copy summary", false, false).clicked() {
                    copy_queue_summary = true;
                }
                if !pending.is_empty() && theme::button(ui, &p, "Clear queue", false, false).clicked() {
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
                    ui.label(RichText::new("Flick: send dropped files immediately").size(13.0).color(p.text));
                    ui.label(RichText::new("When on and a computer is connected, dropping files on the window sends them at once instead of queueing them. Edge-throw gestures, animations and the File Shelf are still planned.").size(11.5).color(p.muted));
                });
            });
        });
        ui.add_space(12.0);

        // Transfers
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, "Transfers", Some("Incoming and outgoing files, newest first."));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !transfers.is_empty() && theme::button(ui, &p, "Clear finished", false, false).clicked() {
                        clear_done = true;
                    }
                    if !transfers.is_empty() && theme::button(ui, &p, "Copy list", false, false).clicked() {
                        copy_transfers = true;
                    }
                    if transfers.iter().any(|t| t.status == "done" && !t.path.is_empty()) && theme::button(ui, &p, "Copy done paths", false, false).clicked() {
                        copy_done_paths = true;
                    }
                });
            });
            if transfers.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new("No transfers yet.").size(13.0).color(p.muted));
                ui.add_space(6.0);
            }
            for t in &transfers {
                let frac = if t.total > 0 { t.bytes as f32 / t.total as f32 } else { 0.0 };
                let (col, status_txt) = match t.status.as_str() {
                    "done" => (p.good, "Done".to_string()),
                    "failed" => (p.bad, format!("Failed{}", if t.error.is_empty() { String::new() } else { format!(" · {}", t.error) })),
                    "canceled" => (p.warn, "Canceled".to_string()),
                    _ => (p.accent, format!("Sending {} / {}", fmt_bytes(t.bytes), fmt_bytes(t.total))),
                };
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if t.direction == "out" { "↑" } else { "↓" }).size(15.0).color(col).strong());
                        ui.vertical(|ui| {
                            ui.set_width((ui.available_width() - 100.0).max(120.0));
                            ui.add(egui::Label::new(RichText::new(t.name.clone()).size(13.0).color(p.text)).truncate());
                            ui.label(RichText::new(format!("{} · {} · {}", if t.direction == "out" { "To peer" } else { "Received" }, fmt_bytes(t.total), status_txt)).size(11.0).color(if t.status == "failed" { p.bad } else { p.faint }));
                            if t.status == "sending" || t.status == "queued" {
                                theme::progress_bar(ui, &p, frac, ui.available_width(), col);
                            }
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if t.status == "sending" && t.direction == "out" {
                                if theme::small_button(ui, &p, "Cancel").clicked() {
                                    cancel_id = Some(t.id.clone());
                                }
                            }
                            if t.status == "done" && !t.path.is_empty() && std::path::Path::new(&t.path).exists() {
                                if theme::small_button(ui, &p, "Open").on_hover_text("Open this file with the default app").clicked() {
                                    open_path = Some(t.path.clone());
                                }
                                if theme::small_button(ui, &p, "Folder").on_hover_text("Show this file in its folder").clicked() {
                                    show_path = Some(t.path.clone());
                                }
                                if theme::small_button(ui, &p, "Path").on_hover_text("Copy the file path").clicked() {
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

        // TwinDesk Drive (basic, one-way push)
        let drive_dir = self.data.settings.drive_dir.clone();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "TwinDesk Drive (basic)", Some("Two-way folder sync between paired computers. Sync now exchanges a file manifest over TLS and each side pulls the files it lacks or has older. The other computer must also choose its Drive folder."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, "TWO-WAY MANIFEST SYNC · V0.6", p.warn);
                });
            });
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(if drive_dir.is_empty() { "No Drive folder chosen yet.".to_string() } else { drive_dir.clone() }).size(12.5).color(if drive_dir.is_empty() { p.muted } else { p.text }).monospace());
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, "Choose folder…", false, false).clicked() { choose_drive = true; }
                let can_sync = !drive_dir.is_empty() && active.is_some();
                let btn = egui::Button::new(RichText::new(if active.is_some() { "Sync now" } else { "Connect to sync" }).size(13.0).color(if can_sync { p.on_accent } else { p.faint }).strong()).fill(if can_sync { p.accent } else { p.card_hi }).stroke(if can_sync { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 30.0));
                if ui.add_enabled(can_sync, btn).clicked() { sync_drive = true; }
                if !drive_dir.is_empty() && theme::button(ui, &p, "Open folder", false, false).clicked() { open_drive = true; }
                if !drive_dir.is_empty() && theme::button(ui, &p, "Open .trash", false, false).clicked() { open_trash = true; }
                if !drive_dir.is_empty() {
                    let label = if self.drive_trash_confirm { "Confirm empty .trash" } else { "Empty .trash" };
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
                ui.label(RichText::new("Sync Drive automatically when a computer connects").size(12.5).color(p.text));
            });
            ui.add_space(4.0);
            ui.label(RichText::new("How it works: each side scans up to 500 files; missing files and files with a newer mtime are pulled. If both sides changed the same file, the newer local copy is kept and the older incoming one is saved as a “(conflict)” copy. Path traversal is rejected. Still to port: deletions/Trash, per-device shared folders, phone sync.").size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        // Shared folders (multiple, each sends to the connected peer)
        let shared = self.data.settings.shared_folders.clone();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Shared folders", Some("Up to 10 folders you can send to the connected computer in one click. Each Send pushes that folder's files (recursive, max 200) to the peer's Received folder."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, "Add folder…", false, false).clicked() { add_shared = true; }
                });
            });
            if shared.is_empty() {
                ui.label(RichText::new("No shared folders yet.").size(12.5).color(p.muted));
            }
            for (i, dir) in shared.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("▸").size(13.0).color(p.accent));
                    ui.add(egui::Label::new(RichText::new(dir.clone()).size(12.0).color(p.text).monospace()).truncate());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::small_button(ui, &p, "Remove").clicked() { remove_shared = Some(i); }
                        if active.is_some() && theme::small_button(ui, &p, "Send").clicked() { send_shared = Some(i); }
                        if theme::small_button(ui, &p, "Open").clicked() { open_shared = Some(i); }
                    });
                });
            }
        });
        ui.add_space(12.0);

        // Received folder
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let n_recv = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).count()).unwrap_or(0);
            theme::section_title(ui, &p, "Received files", Some(&format!("{n_recv} file(s) in this folder. Incoming files are saved here.")));
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(received_dir.display().to_string()).size(12.5).color(p.text).monospace());
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, "Open folder", false, false).clicked() { open_received = true; }
                if theme::button(ui, &p, "Copy paths", false, false).clicked() { copy_received_paths = true; }
                if theme::button(ui, &p, "Copy names", false, false).clicked() { copy_received_names = true; }
                if theme::button(ui, &p, "Copy count", false, false).clicked() { copy_received_count = true; }
                if theme::button(ui, &p, "Change folder…", false, false).clicked() { change_received = true; }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Not yet ported: Flick, File Shelf, TwinDesk Drive, shared folders, QR share, Explorer integration, resume and wire encryption. See Explore → files.").size(11.5).color(p.faint));
        });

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
        // SMB share helper
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Share Received over SMB", Some("Windows can expose the Received folder as a read-only network share so other PCs, phones and the Files app can open it. Creating the share and opening the firewall need Administrator rights, so TwinDesk Native does not run these commands — copy them into an elevated command prompt."));
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Share name").size(12.5).color(p.muted));
                ui.add(egui::TextEdit::singleline(&mut self.smb_share_name).hint_text(crate::services::smb::DEFAULT_SHARE).desired_width(170.0).margin(Margin::symmetric(8, 6)));
                let typed = self.smb_share_name.trim().to_string();
                if typed.is_empty() {
                    ui.label(RichText::new("1–32 letters, digits, - _ . (empty = default)").size(11.5).color(p.faint));
                } else if crate::services::smb::valid_share_name(&typed) {
                    ui.label(RichText::new("valid share name").size(11.5).color(p.good));
                } else {
                    ui.label(RichText::new(format!("invalid — using {}", crate::services::smb::DEFAULT_SHARE)).size(11.5).color(p.warn));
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
                if theme::small_button(ui, &p, "Copy share command").clicked() {
                    self.copy_text(&create, false);
                    self.toast("SMB share command copied");
                }
            });
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(fw.clone()).size(11.0).color(p.muted).monospace()).wrap());
                if theme::small_button(ui, &p, "Copy firewall command").clicked() {
                    self.copy_text(&fw, false);
                    self.toast("Firewall command copied — run it once in an elevated prompt");
                }
            });
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new(remove.clone()).size(11.0).color(p.muted).monospace()).wrap());
                if theme::small_button(ui, &p, "Copy remove command").clicked() {
                    self.copy_text(&remove, false);
                    self.toast("SMB remove command copied");
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("UNC path  {unc}")).size(12.0).color(p.text).monospace());
                if theme::small_button(ui, &p, "Copy UNC path").clicked() {
                    self.copy_text(&unc, false);
                    self.toast("UNC path copied");
                }
                if theme::small_button(ui, &p, "Open in Explorer").on_hover_text("Open the share in Explorer (works once the share exists)").clicked() {
                    if let Err(e) = crate::platform::open_external(&unc) {
                        self.toast(format!("Could not open Explorer: {e}"));
                    }
                }
            });
            ui.label(RichText::new(format!("After creating the share and opening the firewall once, other devices open {unc} (or \\\\<this computer>\\{name}) on the LAN. The share is read-only and lasts until Windows restarts or you run the remove command.")).size(11.0).color(p.faint));
        });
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
                        self.data.push_activity("files", format!("Copied {name} to Received (local test)"));
                        self.toast(format!("Copied {name} to Received"));
                    }
                    Err(e) => {
                        self.data.transfers.insert(0, TransferRecord { id, name: name.clone(), direction: "in".into(), bytes: 0, total, status: "failed".into(), path: String::new(), ts: now_ms(), error: e.to_string() });
                        self.toast(format!("Copy failed: {e}"));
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
                self.data.push_activity("files", format!("Drive folder set: {}", dir.display()));
                self.save();
                self.toast("Drive folder saved");
            }
        }
        if sync_drive {
            let dir = std::path::PathBuf::from(self.data.settings.drive_dir.clone());
            if !dir.is_dir() {
                self.toast("Drive folder is missing — choose it again");
            } else if !self.connected() {
                self.toast("Connect a computer to sync Drive");
            } else {
                self.net.set_drive_dir(dir);
                let target = self.route_peer("drive").map(|a| a.id);
                match self.net.start_drive_sync_to(target) {
                    Ok(_) => {
                        self.data.push_activity("files", "Drive sync started (two-way manifest exchange)");
                        self.save();
                        self.toast("Drive sync started");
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
                self.toast("Press Confirm empty .trash to permanently delete trashed Drive files");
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
                self.data.push_activity("files", format!("Emptied Drive .trash ({removed} item(s))"));
                self.save();
                self.toast(format!("Emptied .trash ({removed} item(s))"));
            }
        }
        if add_shared {
            if self.data.settings.shared_folders.len() >= 10 {
                self.toast("Up to 10 shared folders");
            } else if let Some(dir) = rfd::FileDialog::new().set_title("Add a shared folder").pick_folder() {
                let p = dir.to_string_lossy().to_string();
                if !self.data.settings.shared_folders.contains(&p) {
                    self.data.settings.shared_folders.push(p);
                    self.save();
                    self.toast("Shared folder added");
                }
            }
        }
        if let Some(i) = remove_shared {
            if i < self.data.settings.shared_folders.len() {
                self.data.settings.shared_folders.remove(i);
                self.save();
            }
        }
        if let Some(i) = send_shared {
            if let Some(dir) = self.data.settings.shared_folders.get(i).cloned() {
                let path = std::path::PathBuf::from(&dir);
                if path.is_dir() {
                    self.data.push_activity("files", format!("Shared folder send: {dir}"));
                    self.save();
                    self.send_folder_to_peer(path);
                } else {
                    self.toast("That shared folder is missing");
                }
            }
        }
        if let Some(i) = open_shared {
            if let Some(dir) = self.data.settings.shared_folders.get(i) {
                crate::store::open_folder(&std::path::PathBuf::from(dir));
            }
        }
        if copy_done_paths {
            let txt = transfers.iter().filter(|t| t.status == "done" && !t.path.is_empty()).map(|t| t.path.clone()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Done paths copied");
        }
        if copy_transfers {
            let txt = transfers.iter().map(|t| format!("{} · {} · {} · {}", t.name, t.direction, t.status, t.path)).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Transfer list copied");
        }
        if copy_received_count {
            let n = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).count()).unwrap_or(0);
            let txt = format!("{n} file(s) in Received");
            self.copy_text(&txt, false);
            self.toast("Received count copied");
        }
        if copy_received_names {
            let mut names: Vec<String> = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
            names.sort();
            if names.is_empty() { self.toast("Received folder is empty"); } else { let txt = names.join("\n"); self.copy_text(&txt, false); self.toast(format!("{} received name(s) copied", names.len())); }
        }
        if copy_received_paths {
            let mut paths: Vec<String> = std::fs::read_dir(&received_dir).map(|rd| rd.flatten().filter(|e| e.path().is_file()).map(|e| e.path().to_string_lossy().to_string()).collect()).unwrap_or_default();
            paths.sort();
            if paths.is_empty() { self.toast("Received folder is empty"); } else {
                let txt = paths.join("\n");
                self.copy_text(&txt, false);
                self.toast(format!("{} received path(s) copied", paths.len()));
            }
        }
        if copy_queue_summary {
            let total: u64 = pending.iter().map(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)).sum();
            let txt = format!("File Shelf: {} file(s), {} total", pending.len(), fmt_bytes(total));
            self.copy_text(&txt, false);
            self.toast("Queue summary copied");
        }
        if copy_queue_names {
            let txt = pending.iter().map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Queued names copied");
        }
        if copy_queue {
            let txt = pending.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>().join("\n");
            if !txt.is_empty() {
                self.copy_text(&txt, false);
                self.toast(format!("{} queued path(s) copied", pending.len()));
            }
        }
        if let Some(path) = copy_path {
            self.copy_text(&path, false);
            self.toast("Path copied");
        }
        if let Some(path) = show_path {
            crate::platform::show_in_folder(&path);
        }
        if let Some(path) = open_path {
            if let Err(e) = crate::platform::open_external(&path) {
                self.toast(format!("Could not open: {e}"));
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
                self.toast("Received folder changed");
            }
        }
    }
}
