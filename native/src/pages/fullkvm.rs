// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Login & UAC page: show the current rights, lock this computer and restart elevated; remote login/UAC is not ported.
use crate::app::TwinDeskApp;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};
use std::process::Command;

/// True when `whoami /groups` shows a High or System integrity level.
pub(crate) fn elevated_from_groups(text: &str) -> bool {
    text.contains("S-1-16-12288") || text.contains("S-1-16-16384")
}

/// Detect whether this process runs elevated by asking Windows for its token groups.
pub(crate) fn is_elevated() -> bool {
    let mut cmd = Command::new("whoami");
    cmd.args(["/groups"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    match cmd.output() {
        Ok(o) => elevated_from_groups(&String::from_utf8_lossy(&o.stdout)),
        Err(_) => false,
    }
}

impl TwinDeskApp {
    pub(crate) fn page_fullkvm(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        if self.kvm_elevated.is_none() {
            self.kvm_elevated = Some(is_elevated());
        }
        let elevated = self.kvm_elevated.unwrap_or(false);
        let mut lock = false;
        let mut elevate = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.kvm.title"), Some(tr("ui.kvm.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.kvm.badge"), if elevated { p.good } else { p.faint });
                });
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.kvm.state_title"), None);
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, if elevated { tr("ui.kvm.elevated") } else { tr("ui.kvm.standard") }, if elevated { p.good } else { p.warn });
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.mm.lock"), false, false).clicked() { lock = true; }
                if theme::button(ui, &p, tr("ui.kvm.elevate_btn"), !elevated, false).clicked() { elevate = true; }
            });
            ui.add_space(3.0);
            ui.add(egui::Label::new(RichText::new(tr("ui.kvm.elevate_hint")).size(11.5).color(p.faint)).wrap());
            if let Some((ok, msg)) = &self.kvm_msg {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
            for key in ["ui.kvm.notyet_1", "ui.kvm.notyet_2", "ui.kvm.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if lock {
            match platform::run_power_action("lock") {
                Ok(_) => {
                    self.kvm_msg = Some((true, tr("ui.mm.lock").to_string()));
                    self.data.push_activity_key("security", "ui.act.pc_locked", &[]);
                    self.save();
                }
                Err(e) => self.kvm_msg = Some((false, e)),
            }
        }
        if elevate {
            match platform::relaunch_elevated() {
                Ok(_) => {
                    self.kvm_msg = Some((true, tr("ui.kvm.elevated_ok").to_string()));
                    self.data.push_activity_key("security", "ui.act.elevated_started", &[]);
                    self.save();
                }
                Err(_) => self.kvm_msg = Some((false, tr("ui.kvm.elevate_fail").to_string())),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrity_levels_are_recognised() {
        assert!(elevated_from_groups("Mandatory Label\\High Mandatory Level  Label  S-1-16-12288"));
        assert!(elevated_from_groups("Mandatory Label\\System Mandatory Level  Label  S-1-16-16384"));
        assert!(!elevated_from_groups("Mandatory Label\\Medium Mandatory Level  Label  S-1-16-8192"));
        assert!(!elevated_from_groups(""));
    }
}
