// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Phone page (v0.4.1): Android discovery over ADB. The full TwinDesk Android peer bridge is still planned.
use crate::app::TwinDeskApp;
use crate::services::adb;
use crate::theme;
use crate::model::*;
use std::sync::atomic::Ordering;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui, Vec2};

impl TwinDeskApp {
    pub(crate) fn page_phone(&mut self, ui: &mut Ui) {
        let p = self.p;
        let path = self.adb_path.clone();
        let mut scan = false;
        let mut connect = false;
        let mut pair_now = false;
        let mut want_info = false;
        let mut want_shot = false;
        let mut want_install = false;
        let mut want_mirror = false;
        let mut tap_at: Option<(u32, u32)> = None;
        let mut key_ev: Option<i32> = None;
        let mut type_text = false;
        let mut swipe: Option<(u32, u32, u32, u32)> = None;
        let mut quick_wake = false;
        let mut quick_unlock = false;
        let mut want_scrcpy = false;
        let mut want_apps = false;
        let mut launch_pkg: Option<String> = None;
        let mut stop_pkg: Option<String> = None;
        let mut uninstall_pkg: Option<String> = None;
        let mut cancel_uninstall = false;
        let mut save_shot = false;
        let mut open_link = false;
        let mut ask_reboot = false;
        let mut do_reboot = false;
        let mut cancel_reboot = false;
        let mut quick_settings = false;
        let mut copy_info = false;
        let mut select: Option<String> = None;
        let mut disconnect_dev: Option<String> = None;
        let mut browse = false;
        let mut open_dir: Option<String> = None;
        let mut go_up = false;
        let mut pull_file: Option<String> = None;
        let mut upload_file = false;
        let mut delete_file: Option<String> = None;
        let mut cancel_delete = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Android over ADB", Some("Groundwork for the phone bridge: find adb, list USB and wireless-debugging devices, and connect by ip:port. Calls, texts, files, mirroring and apps are not ported yet."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if path.is_some() { theme::badge(ui, &p, "ADB FOUND", p.good); } else { theme::badge(ui, &p, "ADB MISSING", p.bad); }
                });
            });
            ui.add_space(4.0);
            match &path {
                Some(pb) => {
                    theme::kv(ui, &p, "ADB executable", &pb.display().to_string());
                    theme::kv(ui, &p, "Version", &adb::version(pb));
                }
                None => {
                    ui.label(RichText::new("No adb executable found. Install Android platform-tools and add adb to PATH, install TwinDesk (its bundle ships adb), or set the TDN_ADB environment variable to adb.exe.").size(13.0).color(p.warn));
                }
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(path.is_some(), egui::Button::new(RichText::new("Scan devices").size(13.0).color(if path.is_some() { p.on_accent } else { p.faint }).strong()).fill(if path.is_some() { p.accent } else { p.card_hi }).stroke(if path.is_some() { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 30.0))).clicked() {
                    scan = true;
                }
                ui.add(egui::TextEdit::singleline(&mut self.phone_addr).hint_text("ip:port from Wireless debugging").desired_width(230.0).margin(Margin::symmetric(10, 6)));
                if ui.add_enabled(path.is_some() && !self.phone_addr.trim().is_empty(), egui::Button::new(RichText::new("Connect").size(13.0).color(if path.is_some() && !self.phone_addr.trim().is_empty() { p.on_accent } else { p.faint }).strong()).fill(if path.is_some() && !self.phone_addr.trim().is_empty() { p.accent } else { p.card_hi }).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 30.0))).clicked() {
                    connect = true;
                }
                if theme::button(ui, &p, "Refresh", false, false).clicked() {
                    scan = true;
                }
            });
            if let Some((ok, msg)) = &self.adb_msg {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(msg).size(12.0).color(if *ok { p.good } else { p.bad })).wrap());
            }
            ui.add_space(6.0);
            ui.label(RichText::new("Pair a new phone (Wireless debugging → Pair device with pairing code)").size(12.5).color(p.text).strong());
            ui.horizontal(|ui| {
                let a = ui.add(egui::TextEdit::singleline(&mut self.phone_pair_addr).hint_text("Pairing ip:port").desired_width(200.0).margin(Margin::symmetric(10, 6)));
                let c = ui.add(egui::TextEdit::singleline(&mut self.phone_pair_code).hint_text("6-digit code").desired_width(130.0).margin(Margin::symmetric(10, 6)));
                let can = path.is_some() && !self.phone_pair_addr.trim().is_empty() && !self.phone_pair_code.trim().is_empty();
                let resp = ui.add_enabled(can, egui::Button::new(RichText::new("Pair").size(13.0).color(if can { p.on_accent } else { p.faint }).strong()).fill(if can { p.accent } else { p.card_hi }).stroke(if can { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 30.0)));
                let _ = (a, c);
                if resp.clicked() { pair_now = true; }
            });
            ui.label(RichText::new("Pairing uses a different port from the debug connection: after Pair succeeds, go back to the phone's Wireless debugging screen and use the ip:port shown there with Connect above.").size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        let devices = self.adb_devices.clone();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "ADB devices", Some("Output of adb devices -l. An Android device shows here once USB debugging or wireless debugging is active."));
            if devices.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new("No ADB devices listed yet. Press Scan devices, or connect wirelessly above.").size(13.0).color(p.muted));
                ui.add_space(6.0);
            }
            for d in &devices {
                let sel = self.adb_selected.as_deref() == Some(d.serial.as_str());
                egui::Frame::new().fill(if sel { p.accent_soft } else { p.inset }).stroke(Stroke::new(1.0, if sel { p.accent.linear_multiply(0.6) } else { p.border })).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("▯").size(16.0).color(p.good));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(theme::strong(if d.model.is_empty() { d.serial.clone() } else { d.model.clone() }, 13.5, p.text));
                            ui.label(RichText::new(d.serial.clone()).size(11.5).color(p.muted).monospace());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let col = match d.state.as_str() { "device" => p.good, "unauthorized" | "authorizing" => p.warn, _ => p.faint };
                            theme::badge(ui, &p, &d.state.to_uppercase(), col);
                            if sel {
                                theme::badge(ui, &p, "SELECTED", p.accent);
                            } else if theme::button(ui, &p, "Select", false, false).clicked() {
                                select = Some(d.serial.clone());
                            }
                            if d.serial.contains(':') && theme::small_button(ui, &p, "Disconnect").clicked() {
                                disconnect_dev = Some(d.serial.clone());
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
        });
        ui.add_space(12.0);

        // Selected phone: info + single-frame screen snapshot
        if let Some(serial) = self.adb_selected.clone() {
            let ready = self.adb_devices.iter().any(|d| d.serial == serial && d.state == "device");
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        theme::section_title(ui, &p, "Selected phone", Some("Basic facts, screen snapshots/live preview, and simple control over ADB (tap the preview, Back/Home/Recent/Power keys). Full scrcpy mirroring, typing and apps in windows are still planned."));
                        ui.label(RichText::new(format!("Serial: {serial}")).size(12.0).color(p.muted).monospace());
                        ui.horizontal(|ui| {
                            let mut live = self.phone_live.load(Ordering::Relaxed);
                            if theme::toggle(ui, &p, &mut live, ready) {
                                self.phone_live.store(live, Ordering::Relaxed);
                                if live { *self.phone_live_serial.lock().unwrap() = Some(serial.clone()); }
                            }
                            ui.label(RichText::new("Live preview (~1 fps via adb screencap)").size(12.0).color(p.text));
                            if live { theme::badge(ui, &p, &format!("LIVE · {:.0} FRAMES", self.phone_frames), p.good); }
                        });
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if theme::button(ui, &p, "Capture screen", true, false).clicked() { want_shot = true; }
                        if theme::button(ui, &p, "Save PNG…", false, false).on_hover_text("Save the last captured phone screenshot as a PNG file").clicked() { save_shot = true; }
                        if theme::button(ui, &p, "Install APK…", false, false).clicked() { want_install = true; }
                        if theme::button(ui, &p, "Mirror notifications", false, false).on_hover_text("Reads active notifications with adb shell dumpsys notification and adds new ones to the inbox with source Phone (experimental)").clicked() { want_mirror = true; }
                        if theme::button(ui, &p, "Copy info", false, false).clicked() { copy_info = true; }
                        if theme::button(ui, &p, "Copy serial", false, false).clicked() {
                            let s0 = serial.clone();
                            self.copy_text(&s0, false);
                            self.toast("Serial copied");
                        }
                        if theme::button(ui, &p, "Device info", false, false).clicked() { want_info = true; }
                    });
                });
                if !ready {
                    ui.label(RichText::new("This device is not in the 'device' state (authorise USB debugging on the phone, or reconnect).").size(12.0).color(p.warn));
                }
                if !self.adb_info.is_empty() {
                    ui.add_space(6.0);
                    egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (k, v) in &self.adb_info {
                            theme::kv(ui, &p, k, v);
                        }
                    });
                }
                if let Some(tex) = self.phone_tex.clone() {
                    let (w, h, ts) = self.phone_tex_info.unwrap_or((1, 1, 0));
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &p, &format!("{w}×{h} SNAPSHOT"), p.good);
                        ui.label(RichText::new(format!("captured {}", crate::services::i18n_time::fmt_ago(&self.data.settings.language, ts))).size(11.5).color(p.faint));
                    });
                    let max_w = (ui.available_width() - 4.0).min(420.0);
                    let scale = (max_w / w.max(1) as f32).min(1.0);
                    let size = Vec2::new(w as f32 * scale, h as f32 * scale);
                    ui.add_space(4.0);
                    ui.vertical_centered(|ui| {
                        egui::Frame::new().fill(Color32::BLACK).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::same(4)).show(ui, |ui| {
                            let resp = ui.add(egui::Image::new(egui::load::SizedTexture::new(tex.id(), size)).corner_radius(10).sense(egui::Sense::click()));
                            if resp.clicked() {
                                if let Some(pos) = resp.interact_pointer_pos() {
                                    let r = resp.rect;
                                    let nx = ((pos.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0);
                                    let ny = ((pos.y - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0);
                                    tap_at = Some(((nx * w as f32) as u32, (ny * h as f32) as u32));
                                }
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Tap the preview or send a key:").size(12.0).color(p.muted));
                        for (label, key) in [("Back", 4), ("Home", 3), ("Recent", 187), ("Power", 26)] {
                            if theme::button(ui, &p, label, false, false).clicked() { key_ev = Some(key); }
                        }
                        ui.label(RichText::new("Uses adb shell input; the Mirror (scrcpy) button launches an installed scrcpy for live H.264 mirroring.").size(11.0).color(p.faint));
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let resp = ui.add(egui::TextEdit::singleline(&mut self.phone_type_text).hint_text("Text to type into the focused field on the phone…").desired_width(ui.available_width() - 110.0).margin(Margin::symmetric(10, 7)));
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let clicked = theme::button(ui, &p, "Type text", false, false).clicked();
                        if (enter || clicked) && !self.phone_type_text.trim().is_empty() { type_text = true; }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Swipe:").size(12.0).color(p.muted));
                        let cx = w / 2;
                        let cy = h / 2;
                        let dx = (w as f32 * 0.28) as u32;
                        let dy = (h as f32 * 0.28) as u32;
                        if theme::button(ui, &p, "↑", false, false).on_hover_text("Swipe up").clicked() { swipe = Some((cx, cy + dy, cx, cy.saturating_sub(dy))); }
                        if theme::button(ui, &p, "↓", false, false).on_hover_text("Swipe down").clicked() { swipe = Some((cx, cy.saturating_sub(dy), cx, cy + dy)); }
                        if theme::button(ui, &p, "←", false, false).on_hover_text("Swipe left").clicked() { swipe = Some((cx + dx, cy, cx.saturating_sub(dx), cy)); }
                        if theme::button(ui, &p, "→", false, false).on_hover_text("Swipe right").clicked() { swipe = Some((cx.saturating_sub(dx), cy, cx + dx, cy)); }
                        ui.label(RichText::new(format!("from the {w}×{h} screen centre, 220 ms")).size(11.0).color(p.faint));
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Quick actions:").size(12.0).color(p.muted));
                        if theme::button(ui, &p, "Wake", false, false).clicked() { quick_wake = true; }
                        if theme::button(ui, &p, "Unlock", false, false).on_hover_text("Wake, swipe up and press menu (works without a PIN/pattern; type your PIN with Type text if needed)").clicked() { quick_unlock = true; }
                        if theme::button(ui, &p, "Screenshot", false, false).clicked() { want_shot = true; }
                        if theme::button(ui, &p, "Open Settings", false, false).clicked() { quick_settings = true; }
                        if theme::button(ui, &p, "Mirror (scrcpy)", false, false).on_hover_text("Launch an installed scrcpy for live H.264 mirroring of this device (separate window). scrcpy is not bundled; install it or set TDN_SCRCPY.").clicked() { want_scrcpy = true; }
                        if theme::button(ui, &p, "Apps", false, false).on_hover_text("List user-installed apps over ADB and open one on the phone").clicked() { want_apps = true; }
                        if self.phone_reboot_confirm {
                            if theme::button(ui, &p, "Confirm reboot", false, true).on_hover_text("Reboot the phone now (adb reboot)").clicked() { do_reboot = true; }
                            if theme::small_button(ui, &p, "Cancel").clicked() { cancel_reboot = true; }
                        } else if theme::button(ui, &p, "Reboot…", false, false).on_hover_text("Reboot the selected phone (adb reboot) — the device disconnects for a minute or two").clicked() { ask_reboot = true; }
                    });
                }
            });
            ui.add_space(12.0);
        }

        // Phone apps over ADB
        if self.adb_selected.is_some() {
            if self.adb_path.is_some() || !self.phone_apps.is_empty() {
                theme::card_frame(&p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            theme::section_title(ui, &p, "Phone apps", Some("Third-party apps installed on the selected phone (adb shell pm list packages -3). Open launches the app on the phone with monkey. Apps in windows, icon lists and force-stop are not ported."));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            if theme::button(ui, &p, "List apps", false, false).clicked() { want_apps = true; }
                        });
                    });
                    if let Some((ok, msg)) = &self.phone_apps_msg {
                        ui.label(RichText::new(msg.clone()).size(11.5).color(if *ok { p.good } else { p.bad }));
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Open link on phone").size(12.0).color(p.muted));
                        let resp = ui.add(egui::TextEdit::singleline(&mut self.phone_url).hint_text("https://…").desired_width(320.0).margin(Margin::symmetric(10, 6)));
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if (enter || theme::small_button(ui, &p, "Open link").clicked()) && !self.phone_url.trim().is_empty() {
                            open_link = true;
                        }
                    });
                    if self.phone_apps.is_empty() {
                        ui.label(RichText::new("No app list yet — press List apps (needs an authorised device).").size(12.5).color(p.muted));
                    } else {
                        egui::ScrollArea::vertical().id_salt("phone-apps").max_height(200.0).show(ui, |ui| {
                            for pkg in &self.phone_apps {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(pkg.clone()).size(12.0).color(p.text).monospace());
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if self.phone_uninstall_confirm.as_deref() == Some(pkg.as_str()) {
                                            if theme::small_button(ui, &p, "Confirm uninstall").clicked() { uninstall_pkg = Some(pkg.clone()); }
                                            if theme::small_button(ui, &p, "Cancel").clicked() { cancel_uninstall = true; }
                                        } else {
                                            if theme::small_button(ui, &p, "Uninstall").on_hover_text("Uninstall this app from the phone (asks for confirmation first)").clicked() { uninstall_pkg = Some(pkg.clone()); }
                                        }
                                        if theme::small_button(ui, &p, "Stop").on_hover_text("Force-stop this app on the phone").clicked() { stop_pkg = Some(pkg.clone()); }
                                        if theme::small_button(ui, &p, "Open").clicked() { launch_pkg = Some(pkg.clone()); }
                                    });
                                });
                            }
                        });
                    }
                });
                ui.add_space(12.0);
            }
        }

        // Phone files over ADB
        if let Some(serial) = self.adb_selected.clone() {
            let ready = self.adb_devices.iter().any(|d| d.serial == serial && d.state == "device");
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        theme::section_title(ui, &p, "Phone files", Some("Browse the phone's storage, pull files into Received, upload files to the current folder, and delete with a two-step confirmation. Rename, new folder and shared folders are not ported yet."));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        theme::badge(ui, &p, "ADB FILES", p.good);
                        if theme::button(ui, &p, "Upload file…", true, false).clicked() { upload_file = true; }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.phone_path).hint_text("/sdcard/").desired_width(ui.available_width() - 190.0).margin(Margin::symmetric(10, 7)));
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if theme::button(ui, &p, "Browse", true, false).clicked() || enter { browse = true; }
                    if theme::button(ui, &p, "Up", false, false).clicked() { go_up = true; }
                });
                if let Some((ok, msg)) = &self.phone_files_msg {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(12.0).color(if *ok { p.good } else { p.bad })).wrap());
                }
                ui.add_space(6.0);
                if self.phone_files.is_empty() {
                    ui.label(RichText::new(if ready { "Press Browse to list this folder." } else { "Device is not ready (authorise USB debugging)." }).size(13.0).color(p.muted));
                }
                egui::ScrollArea::vertical().id_salt("phone-files-scroll").max_height(280.0).show(ui, |ui| {
                    for f in &self.phone_files {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if f.is_dir { "▸" } else { "·" }).size(14.0).color(if f.is_dir { p.accent } else { p.faint }).strong());
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.label(RichText::new(f.name.clone()).size(13.0).color(p.text));
                                ui.label(RichText::new(if f.is_dir { format!("folder · {}", f.perms) } else { format!("{} · {}", fmt_bytes(f.size), f.perms) }).size(10.5).color(p.faint).monospace());
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if self.phone_confirm_delete.as_deref() == Some(f.name.as_str()) {
                                    if theme::button(ui, &p, "Confirm delete", false, true).clicked() { delete_file = Some(f.name.clone()); }
                                    if theme::small_button(ui, &p, "Cancel").clicked() { cancel_delete = true; }
                                } else {
                                    if f.is_dir {
                                        if theme::small_button(ui, &p, "Open").clicked() { open_dir = Some(f.name.clone()); }
                                    } else if theme::small_button(ui, &p, "Pull").clicked() { pull_file = Some(f.name.clone()); }
                                    if theme::small_button(ui, &p, "Delete").clicked() { self.phone_confirm_delete = Some(f.name.clone()); }
                                }
                            });
                        });
                    }
                });
            });
            ui.add_space(12.0);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Still to port for the Android bridge", None);
            for line in [
                "TwinDesk Android app pairing over TLS and the phone-hub protocol",
                "Calls, SMS/chat apps, contacts and notification mirroring/actions",
                "Photos, Phone Files, photo backup and shared folders",
                "Screen mirroring, apps in windows, input injection and scrcpy",
                "Phone camera/microphone, remote/Deck, sound and unlock",
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.muted)).wrap());
                });
            }
        });

        if let Some(serial) = disconnect_dev {
            if let Some(pb) = &path {
                match adb::disconnect(pb, &serial) {
                    Ok(msg) => { self.adb_msg = Some((true, msg)); scan = true; }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if let Some(serial) = select {
            if self.phone_live.load(Ordering::Relaxed) { *self.phone_live_serial.lock().unwrap() = Some(serial.clone()); }
            self.data.settings.last_phone_serial = serial.clone();
            self.save();
            self.adb_selected = Some(serial);
            self.adb_info.clear();
            self.phone_tex = None;
            self.phone_tex_info = None;
            self.phone_path = "/sdcard/".into();
            self.phone_files.clear();
            self.phone_files_msg = None;
            self.phone_confirm_delete = None;
        }
        if go_up {
            let trimmed = self.phone_path.trim_end_matches('/');
            self.phone_path = match trimmed.rfind('/') {
                Some(0) | None => "/".into(),
                Some(i) => format!("{}/", &trimmed[..i]),
            };
            browse = true;
        }
        if let Some(name) = open_dir {
            let base = self.phone_path.trim_end_matches('/');
            self.phone_path = format!("{base}/{name}/");
            browse = true;
        }
        if browse {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::list_dir(pb, serial, &self.phone_path) {
                    Ok(list) => {
                        let n = list.len();
                        self.phone_files = list;
                        self.phone_files_msg = Some((true, format!("{n} item(s) in {}", self.phone_path)));
                    }
                    Err(e) => { self.phone_files.clear(); self.phone_files_msg = Some((false, e)); }
                }
            }
        }
        if let Some(name) = pull_file {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                let remote = format!("{}{}", if self.phone_path.ends_with('/') { self.phone_path.clone() } else { format!("{}/", self.phone_path) }, name);
                let dir = self.paths.received_dir(&self.data);
                match adb::pull(pb, serial, &remote, &dir) {
                    Ok(target) => {
                        let size = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
                        self.data.transfers.insert(0, TransferRecord { id: new_id("f"), name: name.clone(), direction: "in".into(), bytes: size, total: size, status: "done".into(), path: target.to_string_lossy().to_string(), ts: now_ms(), error: String::new() });
                        self.data.transfers.truncate(50);
                        self.data.push_activity("files", format!("Pulled {name} from phone ({})", fmt_bytes(size)));
                        self.save();
                        self.phone_files_msg = Some((true, format!("Pulled {name} to Received ({})", fmt_bytes(size))));
                        self.toast(format!("Pulled {name}"));
                    }
                    Err(e) => self.phone_files_msg = Some((false, e)),
                }
            }
        }
        if want_info {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::device_info(pb, serial) {
                    Ok(info) => { self.adb_info = info; self.adb_msg = Some((true, "Device info refreshed".into())); }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if copy_info {
            if let Some(serial) = &self.adb_selected {
                let mut report = format!("TwinDesk Native — phone info\nSerial: {serial}\n");
                for (k, v) in &self.adb_info { report.push_str(&format!("{k}: {v}\n")); }
                self.copy_text(&report, false);
                self.toast("Phone info copied to clipboard");
            }
        }
        if quick_wake {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::keyevent(pb, serial, 224) {
                    Ok(_) => self.adb_msg = Some((true, "Wake key sent".into())),
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if quick_unlock {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::unlock_phone(pb, serial) {
                    Ok(msg) => self.adb_msg = Some((true, format!("Unlock gesture sent ({msg})"))),
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if want_scrcpy {
            if let Some(serial) = &self.adb_selected {
                match crate::services::scrcpy::launch(serial) {
                    Ok(exe) => {
                        self.adb_msg = Some((true, format!("Started {} for {serial}", exe.display())));
                        self.data.push_activity("phone", format!("Launched scrcpy mirror for {serial}"));
                        self.save();
                    }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if ask_reboot { self.phone_reboot_confirm = true; }
        if cancel_reboot { self.phone_reboot_confirm = false; }
        if do_reboot {
            self.phone_reboot_confirm = false;
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::reboot(pb, serial) {
                    Ok(_) => {
                        self.adb_msg = Some((true, format!("Reboot sent to {serial} — it will reconnect in a minute or two")));
                        self.data.push_activity("phone", format!("Rebooted phone {serial}"));
                        self.save();
                    }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if want_apps {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::list_apps(pb, serial) {
                    Ok(mut list) => {
                        let total = list.len();
                        list.truncate(200);
                        self.phone_apps = list;
                        self.phone_apps_msg = Some((true, format!("{total} third-party app(s) installed")));
                    }
                    Err(e) => {
                        self.phone_apps.clear();
                        self.phone_apps_msg = Some((false, e));
                    }
                }
            }
        }
        if cancel_uninstall {
            self.phone_uninstall_confirm = None;
        } else if let Some(pkg) = uninstall_pkg {
            if self.phone_uninstall_confirm.as_deref() == Some(pkg.as_str()) {
                // Second click: confirmed.
                self.phone_uninstall_confirm = None;
                if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                    match adb::uninstall_app(pb, serial, &pkg) {
                        Ok(msg) => {
                            self.phone_apps.retain(|x| x != &pkg);
                            self.phone_apps_msg = Some((true, format!("Uninstalled {pkg} ({msg})")));
                            self.data.push_activity("phone", format!("Uninstalled {pkg} from the phone"));
                            self.save();
                        }
                        Err(e) => self.phone_apps_msg = Some((false, e)),
                    }
                }
            } else {
                // First click: ask for confirmation.
                self.phone_uninstall_confirm = Some(pkg);
            }
        }
        if let Some(pkg) = stop_pkg {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::force_stop(pb, serial, &pkg) {
                    Ok(_) => {
                        self.phone_apps_msg = Some((true, format!("Stopped {pkg} on the phone")));
                        self.data.push_activity("phone", format!("Force-stopped {pkg} on the phone"));
                        self.save();
                    }
                    Err(e) => self.phone_apps_msg = Some((false, e)),
                }
            }
        }
        if open_link {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                let url = self.phone_url.trim().to_string();
                match adb::open_url(pb, serial, &url) {
                    Ok(_) => {
                        self.phone_apps_msg = Some((true, format!("Opened {url} on the phone")));
                        self.data.push_activity("phone", format!("Opened link on phone: {url}"));
                        self.save();
                    }
                    Err(e) => self.phone_apps_msg = Some((false, e)),
                }
            }
        }
        if let Some(pkg) = launch_pkg {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::launch_app(pb, serial, &pkg) {
                    Ok(_) => {
                        self.phone_apps_msg = Some((true, format!("Launched {pkg} on the phone")));
                        self.data.push_activity("phone", format!("Launched {pkg} on the phone"));
                        self.save();
                    }
                    Err(e) => self.phone_apps_msg = Some((false, e)),
                }
            }
        }
        if quick_settings {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::open_settings(pb, serial) {
                    Ok(_) => self.adb_msg = Some((true, "Opened Settings on phone".into())),
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if let Some((x, y)) = tap_at {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::input_tap(pb, serial, x, y) {
                    Ok(_) => self.adb_msg = Some((true, format!("Tapped phone at {x},{y}"))),
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if let Some((x1, y1, x2, y2)) = swipe {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::input_swipe(pb, serial, x1, y1, x2, y2, 220) {
                    Ok(_) => self.adb_msg = Some((true, "Swipe sent to phone".into())),
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if type_text {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                let text = self.phone_type_text.clone();
                match adb::input_text(pb, serial, &text) {
                    Ok(_) => { self.adb_msg = Some((true, "Typed text on phone".into())); self.phone_type_text.clear(); }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if let Some(key) = key_ev {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::keyevent(pb, serial, key) {
                    Ok(_) => self.adb_msg = Some((true, format!("Sent key event {key}"))),
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if want_install {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                if let Some(apk) = rfd::FileDialog::new().set_title("Choose an APK to install").add_filter("Android package", &["apk"]).pick_file() {
                    match adb::install_apk(pb, serial, &apk) {
                        Ok(msg) => {
                            let name = apk.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "app.apk".into());
                            self.adb_msg = Some((true, format!("Installed {name}: {msg}")));
                            self.data.push_activity("phone", format!("Installed {name} on phone"));
                            self.save();
                            self.toast(format!("Installed {name}"));
                        }
                        Err(e) => self.adb_msg = Some((false, e)),
                    }
                }
            }
        }
        if want_mirror {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::notifications(pb, serial) {
                    Ok(list) => {
                        let mut added = 0usize;
                        for n in &list {
                            let key = format!("{}|{}|{}", n.package, n.title, n.text);
                            if !self.phone_notif_seen.insert(key) {
                                continue;
                            }
                            let app = n.package.rsplit('.').next().unwrap_or(&n.package).to_string();
                            let body = if n.text.is_empty() { format!("from {app}") } else { format!("{} — {}", app, n.text) };
                            self.data.notify_from("info", n.title.clone(), body.clone(), "Phone");
                            if self.data.settings.notifications_enabled && self.data.settings.os_toasts && !self.quiet_now() {
                                crate::platform::show_toast(&format!("{} (phone)", n.title), &body);
                            }
                            added += 1;
                        }
                        if self.phone_notif_seen.len() > 800 {
                            self.phone_notif_seen.clear();
                        }
                        self.data.push_activity("phone", format!("Mirrored {added} new phone notification(s) ({} active on the phone)", list.len()));
                        self.save();
                        self.adb_msg = Some((true, format!("Mirrored {added} new notification(s) — {} active on the phone", list.len())));
                        if added > 0 {
                            self.toast(format!("{added} phone notification(s) added to the inbox"));
                        }
                    }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if save_shot {
            match self.phone_png.clone() {
                Some(png) => {
                    if let Some(dest) = rfd::FileDialog::new().set_title("Save phone screenshot").add_filter("PNG image", &["png"]).set_file_name(format!("phone-screenshot-{}.png", crate::model::now_ms())).save_file() {
                        match std::fs::write(&dest, &png) {
                            Ok(_) => {
                                self.adb_msg = Some((true, format!("Saved {}", dest.display())));
                                self.data.push_activity("phone", format!("Saved phone screenshot: {}", dest.display()));
                                self.save();
                            }
                            Err(e) => self.adb_msg = Some((false, format!("Could not save screenshot: {e}"))),
                        }
                    }
                }
                None => self.toast("Capture a screen first"),
            }
        }
        if want_shot {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                match adb::screencap(pb, serial) {
                    Ok(bytes) => match image::load_from_memory(&bytes) {
                        Ok(dec) => {
                            let rgba = dec.to_rgba8();
                            let (w, h) = rgba.dimensions();
                            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
                            self.phone_tex = Some(ui.ctx().load_texture("phone-shot", img, egui::TextureOptions::LINEAR));
                            self.phone_tex_info = Some((w, h, now_ms()));
                            self.adb_msg = Some((true, format!("Phone screen captured ({w}×{h})")));
                        }
                        Err(e) => self.adb_msg = Some((false, format!("Screenshot decode failed: {e}"))),
                    },
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if cancel_delete {
            self.phone_confirm_delete = None;
        }
        if upload_file {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                if let Some(files) = rfd::FileDialog::new().set_title("Choose files to upload to the phone").pick_files() {
                    let mut ok_count = 0usize;
                    let mut last_err = String::new();
                    for local in files {
                        match adb::push(pb, serial, &local, &self.phone_path) {
                            Ok(_) => {
                                ok_count += 1;
                                let name = local.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
                                let size = std::fs::metadata(&local).map(|m| m.len()).unwrap_or(0);
                                let remote = adb::remote_join(&self.phone_path, &name);
                                self.data.transfers.insert(0, TransferRecord { id: new_id("f"), name: name.clone(), direction: "out".into(), bytes: size, total: size, status: "done".into(), path: remote, ts: now_ms(), error: String::new() });
                                self.data.push_activity("files", format!("Uploaded {name} to phone ({})", fmt_bytes(size)));
                            }
                            Err(e) => last_err = e,
                        }
                    }
                    self.data.transfers.truncate(50);
                    self.save();
                    if ok_count > 0 {
                        self.phone_files_msg = Some((true, format!("Uploaded {ok_count} file(s) to {}", self.phone_path)));
                        self.toast(format!("Uploaded {ok_count} file(s)"));
                        browse = true;
                    }
                    if !last_err.is_empty() {
                        self.phone_files_msg = Some((false, last_err));
                    }
                }
            }
        }
        if let Some(name) = delete_file {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected) {
                let remote = adb::remote_join(&self.phone_path, &name);
                match adb::remove(pb, serial, &remote) {
                    Ok(_) => {
                        self.data.push_activity("files", format!("Deleted {name} on phone"));
                        self.save();
                        self.phone_files_msg = Some((true, format!("Deleted {name}")));
                        self.toast(format!("Deleted {name} on phone"));
                        self.phone_confirm_delete = None;
                        browse = true;
                    }
                    Err(e) => { self.phone_confirm_delete = None; self.phone_files_msg = Some((false, e)); }
                }
            }
        }
        if pair_now {
            if let Some(pb) = &path {
                match adb::pair(pb, &self.phone_pair_addr, &self.phone_pair_code) {
                    Ok(msg) => { self.adb_msg = Some((true, format!("Paired: {msg}"))); self.phone_pair_code.clear(); }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if connect {
            if let Some(pb) = &path {
                let addr = self.phone_addr.trim().to_string();
                match adb::connect(pb, &addr) {
                    Ok(msg) => { self.adb_msg = Some((true, msg)); scan = true; }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        if scan {
            if let Some(pb) = &path {
                match adb::list_devices(pb) {
                    Ok(list) => {
                        let n = list.len();
                        if self.adb_selected.is_none() || !list.iter().any(|d| Some(&d.serial) == self.adb_selected.as_ref()) {
                            let last = self.data.settings.last_phone_serial.clone();
                            self.adb_selected = list.iter().find(|d| !last.is_empty() && d.serial == last && d.state == "device")
                                .or_else(|| list.iter().find(|d| d.state == "device")).or_else(|| list.first()).map(|d| d.serial.clone());
                            if let Some(s) = &self.adb_selected { *self.phone_live_serial.lock().unwrap() = Some(s.clone()); }
                            self.adb_info.clear();
                            self.phone_tex = None;
                        }
                        self.adb_devices = list;
                        if self.adb_msg.as_ref().map(|m| m.0).unwrap_or(true) {
                            self.adb_msg = Some((true, format!("{n} ADB device(s) listed")));
                        }
                    }
                    Err(e) => self.adb_msg = Some((false, e)),
                }
            }
        }
        // Convenience: auto-load device facts when an online device is selected and info is still empty.
        if self.adb_info.is_empty() {
            if let (Some(pb), Some(serial)) = (&path, &self.adb_selected.clone()) {
                if self.adb_devices.iter().any(|d| d.serial == *serial && d.state == "device") {
                    if let Ok(info) = adb::device_info(pb, &serial) {
                        self.adb_info = info;
                    }
                }
            }
        }
    }
}
