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

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.audio.title"), Some(tr("ui.audio.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.audio.badge"), p.accent);
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.audio.test_title"), Some(tr("ui.audio.test_hint")));
            ui.add_space(6.0);
            if theme::button(ui, &p, tr("ui.audio.test_btn"), true, false).clicked() { play = true; }
            if let Some((ok, msg)) = &self.audio_msg {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
        });
        ui.add_space(12.0);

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
                    self.data.push_activity("general", "Played a test tone on this computer");
                }
                Err(_) => self.audio_msg = Some((false, tr("ui.audio.test_fail").to_string())),
            }
        }
    }
}
