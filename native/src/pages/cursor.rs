// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Cursor & Input: consolidates pointer sharing (live pointer map, position broadcast, edge handoff),
// the opt-in tdv2 UDP input lane, remote-control consent and the input routing target. Drag
// gestures and full hardware cursor sharing remain planned.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke, Ui};
use std::time::Instant;

impl TwinDeskApp {
    pub(crate) fn page_cursor(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let actives = self.net.actives();
        let input_target = self.route_peer("input");

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                match &active {
                    Some(a) => { theme::badge(ui, &p, &format!("CONNECTED · {}", a.name.to_uppercase()), p.good); }
                    None => { theme::badge(ui, &p, "NOT CONNECTED", p.warn); }
                }
                match &input_target {
                    Some(t) => { theme::badge(ui, &p, &format!("INPUT ROUTES TO · {}", t.name.to_uppercase()), p.accent); }
                    None => { theme::badge(ui, &p, "NO INPUT TARGET", p.faint); }
                }
                theme::badge(ui, &p, if self.data.settings.allow_remote_control { "CONTROL ALLOWED HERE" } else { "CONTROL BLOCKED HERE" }, if self.data.settings.allow_remote_control { p.warn } else { p.faint });
                theme::badge(ui, &p, if self.data.settings.share_pointer { "SHARING POINTER" } else { "POINTER PRIVATE" }, if self.data.settings.share_pointer { p.good } else { p.faint });
            });
        });
        ui.add_space(12.0);

        // Pointer map + sharing controls
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.cursor.pointer_map"), Some("Where each connected computer's cursor is right now (normalised over its primary screen), plus the sharing switches. Positions are only broadcast while Share pointer position is on."));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut sp = self.data.settings.share_pointer;
                if theme::toggle(ui, &p, &mut sp, true) {
                    self.data.settings.share_pointer = sp;
                    self.data.push_activity("multi", if sp { "Pointer position sharing on" } else { "Pointer position sharing off" });
                    self.save();
                }
                ui.label(RichText::new(tr("ui.cursor.share_pointer")).size(12.5).color(p.text));
                ui.add_space(10.0);
                let mut ph = self.data.settings.pointer_handoff;
                if theme::toggle(ui, &p, &mut ph, true) {
                    self.data.settings.pointer_handoff = ph;
                    self.pointer_handoff.store(ph, std::sync::atomic::Ordering::Relaxed);
                    self.data.push_activity("multi", if ph { "Pointer handoff on (experimental)" } else { "Pointer handoff off" });
                    self.save();
                }
                ui.label(RichText::new(tr("ui.cursor.handoff")).size(12.5).color(p.text));
            });
            ui.add_space(6.0);
            let map_w = (ui.available_width() - 4.0).min(760.0);
            let map_h = (map_w * 9.0 / 16.0).max(170.0);
            let own = crate::platform::cursor_pos_norm();
            let mut peers: Vec<(String, f32, f32, u64)> = self.peer_pointers.iter().map(|(n, (x, y, t))| (n.clone(), *x, *y, t.elapsed().as_secs())).collect();
            peers.sort_by(|a, b| a.0.cmp(&b.0));
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(1)).show(ui, |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(map_w - 2.0, map_h - 2.0), egui::Sense::hover());
                let painter = ui.painter();
                for i in 1..4 {
                    let x = rect.left() + rect.width() * i as f32 / 4.0;
                    painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(1.0, p.border));
                    let y = rect.top() + rect.height() * i as f32 / 4.0;
                    painter.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], Stroke::new(1.0, p.border));
                }
                let to_pos = |x: f32, y: f32| egui::pos2(rect.left() + x.clamp(0.0, 1.0) * rect.width(), rect.top() + y.clamp(0.0, 1.0) * rect.height());
                if let Some((x, y)) = own {
                    let pos = to_pos(x, y);
                    painter.circle_filled(pos, 6.0, p.accent);
                    painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, "This PC", egui::FontId::proportional(11.0), p.text);
                }
                let cols = [Color32::from_rgb(0x30, 0xd1, 0x58), Color32::from_rgb(0xff, 0x9f, 0x0a), Color32::from_rgb(0xbf, 0x5a, 0xf2), Color32::from_rgb(0xff, 0x45, 0x3a)];
                for (i, (name, x, y, age)) in peers.iter().enumerate() {
                    let pos = to_pos(*x, *y);
                    let col = cols[i % cols.len()];
                    if *age <= 15 {
                        painter.circle_filled(pos, 6.0, col);
                        painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, format!("{} ({}s)", name, age), egui::FontId::proportional(11.0), p.text);
                    } else {
                        painter.circle_stroke(pos, 5.0, Stroke::new(1.0, p.faint));
                        painter.text(pos + egui::vec2(10.0, -8.0), egui::Align2::LEFT_CENTER, format!("{} (stale)", name), egui::FontId::proportional(11.0), p.faint);
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Accent dot = this computer. Peer dots update about once a second while their Share pointer position is on; stale markers fade after 15 s. Handoff (experimental) warps the remote pointer when your cursor is pushed against the left/right screen edge — the other computer must allow remote control.").size(11.5).color(p.faint));
        });
        ui.add_space(12.0);

        // tdv2 UDP input lane
        let lane_stats = self.udp_lane.as_ref().map(|l| l.stats());
        let mut lane_rotate = false;
        let mut lane_copy = false;
        let mut lane_test = false;
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                match &lane_stats {
                    Some(st) if st.enabled => { theme::badge(ui, &p, &format!("LISTENING · UDP {}", st.port), p.good); }
                    Some(st) => { theme::badge(ui, &p, &format!("OFF · UDP {}", st.port), p.faint); }
                    None => { theme::badge(ui, &p, "LANE UNAVAILABLE", p.bad); }
                }
                if let Some(st) = &lane_stats {
                    theme::badge(ui, &p, &format!("{} ACCEPTED · {} REJECTED", st.accepted, st.rejected), if st.accepted > 0 { p.accent } else { p.faint });
                }
                theme::badge(ui, &p, "TDV2 UDP INPUT LANE", p.accent);
            });
            ui.add_space(4.0);
            theme::section_title(ui, &p, "tdv2 UDP input lane", Some("Opt-in low-latency lane for pointer and key events: token-authenticated JSON datagrams over UDP that skip the TCP/TLS session round trip. Off by default. Accepted events are routed to the input channel target and still need remote-control consent on the receiving computer."));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut on = self.data.settings.udp_lane_enabled;
                if theme::toggle(ui, &p, &mut on, true) {
                    self.data.settings.udp_lane_enabled = on;
                    if let Some(l) = &self.udp_lane { l.set_enabled(on); }
                    self.data.push_activity("input", if on { "tdv2 UDP input lane on" } else { "tdv2 UDP input lane off" });
                    self.save();
                }
                ui.label(RichText::new("Enable tdv2 UDP input lane").size(12.5).color(p.text));
                ui.add_space(10.0);
                ui.label(RichText::new("Port").size(12.5).color(p.muted));
                let mut port_edit = self.data.settings.udp_lane_port as u32;
                if ui.add(egui::DragValue::new(&mut port_edit).range(1024..=65535).speed(1)).changed() {
                    self.data.settings.udp_lane_port = port_edit as u16;
                    self.save();
                }
                let running_port = lane_stats.as_ref().map(|s| s.port).unwrap_or(self.data.settings.udp_lane_port);
                ui.label(RichText::new(format!("(listening on {running_port}; restart to apply a change)")).size(11.5).color(p.faint));
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Lane token").size(12.5).color(p.muted));
                ui.label(RichText::new(self.data.settings.udp_lane_token.clone()).size(13.0).color(p.text).monospace());
                if theme::button(ui, &p, "Copy token", false, false).clicked() { lane_copy = true; }
                if theme::button(ui, &p, "New token", false, false).on_hover_text("Regenerate the lane token; senders that still use the old token are rejected immediately").clicked() { lane_rotate = true; }
            });
            if let Some(st) = &lane_stats {
                if let Some(err) = &st.error {
                    ui.label(RichText::new(err.clone()).size(11.5).color(p.warn));
                }
                let last = if st.last_from.is_empty() { "no datagrams yet".to_string() } else { format!("last sender {}", st.last_from) };
                ui.label(RichText::new(format!("{} received · {} accepted · {} rejected · {}", st.received, st.accepted, st.rejected, last)).size(11.5).color(p.faint));
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let target = self.route_peer("input");
                let can_send = self.udp_lane.is_some() && self.data.settings.udp_lane_enabled && target.is_some();
                ui.add_enabled_ui(can_send, |ui| {
                    if theme::button(ui, &p, "Send test move", false, false).on_hover_text("Sends a move to the centre of the routed input computer using its IP address and this lane port (both computers should use the same lane port and token)").clicked() { lane_test = true; }
                });
                match &target {
                    Some(t) => { ui.label(RichText::new(format!("Test target {} · datagram {{\"token\":\"…\",\"kind\":\"move\",\"x\":0.5,\"y\":0.5}}", t.address)).size(11.5).color(p.faint)); }
                    None => { ui.label(RichText::new("Connect a computer to send a test datagram.").size(11.5).color(p.faint)); }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new("From a script: twindesk-native --udp-input <host:port> '{\"token\":\"…\",\"kind\":\"move\",\"x\":0.5,\"y\":0.5}' — kinds: move, click_left, click_right, drag (value \"x2,y2\"), wheel (value 120 or -120), text, key (value \"ctrl+a\").").size(11.5).color(p.faint));
        });
        if lane_copy {
            let tok = self.data.settings.udp_lane_token.clone();
            self.copy_text(&tok, false);
            self.toast(tr("ui.toast.lane_token_copied").to_string());
        }
        if lane_rotate {
            let tok = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
            self.data.settings.udp_lane_token = tok.clone();
            if let Some(l) = &self.udp_lane { l.set_token(&tok); }
            self.data.push_activity("input", "tdv2 UDP lane token regenerated");
            self.save();
            self.toast(tr("ui.toast.lane_token_regen").to_string());
        }
        if lane_test {
            if let Some(t) = self.route_peer("input") {
                let ip = t.address.rsplit_once(':').map(|(h, _)| h.to_string()).unwrap_or_else(|| t.address.clone());
                let dest = format!("{ip}:{}", lane_stats.as_ref().map(|s| s.port).unwrap_or(self.data.settings.udp_lane_port));
                let res = self.udp_lane.as_ref().ok_or_else(|| "lane is not running".to_string()).and_then(|l| l.send_test(&dest, "move", 0.5, 0.5, ""));
                match res {
                    Ok(n) => {
                        self.data.push_activity("input", format!("tdv2 UDP lane test datagram ({n} bytes) sent to {dest}"));
                        self.toast(tr("ui.toast.lane_test_sent").replacen("{}", &dest, 1));
                        self.save();
                    }
                    Err(e) => { self.toast(tr("ui.toast.lane_test_failed").replacen("{}", &e.to_string(), 1)); }
                }
            }
        }
        ui.add_space(12.0);

        // Gamepad → remote input (XInput → tdv2 UDP lane)
        let mut pad_toggle = false;
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let live = self.gamepad_forward && self.udp_lane.is_some() && self.data.settings.udp_lane_enabled;
                theme::badge(ui, &p, "GAMEPAD → REMOTE INPUT", if live { p.good } else { p.faint });
                match &self.pad_seen {
                    Some((slot, pad)) => { theme::badge(ui, &p, &format!("CONTROLLER {slot}"), p.accent); ui.label(RichText::new(crate::services::gamepad::describe(*slot, pad)).size(11.5).color(p.faint).monospace()); }
                    None if self.gamepad_forward => { theme::badge(ui, &p, "NO CONTROLLER", p.warn); }
                    None => {}
                }
            });
            ui.add_space(4.0);
            theme::section_title(ui, &p, "Gamepad", Some("Forward an Xbox-compatible controller (XInput) to the routed input computer over the tdv2 UDP lane. Left stick moves the pointer, A/B click, X/Y press Enter/Esc, LB/RB scroll, right stick scrolls. Needs the lane enabled on both computers and remote-control consent on the receiving one."));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut on = self.gamepad_forward;
                if theme::toggle(ui, &p, &mut on, true) { pad_toggle = on; }
                ui.label(RichText::new("Forward gamepad to the routed computer").size(12.5).color(p.text));
            });
            ui.add_space(3.0);
            let dest = self.lane_dest();
            let hint = match (&dest, self.data.settings.udp_lane_enabled) {
                (Some(d), true) => format!("Sending to {d} · pointer starts at the centre of the remote screen"),
                (Some(_), false) => "The tdv2 UDP lane is off — enable it above to forward the gamepad".to_string(),
                (None, _) => "Connect a computer and route the input channel to it first".to_string(),
            };
            ui.label(RichText::new(hint).size(11.5).color(p.faint));
        });

        if pad_toggle {
            self.gamepad_forward = pad_toggle;
            self.pad_prev_buttons = 0;
            self.pad_last = None;
            self.data.push_activity("input", if pad_toggle { "Gamepad forwarding on" } else { "Gamepad forwarding off" });
            self.save();
            self.toast(tr(if pad_toggle { "ui.toast.gamepad_on" } else { "ui.toast.gamepad_off" }).to_string());
        }
        if self.gamepad_forward {
            let now = Instant::now();
            let dt = self.pad_last.map(|t| now.duration_since(t).as_secs_f32()).unwrap_or(0.0).clamp(0.0, 0.1);
            self.pad_last = Some(now);
            match crate::services::gamepad::first_pad() {
                Some((slot, pad)) => {
                    self.pad_seen = Some((slot, pad));
                    let (nx, ny) = crate::services::gamepad::step_cursor(self.pad_pos, pad.lx, pad.ly, dt, crate::services::gamepad::CURSOR_SPEED);
                    let moved = (nx - self.pad_pos.0).abs() > 0.0004 || (ny - self.pad_pos.1).abs() > 0.0004;
                    self.pad_pos = (nx, ny);
                    if let (Some(dest), Some(lane)) = (self.lane_dest(), self.udp_lane.as_ref()) {
                        if lane.stats().enabled {
                            if moved {
                                let _ = lane.send_test(&dest, "move", nx, ny, "");
                            }
                            for (kind, value) in crate::services::gamepad::button_events(self.pad_prev_buttons, pad.buttons) {
                                let _ = lane.send_test(&dest, kind, nx, ny, value);
                            }
                            let ticks = crate::services::gamepad::wheel_ticks(pad.ry);
                            if ticks != 0 && self.pad_wheel_last.map(|t| now.duration_since(t).as_millis() >= 110).unwrap_or(true) {
                                self.pad_wheel_last = Some(now);
                                let _ = lane.send_test(&dest, "wheel", nx, ny, &(ticks * 120).to_string());
                            }
                        }
                    }
                    self.pad_prev_buttons = pad.buttons;
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                }
                None => {
                    self.pad_seen = None;
                    self.pad_prev_buttons = 0;
                }
            }
        }

        ui.columns(2, |cols| {
            // Consent on this computer
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.cursor.control_this"), Some("Whether the connected computer may move the mouse, click, scroll, press keys and type text here."));
                ui.add_space(4.0);
                let mut allow = self.data.settings.allow_remote_control;
                if theme::toggle(ui, &p, &mut allow, true) {
                    self.data.settings.allow_remote_control = allow;
                    self.net.set_allow_remote_control(allow);
                    self.data.push_activity("screen", if allow { "Remote control allowed" } else { "Remote control turned off" });
                    self.save();
                }
                ui.label(RichText::new(if self.data.settings.allow_remote_control { format!("{} — the connected computer can control mouse and keyboard here.", tr("ui.cursor.allowed")) } else { format!("{} — input from the connected computer is ignored.", tr("ui.cursor.blocked")) }).size(12.5).color(if self.data.settings.allow_remote_control { p.warn } else { p.muted }));
                ui.add_space(4.0);
                ui.label(RichText::new("Keys: typed text, Enter, Esc, Tab, arrows, Ctrl+A/C/V, Alt+Tab, F-keys. Incoming input is routed over the TLS peer session.").size(11.5).color(p.faint));
            });
            // Control the other computer
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.cursor.control_other"), Some("Send clicks, pointer moves, wheel, keys and typed text to the routed input computer."));
                ui.add_space(4.0);
                let mut ctl = self.remote_control;
                if theme::toggle(ui, &p, &mut ctl, true) {
                    self.remote_control = ctl;
                }
                ui.label(RichText::new(if self.remote_control { "Control remote is on — use the Screen page preview, touchpad-style clicks and key buttons." } else { "Off — turn on to interact with the remote preview on the Screen page." }).size(12.5).color(if self.remote_control { p.accent } else { p.muted }));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.cursor.open_screen"), false, false).clicked() { self.page = Page::Screen; }
                    if theme::button(ui, &p, tr("ui.cursor.open_routing"), false, false).clicked() { self.page = Page::Mesh; }
                    if !actives.is_empty() {
                        ui.label(RichText::new(format!("{} active link(s)", actives.len())).size(11.5).color(p.faint));
                    }
                });
                ui.label(RichText::new("Per-channel routing (files, terminal, input, Drive) is on the Mesh page. Drag gestures and full multi-device cursor sharing remain planned.").size(11.5).color(p.faint));
            });
        });
    }
}
