// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Camera & Controller page: list cameras attached to this computer, open the Windows Camera app, and show what the bridge still needs.
use crate::app::TwinDeskApp;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};
use std::process::Command;

/// Keep only plausible camera names from `Get-PnpDevice` output (one friendly name per line).
pub(crate) fn parse_camera_list(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('[') || t.to_lowercase().starts_with("get-pnpdevice") || t.contains("CategoryInfo") || t.contains("FullyQualifiedErrorId") || t.starts_with('+') || t.starts_with("At line") {
            continue;
        }
        let name = t.to_string();
        if !out.iter().any(|x| x.eq_ignore_ascii_case(&name)) {
            out.push(name);
        }
    }
    out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    out
}

pub(crate) fn list_cameras() -> Vec<String> {
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", "Get-PnpDevice -Class Camera -Status OK | Select-Object -ExpandProperty FriendlyName"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    match cmd.output() {
        Ok(o) => parse_camera_list(&String::from_utf8_lossy(&o.stdout)),
        Err(_) => Vec::new(),
    }
}

/// Start the built-in Windows Camera app.
pub(crate) fn open_camera_app() -> Result<(), String> {
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", "start", "", "microsoft.windows.camera:"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

impl TwinDeskApp {
    pub(crate) fn page_camera(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        if !self.camera_loaded {
            self.camera_loaded = true;
            self.camera_list = list_cameras();
        }
        let mut rescan = false;
        let mut open_app = false;
        let mut go_cursor = false;

        // Electron Camera & Controller: a pill tab bar with Camera and Controller.
        let tabs = [("camera", "Camera"), ("controller", "Controller")];
        let cur = tabs[self.camera_tab.min(1)].0;
        if let Some(v) = theme::segmented(ui, &p, &tabs, cur) {
            self.camera_tab = tabs.iter().position(|(k, _)| *k == v).unwrap_or(0);
        }
        ui.add_space(16.0);

        if self.camera_tab == 0 {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(theme::strong(tr("ui.camera.list_title"), 14.0, p.text));
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if theme::button(ui, &p, tr("ui.phone.refresh"), false, false).clicked() { rescan = true; }
                        theme::badge(ui, &p, &tr("ui.camera.found").replace("{}", &self.camera_list.len().to_string()), if self.camera_list.is_empty() { p.faint } else { p.good });
                    });
                });
                ui.add_space(6.0);
                if self.camera_list.is_empty() {
                    ui.add(egui::Label::new(RichText::new(tr("ui.camera.none")).size(13.0).color(p.muted)).wrap());
                }
                for cam in &self.camera_list {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("▪").size(12.0).color(p.accent));
                        ui.add(egui::Label::new(RichText::new(cam.clone()).size(12.5).color(p.text)).truncate());
                    });
                    ui.add_space(2.0);
                }
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.camera.open_btn"), true, false).clicked() { open_app = true; }
                    ui.label(RichText::new(tr("ui.camera.subtitle")).size(12.0).color(p.muted));
                });
                if let Some((ok, msg)) = &self.camera_msg {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                }
            });
            ui.add_space(16.0);
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
                for key in ["ui.camera.notyet_1", "ui.camera.notyet_2", "ui.camera.notyet_3"] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("○").size(12.0).color(p.faint));
                        ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                    });
                    ui.add_space(1.0);
                }
            });
        } else {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, "Controller", Some("Share a controller with the other computer — it shows up there as a gamepad."));
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new("Gamepad forwarding runs over the tdv2 UDP lane. Choose the target computer and turn Controller sharing on in Cursor & Input.").size(13.0).color(p.muted)).wrap());
                ui.add_space(10.0);
                if theme::button(ui, &p, "Open Cursor & Input", true, false).clicked() { go_cursor = true; }
            });
        }

        if rescan {
            self.camera_list = list_cameras();
            self.toast(format!("{} camera(s)", self.camera_list.len()));
        }
        if open_app {
            match open_camera_app() {
                Ok(_) => {
                    self.camera_msg = Some((true, tr("ui.camera.open_btn").to_string()));
                    self.data.push_activity_key("general", "ui.act.camera_app", &[]);
                }
                Err(_) => self.camera_msg = Some((false, tr("ui.camera.open_fail").to_string())),
            }
        }
        if go_cursor {
            self.page = crate::pages::Page::Cursor;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_list_filters_noise_and_dedupes() {
        let text = "Integrated Webcam\r\nUSB Camera\r\n\r\nGet-PnpDevice : error\r\n+ CategoryInfo : NotSpecified\r\nintegrated webcam\r\nLogitech BRIO\r\n";
        let cams = parse_camera_list(text);
        assert_eq!(cams, vec!["Integrated Webcam".to_string(), "Logitech BRIO".to_string(), "USB Camera".to_string()]);
        assert!(parse_camera_list("").is_empty());
    }
}
