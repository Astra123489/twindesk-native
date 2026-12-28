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
            if active.is_none() {
                ui.label(RichText::new("Connect a computer, then turn on Share my screen on that computer to see its screen here.").size(13.0).color(p.muted));
            } else if let Some(tex) = self.remote_tex.clone() {
                let (ow, oh) = self.remote_info.map(|(w, h, _)| (w, h)).unwrap_or((1, 1));
                let max_w = (ui.available_width() - 4.0).min(980.0);
                let scale = (max_w / ow.max(1) as f32).min(1.0);
                let size = Vec2::new(ow as f32 * scale, oh as f32 * scale);
                ui.vertical_centered(|ui| {
                    egui::Frame::new().fill(Color32::BLACK).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(4)).show(ui, |ui| {
                        ui.add(egui::Image::new(egui::load::SizedTexture::new(tex.id(), size)).corner_radius(7));
                    });
                });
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
