// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use std::sync::atomic::Ordering;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui, Vec2};

impl TwinDeskApp {
    pub(crate) fn page_screen(&mut self, ui: &mut Ui) {
        let p = self.p;
        let mut refresh = false;
        if self.screen_tex.is_none() && self.screen_error.is_none() {
            let ctx = ui.ctx().clone();
            self.capture_screen(&ctx);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "This computer's screen", Some("Local GDI capture preview. Turn on Share my screen to send preview frames (~1 fps, PNG over TLS) to the connected computer."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, "Refresh capture", true, false).clicked() {
                        refresh = true;
                    }
                    let mut share = self.data.settings.screen_share;
                    if theme::toggle(ui, &p, &mut share, true) {
                        self.data.settings.screen_share = share;
                        self.screen_share.store(share, Ordering::Relaxed);
                        self.data.push_activity("screen", if share { "Screen sharing on (preview ~1 fps over TLS)" } else { "Screen sharing off" });
                        self.save();
                    }
                    ui.label(RichText::new("Share my screen").size(12.5).color(p.muted));
                });
            });
            ui.add_space(4.0);
            egui::Frame::new().fill(p.warn.linear_multiply(0.10)).stroke(Stroke::new(1.0, p.warn.linear_multiply(0.45))).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(if self.data.settings.screen_share { "Sharing preview frames over TLS" } else { "Preview transport — not H.264 yet" }).size(13.0).color(if self.data.settings.screen_share { p.good } else { p.warn }).strong());
                ui.label(RichText::new("Share my screen sends a downscaled PNG frame about once per second over the TLS peer session; the other computer sees it under Remote screen below. Remote control (mouse/keyboard), H.264/H.265, 4K, a virtual display and phone mirroring are still planned.").size(12.5).color(p.text));
            });
            ui.add_space(8.0);
            if let Some(err) = &self.screen_error {
                ui.label(RichText::new(format!("Capture failed: {err}")).size(13.0).color(p.bad));
                ui.label(RichText::new("If the desktop is on a secure desktop or a GPU-only surface, GDI BitBlt can fail. Try Refresh, or run on the normal desktop.").size(12.0).color(p.muted));
            }
            if let Some(tex) = self.screen_tex.clone() {
                let info = self.screen_info.as_ref();
                let (fw, fh, ow, oh, took, mon, ts) = info.map(|i| (i.full_width, i.full_height, i.width, i.height, i.took_ms, i.monitors, i.captured_at)).unwrap_or((0, 0, 0, 0, 0, 1, 0));
                ui.horizontal_wrapped(|ui| {
                    theme::badge(ui, &p, &format!("{} × {}", fw, fh), p.accent);
                    theme::badge(ui, &p, &format!("{} MONITOR{}", mon, if mon == 1 { "" } else { "S" }), p.faint);
                    theme::badge(ui, &p, &format!("{} ms", took), p.good);
                    theme::badge(ui, &p, &format!("PREVIEW {} × {}", ow, oh), p.faint);
                    ui.label(RichText::new(format!("captured {}", fmt_ago(ts))).size(11.5).color(p.faint));
                });
                ui.add_space(8.0);
                let max_w = (ui.available_width() - 4.0).min(980.0);
                let scale = (max_w / ow.max(1) as f32).min(1.0);
                let size = Vec2::new(ow as f32 * scale, oh as f32 * scale);
                ui.vertical_centered(|ui| {
                    egui::Frame::new().fill(Color32::BLACK).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(4)).show(ui, |ui| {
                        ui.add(egui::Image::new(egui::load::SizedTexture::new(tex.id(), size)).corner_radius(7));
                    });
                });
            } else if self.screen_error.is_none() {
                ui.label(RichText::new("Capturing…").size(13.0).color(p.muted));
            }
        });
        ui.add_space(12.0);

        // Remote screen viewer
        let active = self.net.active();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Remote screen", Some("The connected computer's screen, as preview frames over TLS (~1 fps)."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    match (&active, &self.remote_info) {
                        (Some(a), Some((w, h, ts))) => {
                            theme::badge(ui, &p, &format!("{w}×{h} · {:.0} FRAMES", self.remote_frames), p.good);
                            ui.label(RichText::new(format!("{} · last frame {}", a.name, fmt_ago(*ts))).size(11.5).color(p.faint));
                        }
                        (Some(_), None) => { theme::badge(ui, &p, "WAITING FOR FRAMES", p.warn); }
                        _ => { theme::badge(ui, &p, "NOT CONNECTED", p.faint); }
                    }
                });
            });
            ui.add_space(6.0);
            // Consent on this computer: allow the connected peer to control mouse/text here.
            ui.horizontal(|ui| {
                let mut allow = self.data.settings.allow_remote_control;
                if theme::toggle(ui, &p, &mut allow, true) {
                    self.data.settings.allow_remote_control = allow;
                    self.net.set_allow_remote_control(allow);
                    self.data.push_activity("screen", if allow { "Remote control allowed" } else { "Remote control turned off" });
                    self.save();
                }
                ui.label(RichText::new("Allow the connected computer to control mouse and type text here").size(12.5).color(p.text));
                if self.data.settings.allow_remote_control {
                    theme::badge(ui, &p, "CONTROL ALLOWED", p.warn);
                }
            });
            ui.add_space(4.0);
            if active.is_none() {
                ui.label(RichText::new("Connect a computer, then turn on Share my screen on that computer to see its screen here.").size(13.0).color(p.muted));
            } else if let Some(tex) = self.remote_tex.clone() {
                let (ow, oh) = self.remote_info.map(|(w, h, _)| (w, h)).unwrap_or((1, 1));
                let max_w = (ui.available_width() - 4.0).min(980.0);
                let scale = (max_w / ow.max(1) as f32).min(1.0);
                let size = Vec2::new(ow as f32 * scale, oh as f32 * scale);
                ui.horizontal(|ui| {
                    let mut ctl = self.remote_control;
                    if theme::toggle(ui, &p, &mut ctl, true) {
                        self.remote_control = ctl;
                    }
                    ui.label(RichText::new("Control remote").size(12.5).color(p.text));
                    ui.label(RichText::new("Click = left click · drag = press, move, release · right-click = right click · scroll = wheel · hover moves the pointer · key buttons and typed text below. The other computer must allow remote control.").size(11.5).color(p.muted));
                    if self.remote_control { theme::badge(ui, &p, "CONTROL ON", p.accent); }
                });
                ui.add_space(4.0);
                let mut click: Option<(String, f32, f32)> = None;
                let mut wheel: Option<i32> = None;
                let mut move_to: Option<(f32, f32)> = None;
                let mut drag: Option<(f32, f32, f32, f32)> = None;
                ui.vertical_centered(|ui| {
                    egui::Frame::new().fill(Color32::BLACK).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(4)).show(ui, |ui| {
                        let resp = ui.add(egui::Image::new(egui::load::SizedTexture::new(tex.id(), size)).corner_radius(7).sense(egui::Sense::click_and_drag()));
                        if self.remote_control {
                            let r = resp.rect;
                            let norm = |pos: egui::Pos2| (((pos.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0), ((pos.y - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0));
                            if resp.clicked() {
                                if let Some(pos) = resp.interact_pointer_pos() { let (nx, ny) = norm(pos); click = Some(("click_left".into(), nx, ny)); }
                            }
                            if resp.secondary_clicked() {
                                if let Some(pos) = resp.interact_pointer_pos() { let (nx, ny) = norm(pos); click = Some(("click_right".into(), nx, ny)); }
                            }
                            if resp.drag_started() {
                                if let Some(pos) = resp.interact_pointer_pos() { self.remote_drag = Some(norm(pos)); }
                            }
                            if resp.drag_stopped() {
                                if let (Some((sx, sy)), Some(pos)) = (self.remote_drag, resp.interact_pointer_pos()) {
                                    let (ex, ey) = norm(pos);
                                    drag = Some((sx, sy, ex, ey));
                                }
                                self.remote_drag = None;
                            }
                            if resp.hovered() {
                                let dy = ui.input(|i| i.smooth_scroll_delta.y);
                                if dy.abs() > 2.0 { wheel = Some((dy.signum() * 120.0) as i32); }
                                if let Some(pos) = resp.hover_pos() {
                                    let (nx, ny) = norm(pos);
                                    let now = std::time::Instant::now();
                                    let due = self.remote_move_at.map(|t| now.duration_since(t).as_millis() >= 45).unwrap_or(true);
                                    if due {
                                        self.remote_move_at = Some(now);
                                        move_to = Some((nx, ny));
                                    }
                                }
                            }
                        }
                    });
                });
                if let Some((kind, nx, ny)) = click {
                    if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, &kind, nx, ny, ""); }
                }
                if let Some(delta) = wheel {
                    if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, "wheel", 0.0, 0.0, &delta.to_string()); }
                }
                if let Some((sx, sy, ex, ey)) = drag {
                    if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, "drag", sx, sy, &format!("{ex:.4},{ey:.4}")); }
                }
                if let Some((nx, ny)) = move_to {
                    if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, "move", nx, ny, ""); }
                }
                if self.remote_control {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Keys:").size(12.0).color(p.muted));
                        for (label, spec) in [
                            ("Enter", "enter"), ("Esc", "esc"), ("Tab", "tab"), ("⌫", "backspace"), ("Del", "delete"),
                            ("↑", "up"), ("↓", "down"), ("←", "left"), ("→", "right"), ("Home", "home"), ("End", "end"),
                            ("Ctrl+A", "ctrl+a"), ("Ctrl+C", "ctrl+c"), ("Ctrl+V", "ctrl+v"), ("Alt+Tab", "alt+tab"),
                        ] {
                            if theme::small_button(ui, &p, label).on_hover_text(format!("Send key: {spec}")).clicked() {
                                if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, "key", 0.0, 0.0, spec); }
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let resp = ui.add(egui::TextEdit::singleline(&mut self.remote_text).hint_text("Text to type on the other computer…").desired_width(ui.available_width() - 110.0).margin(Margin::symmetric(10, 8)));
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let clicked = theme::button(ui, &p, "Send text", true, false).clicked();
                        if (enter || clicked) && !self.remote_text.is_empty() {
                            let text = std::mem::take(&mut self.remote_text);
                            if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, "text", 0.0, 0.0, &text); }
                        }
                    });
                }
            } else {
                ui.label(RichText::new(format!("Waiting for {} to share its screen… Turn on Share my screen there (Screen page).", active.as_ref().map(|a| a.name.clone()).unwrap_or_default())).size(13.0).color(p.muted));
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "What upstream Screen does (catalogue)", Some("Kept here so nothing is lost while the transport is being ported."));
            for (title, body) in [
                ("Receive screen", "The other computer's screen in a window here, with optional control."),
                ("Share screen", "Show this PC's screens on another device; Mirror or Extend with a real virtual display (custom size 320–7680)."),
                ("Quality", "H.264/H.265, hardware encoding with fallback, up to 4K; Fastest / Smooth / Steady presets; frame-rate cap; frame generation."),
                ("Pens & touch", "Stylus / drawing tablet / Apple Pencil with pressure, tilt and eraser; real multitouch on Windows."),
                ("Phone mirroring & apps", "Whole Android/iPhone screen or single apps in their own windows, with touch, mouse, keyboard and sound."),
                ("Tablet as second screen", "Mirror or Extend onto a phone/tablet; touch as mouse or touchpad mode."),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("•").size(13.0).color(p.accent));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(theme::strong(title, 13.0, p.text));
                        ui.label(RichText::new(body).size(12.0).color(p.muted));
                    });
                });
            }
        });

        if refresh {
            self.screen_tex = None;
            self.screen_info = None;
            self.screen_error = None;
            let ctx = ui.ctx().clone();
            self.capture_screen(&ctx);
        }
    }
}
