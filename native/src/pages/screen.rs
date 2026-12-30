// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::theme;
use std::sync::atomic::Ordering;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui, Vec2};

impl TwinDeskApp {
    pub(crate) fn page_screen(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let mut refresh = false;
        if self.screen_tex.is_none() && self.screen_error.is_none() {
            let ctx = ui.ctx().clone();
            self.capture_screen(&ctx);
        }

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.screen.title"), Some(tr("ui.screen.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, tr("ui.screen.refresh"), true, false).clicked() {
                        refresh = true;
                    }
                    let mut share = self.data.settings.screen_share;
                    if theme::toggle(ui, &p, &mut share, true) {
                        self.data.settings.screen_share = share;
                        self.screen_share.store(share, Ordering::Relaxed);
                        self.data.push_activity_key("screen", if share { "ui.act.screen_on" } else { "ui.act.screen_off" }, &[]);
                        self.save();
                    }
                    ui.label(RichText::new(tr("ui.screen.share")).size(12.5).color(p.muted));
                });
            });
            ui.horizontal(|ui| {
                let mut h264 = self.data.settings.screen_h264;
                if theme::toggle(ui, &p, &mut h264, true) {
                    self.data.settings.screen_h264 = h264;
                    self.screen_h264.store(h264, Ordering::Relaxed);
                    self.data.push_activity_key("screen", if h264 { "ui.act.screen_h264_on" } else { "ui.act.screen_h264_off" }, &[]);
                    self.save();
                }
                ui.label(RichText::new(tr("ui.screen.h264_hint")).size(12.5).color(p.text));
            });
            ui.horizontal_wrapped(|ui| {
                let mut hw = self.data.settings.screen_hw_encode;
                if theme::toggle(ui, &p, &mut hw, true) {
                    self.data.settings.screen_hw_encode = hw;
                    self.screen_hw.store(hw, Ordering::Relaxed);
                    self.save();
                }
                ui.label(RichText::new(tr("ui.screen.hw_toggle")).size(12.5).color(p.text)).on_hover_text(tr("ui.screen.hw_hint"));
                ui.add_space(8.0);
                let mut h265 = self.data.settings.screen_h265;
                if theme::toggle(ui, &p, &mut h265, true) {
                    self.data.settings.screen_h265 = h265;
                    self.screen_h265.store(h265, Ordering::Relaxed);
                    self.save();
                }
                ui.label(RichText::new(tr("ui.screen.h265_toggle")).size(12.5).color(p.text)).on_hover_text(tr("ui.screen.h265_hint"));
            });
            ui.add_space(4.0);
            egui::Frame::new().fill(p.warn.linear_multiply(0.10)).stroke(Stroke::new(1.0, p.warn.linear_multiply(0.45))).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(if self.data.settings.screen_share { tr("ui.screen.sharing") } else { tr("ui.screen.not_h264") }).size(13.0).color(if self.data.settings.screen_share { p.good } else { p.warn }).strong()).wrap());
                if self.data.settings.screen_share {
                    let enc = self.screen_enc.lock().map(|g| g.clone()).unwrap_or_default();
                    if !enc.is_empty() {
                        ui.label(RichText::new(format!("{} · {}", tr("ui.screen.encoder"), enc)).size(11.5).color(p.faint));
                    }
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.screen.share_note")).size(12.5).color(p.text)).wrap());
            });
            ui.add_space(8.0);
            if let Some(err) = &self.screen_error {
                ui.add(egui::Label::new(RichText::new(tr("ui.screen.capture_failed").replace("{}", err.as_str())).size(13.0).color(p.bad)).wrap());
                ui.add(egui::Label::new(RichText::new(tr("ui.screen.capture_fail_hint")).size(12.0).color(p.muted)).wrap());
            }
            if let Some(tex) = self.screen_tex.clone() {
                let info = self.screen_info.as_ref();
                let (fw, fh, ow, oh, took, mon, ts) = info.map(|i| (i.full_width, i.full_height, i.width, i.height, i.took_ms, i.monitors, i.captured_at)).unwrap_or((0, 0, 0, 0, 0, 1, 0));
                ui.horizontal_wrapped(|ui| {
                    theme::badge(ui, &p, &format!("{} × {}", fw, fh), p.accent);
                    theme::badge(ui, &p, &if mon == 1 { tr("ui.screen.monitor_one").replace("{}", &mon.to_string()) } else { tr("ui.screen.monitor_many").replace("{}", &mon.to_string()) }, p.faint);
                    theme::badge(ui, &p, &format!("{} ms", took), p.good);
                    theme::badge(ui, &p, &tr("ui.screen.preview").replacen("{}", &ow.to_string(), 1).replacen("{}", &oh.to_string(), 1), p.faint);
                    theme::badge(ui, &p, &format!("{} · {}", tr("ui.screen.capture_backend"), crate::platform::capture_backend()), p.faint);
                    ui.label(RichText::new(tr("ui.screen.captured").replace("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, ts))).size(11.5).color(p.faint));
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
                ui.label(RichText::new(tr("ui.screen.capturing")).size(13.0).color(p.muted));
            }
        });
        ui.add_space(12.0);

        // Remote screen viewer
        let active = self.net.active();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.screen.remote_title"), Some(tr("ui.screen.remote_subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    match (&active, &self.remote_info) {
                        (Some(a), Some((w, h, ts))) => {
                            theme::badge(ui, &p, &format!("{w}×{h} · {:.0} {}", self.remote_frames, tr("ui.screen.frames")), p.good);
                            if !self.remote_codec.is_empty() {
                                theme::badge(ui, &p, self.remote_codec, if self.remote_codec == "H.264" { p.accent } else { p.faint });
                            }
                            ui.label(RichText::new(tr("ui.screen.last_frame").replacen("{}", a.name.as_str(), 1).replacen("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, *ts), 1)).size(11.5).color(p.faint));
                        }
                        (Some(_), None) => { theme::badge(ui, &p, tr("ui.screen.waiting_frames"), p.warn); }
                        _ => { theme::badge(ui, &p, tr("ui.screen.not_connected"), p.faint); }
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
                    self.data.push_activity_key("screen", if allow { "ui.act.rc_allowed" } else { "ui.act.rc_off" }, &[]);
                    self.save();
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.screen.allow_control")).size(12.5).color(p.text)).wrap());
                if self.data.settings.allow_remote_control {
                    theme::badge(ui, &p, tr("ui.screen.control_allowed"), p.warn);
                }
            });
            ui.add_space(4.0);
            if active.is_none() {
                ui.add(egui::Label::new(RichText::new(tr("ui.screen.connect_hint")).size(13.0).color(p.muted)).wrap());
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
                    ui.label(RichText::new(tr("ui.screen.control_remote")).size(12.5).color(p.text));
                    ui.add(egui::Label::new(RichText::new(tr("ui.screen.control_hint")).size(11.5).color(p.muted)).wrap());
                    if self.remote_control { theme::badge(ui, &p, tr("ui.screen.control_on"), p.accent); }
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
                        ui.label(RichText::new(tr("ui.screen.keys")).size(12.0).color(p.muted));
                        for (label, spec) in [
                            ("Enter", "enter"), ("Esc", "esc"), ("Tab", "tab"), ("⌫", "backspace"), ("Del", "delete"),
                            ("↑", "up"), ("↓", "down"), ("←", "left"), ("→", "right"), ("Home", "home"), ("End", "end"),
                            ("Ctrl+A", "ctrl+a"), ("Ctrl+C", "ctrl+c"), ("Ctrl+V", "ctrl+v"), ("Alt+Tab", "alt+tab"),
                        ] {
                            if theme::small_button(ui, &p, label).on_hover_text(tr("ui.screen.send_key").replace("{}", spec)).clicked() {
                                if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, "key", 0.0, 0.0, spec); }
                            }
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let resp = ui.add(egui::TextEdit::singleline(&mut self.remote_text).hint_text(tr("ui.screen.type_hint")).desired_width(ui.available_width() - 110.0).margin(Margin::symmetric(10, 8)));
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let clicked = theme::button(ui, &p, tr("ui.screen.send_text"), true, false).clicked();
                        if (enter || clicked) && !self.remote_text.is_empty() {
                            let text = std::mem::take(&mut self.remote_text);
                            if let Some(t) = self.route_peer("input") { self.net.send_remote_input_to(&t.id, "text", 0.0, 0.0, &text); }
                        }
                    });
                }
            } else {
                ui.add(egui::Label::new(RichText::new(tr("ui.screen.waiting_share").replace("{}", active.as_ref().map(|a| a.name.clone()).unwrap_or_default().as_str())).size(13.0).color(p.muted)).wrap());
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.screen.cat_title"), Some(tr("ui.screen.cat_sub")));
            for (title, body) in [
                (tr("ui.screen.cat1_title"), tr("ui.screen.cat1_body")),
                (tr("ui.screen.cat2_title"), tr("ui.screen.cat2_body")),
                (tr("ui.screen.cat3_title"), tr("ui.screen.cat3_body")),
                (tr("ui.screen.cat4_title"), tr("ui.screen.cat4_body")),
                (tr("ui.screen.cat5_title"), tr("ui.screen.cat5_body")),
                (tr("ui.screen.cat6_title"), tr("ui.screen.cat6_body")),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("•").size(13.0).color(p.accent));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(theme::strong(title, 13.0, p.text));
                        ui.add(egui::Label::new(RichText::new(body).size(12.0).color(p.muted)).wrap());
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
