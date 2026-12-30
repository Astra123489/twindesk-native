// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Audio page: check this computer's speakers and show what sound sharing will cover.
use crate::app::TwinDeskApp;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};
use std::process::Command;

/// PowerShell command that plays a short two-note test tone on the default output device.
pub(crate) fn test_tone_script() -> &'static str {
    "[console]::beep(880,220); Start-Sleep -Milliseconds 90; [console]::beep(660,260)"
}

pub(crate) fn play_test_tone() -> Result<(), String> {
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", test_tone_script()]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

impl TwinDeskApp {
    pub(crate) fn page_audio(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let mut play = false;
        let mut share_changed = false;
        let mut recv_changed = false;

        // Electron Audio layout: two cards — this computer's sound on the other, and the other's here.
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.audio.share_title"), Some(tr("ui.audio.share_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.audio.badge"), p.accent);
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let mut share = self.data.settings.audio_share;
                if theme::toggle(ui, &p, &mut share, true) {
                    self.data.settings.audio_share = share;
                    self.audio_share.store(share, std::sync::atomic::Ordering::Relaxed);
                    if !share { self.audio_share_err = None; }
                    share_changed = true;
                }
                ui.label(RichText::new(tr("ui.audio.share_toggle")).size(13.0).color(p.text)).on_hover_text(tr("ui.audio.share_hint"));
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut mic = self.data.settings.audio_share_mic;
                if theme::toggle(ui, &p, &mut mic, true) {
                    self.data.settings.audio_share_mic = mic;
                    self.audio_share_mic.store(mic, std::sync::atomic::Ordering::Relaxed);
                    share_changed = true;
                }
                ui.label(RichText::new(tr("ui.audio.mic_toggle")).size(13.0).color(p.text)).on_hover_text(tr("ui.audio.mic_hint"));
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.audio.test_btn"), false, false).clicked() { play = true; }
                ui.label(RichText::new(tr("ui.audio.test_hint")).size(12.0).color(p.muted));
            });
            if let Some((ok, msg)) = &self.audio_msg {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
            ui.add_space(6.0);
            let sent = self.audio_sent.load(std::sync::atomic::Ordering::Relaxed);
            let line = if self.data.settings.audio_share {
                tr("ui.audio.share_status").replacen("{}", &sent.to_string(), 1).replacen("{}", &self.audio_recv_packets.to_string(), 1)
            } else {
                tr("ui.audio.share_off").to_string()
            };
            ui.label(RichText::new(line).size(12.0).color(p.muted));
            let err = self.audio_share_err.clone();
            if let Some(e) = err {
                ui.add(egui::Label::new(RichText::new(tr("ui.audio.share_err").replacen("{}", &e, 1)).size(11.5).color(p.bad)).wrap());
            }
        });
        ui.add_space(16.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.audio.recv_toggle"), Some(tr("ui.audio.recv_hint")));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let mut recv = self.data.settings.audio_receive;
                if theme::toggle(ui, &p, &mut recv, true) {
                    self.data.settings.audio_receive = recv;
                    if !recv { self.audio_player = None; }
                    recv_changed = true;
                }
                ui.label(RichText::new(tr("ui.audio.recv_toggle")).size(13.0).color(p.text));
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let mut muted = self.data.settings.audio_muted;
                if theme::toggle(ui, &p, &mut muted, true) {
                    self.data.settings.audio_muted = muted;
                    self.sync_audio_gain();
                    recv_changed = true;
                }
                ui.label(RichText::new(tr("ui.audio.mute_toggle")).size(13.0).color(p.text));
                ui.add_space(8.0);
                let mut vol = self.data.settings.audio_volume.min(100);
                ui.spacing_mut().slider_width = 160.0;
                let slider = ui.add(egui::Slider::new(&mut vol, 0..=100).suffix("%"));
                if slider.changed() {
                    self.data.settings.audio_volume = vol;
                    self.sync_audio_gain();
                    recv_changed = true;
                }
                ui.label(RichText::new(tr("ui.audio.volume_label")).size(12.5).color(p.muted));
            });
            {
                let mut peers: Vec<String> = self.audio_peers_heard.clone();
                for k in self.data.settings.audio_peer_volumes.keys() {
                    if !peers.iter().any(|p| p == k) {
                        peers.push(k.clone());
                    }
                }
                if !peers.is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(tr("ui.audio.peer_title")).size(12.0).color(p.text).strong());
                    ui.label(RichText::new(tr("ui.audio.peer_hint")).size(11.0).color(p.faint));
                    for name in peers.iter().take(12) {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(name.clone()).size(12.0).color(p.muted));
                            let mut v = self.data.settings.audio_peer_volumes.get(name).copied().unwrap_or(100).min(100);
                            ui.spacing_mut().slider_width = 140.0;
                            if ui.add(egui::Slider::new(&mut v, 0..=100).suffix("%")).changed() {
                                self.data.settings.audio_peer_volumes.insert(name.clone(), v);
                                recv_changed = true;
                            }
                        });
                    }
                }
            }
            ui.add_space(6.0);
            let recv = self.audio_recv_packets;
            let line = if self.data.settings.audio_receive {
                tr("ui.audio.share_status").replacen("{}", &self.audio_sent.load(std::sync::atomic::Ordering::Relaxed).to_string(), 1).replacen("{}", &recv.to_string(), 1)
            } else {
                tr("ui.audio.share_off").to_string()
            };
            ui.label(RichText::new(line).size(12.0).color(p.muted));
            let err = self.audio_player.as_ref().and_then(|pl| pl.last_error());
            if let Some(e) = err {
                ui.add(egui::Label::new(RichText::new(tr("ui.audio.share_err").replacen("{}", &e, 1)).size(11.5).color(p.bad)).wrap());
            }
        });
        if share_changed || recv_changed {
            self.data.push_activity_key("general", if share_changed { if self.data.settings.audio_share { "ui.act.sound_share_on" } else { "ui.act.sound_share_off" } } else if self.data.settings.audio_receive { "ui.act.sound_recv_on" } else { "ui.act.sound_recv_off" }, &[]);
            self.save();
        }
        ui.add_space(16.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
            for key in ["ui.audio.notyet_1", "ui.audio.notyet_2", "ui.audio.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if play {
            match play_test_tone() {
                Ok(_) => {
                    self.audio_msg = Some((true, tr("ui.audio.testing").to_string()));
                    self.data.push_activity_key("general", "ui.act.test_tone", &[]);
                }
                Err(_) => self.audio_msg = Some((false, tr("ui.audio.test_fail").to_string())),
            }
        }
    }
}