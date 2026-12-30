// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Mirroring page: the phone screen in a window — live ADB snapshot preview with tap/swipe/keys/text, plus an external scrcpy window.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui, Vec2};
use std::sync::atomic::Ordering;

impl TwinDeskApp {
    pub(crate) fn page_mirror(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let live = self.phone_live.load(Ordering::Relaxed);
        let streaming = self.phone_stream.is_some();
        let scrcpy_on = self.scrcpy.is_some();
        let sc_screen = self.scrcpy.as_ref().map(|s| s.screen);
        let mut start = false;
        let mut stop = false;
        let mut start_stream = false;
        let mut stop_stream = false;
        let mut scrcpy_source: Option<crate::services::scrcpy_server::VideoSource> = None;
        let mut stop_scrcpy = false;
        let mut launch_app = false;
        let mut sc_touch: Vec<(crate::services::scrcpy_server::TouchAction, u64, i32, i32, f32)> = Vec::new();
        let mut sc_scroll: Option<(i32, i32, f32)> = None;
        let mut open_scrcpy = false;
        let mut tap_at: Option<(u32, u32)> = None;
        let mut key_ev: Option<i32> = None;
        let mut type_text = false;
        let mut swipe: Option<(u32, u32, u32, u32)> = None;
        let mut goto_phone = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.mirror.title"), Some(tr("ui.mirror.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if scrcpy_on { theme::badge(ui, &p, &tr("ui.mirror.scrcpy_badge").replace("{}", &self.scrcpy_frames.to_string()), p.good); }
                    else if streaming { theme::badge(ui, &p, &tr("ui.mirror.h264_badge").replace("{}", &self.phone_stream_frames.to_string()), p.good); }
                    else if live { theme::badge(ui, &p, &tr("ui.phone.live_badge").replace("{}", &self.phone_frames.to_string()), p.good); }
                    else { theme::badge(ui, &p, tr("ui.phone.live_preview"), p.faint); }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if !live && ready && theme::button(ui, &p, tr("ui.mirror.start"), true, false).clicked() { start = true; }
                if live && theme::button(ui, &p, tr("ui.mirror.stop"), false, true).clicked() { stop = true; }
                if ready && !streaming && !scrcpy_on && theme::button(ui, &p, tr("ui.mirror.h264_start"), false, false).on_hover_text(tr("ui.mirror.h264_hint")).clicked() { start_stream = true; }
                if streaming && theme::button(ui, &p, tr("ui.mirror.h264_stop"), false, true).clicked() { stop_stream = true; }
                if ready && !scrcpy_on && theme::button(ui, &p, tr("ui.mirror.scrcpy_start"), true, false).on_hover_text(tr("ui.mirror.scrcpy_hint")).clicked() { scrcpy_source = Some(crate::services::scrcpy_server::VideoSource::Display); }
                if ready && !scrcpy_on && theme::button(ui, &p, tr("ui.mirror.camera_btn"), false, false).on_hover_text(tr("ui.mirror.camera_hint")).clicked() { scrcpy_source = Some(crate::services::scrcpy_server::VideoSource::Camera); }
                if ready && !scrcpy_on && theme::button(ui, &p, tr("ui.mirror.vdisplay_btn"), false, false).on_hover_text(tr("ui.mirror.vdisplay_hint")).clicked() { scrcpy_source = Some(crate::services::scrcpy_server::VideoSource::VirtualDisplay(1280, 720, 240)); }
                if scrcpy_on && theme::button(ui, &p, tr("ui.mirror.scrcpy_stop"), false, true).clicked() { stop_scrcpy = true; }
                if ready && theme::button(ui, &p, tr("ui.mirror.scrcpy_open"), false, false).on_hover_text(tr("ui.phone.mirror_scrcpy_hint")).clicked() { open_scrcpy = true; }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut audio = self.data.settings.mirror_audio;
                if theme::toggle(ui, &p, &mut audio, true) {
                    self.data.settings.mirror_audio = audio;
                    self.data.push_activity_key("phone", if audio { "ui.act.phone_audio_on" } else { "ui.act.phone_audio_off" }, &[]);
                    self.save();
                }
                ui.label(RichText::new(tr("ui.mirror.audio_toggle")).size(12.5).color(p.text)).on_hover_text(tr("ui.mirror.audio_hint"));
            });
            if scrcpy_on {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.scrcpy_app).hint_text(tr("ui.mirror.app_placeholder")).desired_width(210.0).margin(egui::Margin::symmetric(8, 6)));
                    if theme::button(ui, &p, tr("ui.mirror.app_btn"), false, false).on_hover_text(tr("ui.mirror.app_hint")).clicked() { launch_app = true; }
                });
            }
            ui.horizontal_wrapped(|ui| {
                let mut h265 = self.data.settings.mirror_h265;
                if theme::toggle(ui, &p, &mut h265, true) {
                    self.data.settings.mirror_h265 = h265;
                    self.data.push_activity_key("phone", if h265 { "ui.act.h265_on" } else { "ui.act.h265_off" }, &[]);
                    self.save();
                }
                ui.label(RichText::new(tr("ui.mirror.h265_toggle")).size(12.5).color(p.text)).on_hover_text(tr("ui.mirror.h265_hint"));
            });
            if let Some((ok, msg)) = &self.phone_stream_msg {
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
            if let Some((ok, msg)) = &self.scrcpy_msg {
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
        });
        ui.add_space(12.0);

        if selected.is_none() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.pfiles.no_device")).size(13.0).color(p.muted));
                if theme::button(ui, &p, tr("ui.pfiles.go_phone"), true, false).clicked() { goto_phone = true; }
            });
        } else if !ready {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.phone.not_ready")).size(12.5).color(p.warn));
            });
        } else if let Some((tex, (w, h))) = self.scrcpy_tex.clone().map(|t| (t, self.scrcpy_info.map(|i| (i.0, i.1)).unwrap_or((1, 1))))
            .or_else(|| self.phone_stream_tex.clone().map(|t| (t, self.phone_stream_info.map(|i| (i.0, i.1)).unwrap_or((1, 1)))))
            .or_else(|| self.phone_tex.clone().map(|t| (t, self.phone_tex_info.map(|i| (i.0, i.1)).unwrap_or((1, 1)))))
        {
            let avail = (ui.available_width() - 8.0).min(520.0);
            let scale = (avail / w as f32).min(520.0 / h.max(1) as f32).min(1.0);
            let size = egui::vec2(w as f32 * scale, h as f32 * scale);
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let resp = ui.add(egui::Image::new((tex.id(), size)).sense(if sc_screen.is_some() { egui::Sense::click_and_drag() } else { egui::Sense::click() }));
                if let Some((dw, dh)) = sc_screen {
                    // scrcpy control mode: real touch events (mouse drag = touch drag, two fingers = pinch,
                    // wheel = scroll message) sent over the scrcpy control socket.
                    use crate::services::scrcpy_server::TouchAction;
                    let r = resp.rect;
                    let map = |pos: egui::Pos2| -> (i32, i32) {
                        let nx = ((pos.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0);
                        let ny = ((pos.y - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0);
                        ((nx * dw as f32) as i32, (ny * dh as f32) as i32)
                    };
                    let touches: Vec<(u64, egui::TouchPhase, egui::Pos2)> = ui.input(|i| i.events.iter().filter_map(|e| match e {
                        egui::Event::Touch { id, phase, pos, .. } => Some((id.0 + 1, *phase, *pos)),
                        _ => None,
                    }).collect());
                    for (pid, phase, pos) in &touches {
                        let (x, y) = map(*pos);
                        let (act, pressure) = match phase {
                            egui::TouchPhase::Start => (TouchAction::Down, 1.0),
                            egui::TouchPhase::Move => (TouchAction::Move, 1.0),
                            egui::TouchPhase::End | egui::TouchPhase::Cancel => (TouchAction::Up, 0.0),
                        };
                        sc_touch.push((act, *pid, x, y, pressure));
                    }
                    if touches.is_empty() {
                        let pos = resp.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.latest_pos()));
                        if let Some(pos) = pos {
                            let (x, y) = map(pos);
                            if resp.drag_started() {
                                sc_touch.push((TouchAction::Down, 0, x, y, 1.0));
                            } else if resp.dragged() {
                                sc_touch.push((TouchAction::Move, 0, x, y, 1.0));
                            } else if resp.drag_stopped() {
                                sc_touch.push((TouchAction::Up, 0, x, y, 0.0));
                            } else if resp.clicked() {
                                sc_touch.push((TouchAction::Down, 0, x, y, 1.0));
                                sc_touch.push((TouchAction::Up, 0, x, y, 0.0));
                            }
                        }
                    }
                    if resp.hovered() {
                        let dy = ui.input(|i| i.smooth_scroll_delta.y);
                        if dy.abs() > 1.0 {
                            let (x, y) = resp.interact_pointer_pos().map(map).unwrap_or((dw as i32 / 2, dh as i32 / 2));
                            sc_scroll = Some((x, y, (dy / 120.0).clamp(-1.0, 1.0)));
                        }
                    }
                } else if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let r = resp.rect;
                        let nx = ((pos.x - r.left()) / r.width()).clamp(0.0, 1.0);
                        let ny = ((pos.y - r.top()) / r.height()).clamp(0.0, 1.0);
                        tap_at = Some(((nx * w as f32) as u32, (ny * h as f32) as u32));
                    }
                }
                ui.label(RichText::new(tr("ui.mirror.tap_hint")).size(11.0).color(p.faint));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, key) in [(tr("ui.phone.key_back"), 4), (tr("ui.phone.key_home"), 3), (tr("ui.phone.key_recent"), 187), (tr("ui.phone.key_power"), 26)] {
                        if theme::button(ui, &p, label, false, false).clicked() { key_ev = Some(key); }
                    }
                });
                ui.add_space(4.0);
                let (cw, ch) = (w.max(1), h.max(1));
                let dx = (cw / 5).max(60);
                let dy = (ch / 6).max(80);
                let (cx, cy) = (cw / 2, ch / 2);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("ui.phone.swipe")).size(12.0).color(p.muted));
                    for (sym, hint, coords) in [
                        ("↑", tr("ui.phone.swipe_up"), (cx, cy + dy, cx, cy.saturating_sub(dy))),
                        ("↓", tr("ui.phone.swipe_down"), (cx, cy.saturating_sub(dy), cx, cy + dy)),
                        ("←", tr("ui.phone.swipe_left"), (cx + dx, cy, cx.saturating_sub(dx), cy)),
                        ("→", tr("ui.phone.swipe_right"), (cx.saturating_sub(dx), cy, cx + dx, cy)),
                    ] {
                        if theme::button(ui, &p, sym, false, false).on_hover_text(hint).clicked() { swipe = Some(coords); }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.phone_type_text).hint_text(tr("ui.phone.type_hint")).desired_width(ui.available_width() - 130.0).margin(Margin::symmetric(10, 8)));
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if (enter || theme::button(ui, &p, tr("ui.phone.type_btn"), false, false).clicked()) && !self.phone_type_text.is_empty() { type_text = true; }
                });
            });
        } else {
            // Electron-style dark stage placeholder while nothing is streaming yet.
            egui::Frame::new().fill(Color32::from_rgb(0x0d, 0x0d, 0x10)).corner_radius(CornerRadius::same(20)).inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 340.0), egui::Sense::hover());
                ui.painter().text(egui::pos2(r.center().x, r.center().y - 16.0), egui::Align2::CENTER_CENTER, "▯", egui::FontId::new(34.0, egui::FontFamily::Proportional), Color32::from_rgba_unmultiplied(255, 255, 255, 60));
                ui.painter().text(egui::pos2(r.center().x, r.center().y + 24.0), egui::Align2::CENTER_CENTER, tr("ui.mirror.empty"), egui::FontId::new(13.0, egui::FontFamily::Proportional), Color32::from_rgba_unmultiplied(255, 255, 255, 150));
            });
        }
        ui.add_space(16.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.mirror.notyet_title"), None);
            for key in ["ui.mirror.notyet_1", "ui.mirror.notyet_2", "ui.mirror.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
            let _ = (CornerRadius::same(0), Stroke::NONE, Align::Min, Layout::top_down(Align::Min));
        });

        if goto_phone { self.page = Page::Phone; }
        if let Some(source) = scrcpy_source {
            if let (Some(pb), Some(serial)) = (&path, &selected) {
                use crate::services::scrcpy_server::VideoSource;
                self.scrcpy = None;
                self.scrcpy_frames = 0;
                self.scrcpy_tex = None;
                let screen = adb::shell(pb, serial, "wm size").ok().and_then(|t| crate::services::phone_stream::parse_wm_size(&t)).unwrap_or((1080, 2400));
                // Audio comes from the phone's output, which only exists for the real screen.
                let with_audio = self.data.settings.mirror_audio && source == VideoSource::Display;
                let codec = if self.data.settings.mirror_h265 { "h265" } else { "h264" };
                match crate::services::scrcpy_server::start(pb.clone(), serial.clone(), screen, 800, 4_000_000, 30, with_audio, codec, source, self.events_tx.clone(), ui.ctx().clone()) {
                    Ok(sess) => {
                        let audio_note = match &sess.audio { Some(a) => format!(" · {a}"), None => String::new() };
                        let label = match source {
                            VideoSource::Display => tr("ui.mirror.scrcpy_start"),
                            VideoSource::Camera => tr("ui.mirror.camera_btn"),
                            VideoSource::VirtualDisplay(..) => tr("ui.mirror.vdisplay_btn"),
                        };
                        self.scrcpy_msg = Some((true, format!("{label}: {} · {}{audio_note}", sess.device_name, sess.codec)));
                        let src_name = match source { VideoSource::Display => tr("ui.act.src_screen"), VideoSource::Camera => tr("ui.act.src_camera"), VideoSource::VirtualDisplay(..) => tr("ui.act.src_vdisplay") };
                        self.data.push_activity_key("phone", "ui.act.scrcpy_started", &[codec, serial.as_str(), sess.device_name.as_str(), src_name]);
                        self.scrcpy = Some(sess);
                        self.save();
                    }
                    Err(e) => self.scrcpy_msg = Some((false, e)),
                }
            }
        }
        if stop_scrcpy {
            if let Some(sess) = self.scrcpy.take() { sess.stop(); }
            self.scrcpy_tex = None;
            self.scrcpy_frames = 0;
            self.scrcpy_msg = Some((true, tr("ui.mirror.scrcpy_stop").to_string()));
        }
        if let Some(sess) = &self.scrcpy {
            for (act, pid, x, y, pressure) in &sc_touch { sess.touch(*act, *pid, *x, *y, *pressure); }
            if let Some((x, y, v)) = sc_scroll { sess.scroll(x, y, 0.0, v); }
            if launch_app {
                let app = self.scrcpy_app.trim().to_string();
                if app.is_empty() {
                    self.scrcpy_msg = Some((false, tr("ui.mirror.app_need").to_string()));
                } else if sess.start_app(&app) {
                    self.scrcpy_msg = Some((true, tr("ui.mirror.app_sent").replacen("{}", &app, 1)));
                    self.data.push_activity_key("phone", "ui.act.scrcpy_app", &[&app]);
                    self.save();
                } else {
                    self.scrcpy_msg = Some((false, tr("ui.mirror.app_need").to_string()));
                }
            }
        }
        if start_stream {
            if let (Some(pb), Some(serial)) = (&path, &selected) {
                self.phone_stream = None;
                self.phone_stream_frames = 0;
                self.phone_stream_tex = None;
                let screen = adb::shell(pb, serial, "wm size").ok().and_then(|t| crate::services::phone_stream::parse_wm_size(&t)).unwrap_or((1080, 2400));
                self.phone_stream = Some(crate::services::phone_stream::start(pb.clone(), serial.clone(), screen, 4_000_000, self.events_tx.clone(), ui.ctx().clone()));
                self.phone_stream_msg = Some((true, tr("ui.mirror.h264_start").to_string()));
                self.data.push_activity_key("phone", "ui.act.h264_started", &[serial.as_str()]);
                self.save();
            }
        }
        if stop_stream {
            if let Some(s) = self.phone_stream.take() { s.stop(); }
            self.phone_stream_tex = None;
            self.phone_stream_frames = 0;
            self.phone_stream_msg = Some((true, tr("ui.mirror.h264_stop").to_string()));
        }
        if start {
            if let Some(serial) = &selected {
                self.phone_live.store(true, Ordering::Relaxed);
                *self.phone_live_serial.lock().unwrap() = Some(serial.clone());
                self.data.push_activity_key("phone", "ui.act.preview_started", &[serial.as_str()]);
                self.save();
            }
        }
        if stop {
            self.phone_live.store(false, Ordering::Relaxed);
            *self.phone_live_serial.lock().unwrap() = None;
        }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if open_scrcpy {
                match crate::services::scrcpy::launch(serial) {
                    Ok(exe) => { self.data.push_activity_key("phone", "ui.act.scrcpy_window", &[serial.as_str()]); self.save(); self.toast(format!("scrcpy started: {}", exe.display())); }
                    Err(_) => self.toast(tr("ui.mirror.no_scrcpy")),
                }
            }
            if let Some((x, y)) = tap_at {
                if let Err(e) = adb::input_tap(pb, serial, x, y) { self.toast(format!("Tap failed: {e}")); }
            }
            if let Some(key) = key_ev {
                if let Err(e) = adb::keyevent(pb, serial, key) { self.toast(format!("Key failed: {e}")); }
            }
            if type_text {
                let text = std::mem::take(&mut self.phone_type_text);
                if let Err(e) = adb::input_text(pb, serial, &text) { self.toast(format!("Typing failed: {e}")); }
            }
            if let Some((x1, y1, x2, y2)) = swipe {
                if let Err(e) = adb::input_swipe(pb, serial, x1, y1, x2, y2, 220) { self.toast(format!("Swipe failed: {e}")); }
            }
        }
    }
}
