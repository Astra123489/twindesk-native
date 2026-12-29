// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Phone Apps page: list phone packages over ADB, launch / stop / uninstall them, open a scrcpy window.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};

impl TwinDeskApp {
    pub(crate) fn page_phone_apps(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let mut list_apps = false;
        let mut launch: Option<String> = None;
        let mut stop: Option<String> = None;
        let mut uninstall: Option<String> = None;
        let mut open_window = false;
        let mut goto_phone = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.phone.apps_title"), Some(tr("ui.papps.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.papps.badge"), if ready { p.good } else { p.faint });
                    if ready && theme::button(ui, &p, tr("ui.papps.open_window"), false, false).on_hover_text(tr("ui.phone.mirror_scrcpy_hint")).clicked() { open_window = true; }
                });
            });
        });
        ui.add_space(12.0);

        if selected.is_none() {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.pfiles.no_device")).size(13.0).color(p.muted));
                if theme::button(ui, &p, tr("ui.pfiles.go_phone"), true, false).clicked() { goto_phone = true; }
            });
        } else {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.phone.list_apps"), true, false).clicked() { list_apps = true; }
                    ui.add(egui::TextEdit::singleline(&mut self.papps_query).hint_text(tr("ui.papps.search_hint")).desired_width(200.0).margin(egui::Margin::symmetric(8, 6)));
                    theme::badge(ui, &p, &tr("ui.papps.count").replace("{}", &self.papps_list.len().to_string()), p.faint);
                });
                if let Some((ok, msg)) = &self.papps_msg {
                    ui.add_space(3.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                }
                ui.add_space(6.0);
                if self.papps_list.is_empty() {
                    ui.label(RichText::new(tr("ui.phone.apps_empty")).size(13.0).color(p.muted));
                }
                let q = self.papps_query.trim().to_lowercase();
                for pkg in &self.papps_list {
                    if !q.is_empty() && !pkg.to_lowercase().contains(&q) { continue; }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("▪").size(12.0).color(p.faint));
                        ui.add(egui::Label::new(RichText::new(pkg.clone()).size(12.5).color(p.text).monospace()).truncate());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if self.papps_confirm_uninstall.as_deref() == Some(pkg.as_str()) {
                                if theme::small_button(ui, &p, tr("ui.phone.confirm_uninstall")).clicked() { uninstall = Some(pkg.clone()); }
                                if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() { self.papps_confirm_uninstall = None; }
                            } else {
                                if theme::small_button(ui, &p, tr("ui.files.open")).on_hover_text(tr("ui.phone.apps_hint")).clicked() { launch = Some(pkg.clone()); }
                                if theme::small_button(ui, &p, tr("ui.phone.stop")).on_hover_text(tr("ui.phone.stop_hint")).clicked() { stop = Some(pkg.clone()); }
                                if theme::small_button(ui, &p, tr("ui.phone.uninstall")).on_hover_text(tr("ui.phone.uninstall_hint")).clicked() { self.papps_confirm_uninstall = Some(pkg.clone()); }
                            }
                        });
                    });
                }
            });
        }

        if goto_phone { self.page = Page::Phone; }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if list_apps {
                match adb::list_apps(pb, serial) {
                    Ok(list) => { let n = list.len(); self.papps_list = list; self.papps_msg = Some((true, tr("ui.papps.count").replace("{}", &n.to_string()))); }
                    Err(e) => { self.papps_msg = Some((false, e)); }
                }
            }
            if let Some(pkg) = launch {
                match adb::launch_app(pb, serial, &pkg) {
                    Ok(_) => { self.papps_msg = Some((true, tr("ui.papps.launched").replace("{}", &pkg))); self.data.push_activity("phone", format!("Launched {pkg} on the phone")); self.save(); }
                    Err(e) => self.papps_msg = Some((false, e)),
                }
            }
            if let Some(pkg) = stop {
                match adb::force_stop(pb, serial, &pkg) {
                    Ok(_) => { self.papps_msg = Some((true, tr("ui.papps.stopped").replace("{}", &pkg))); self.data.push_activity("phone", format!("Force-stopped {pkg} on the phone")); self.save(); }
                    Err(e) => self.papps_msg = Some((false, e)),
                }
            }
            if let Some(pkg) = uninstall {
                self.papps_confirm_uninstall = None;
                match adb::uninstall_app(pb, serial, &pkg) {
                    Ok(_) => {
                        self.papps_list.retain(|x| x != &pkg);
                        self.papps_msg = Some((true, tr("ui.papps.uninstalled").replace("{}", &pkg)));
                        self.data.push_activity("phone", format!("Uninstalled {pkg} from the phone"));
                        self.save();
                    }
                    Err(e) => self.papps_msg = Some((false, e)),
                }
            }
            if open_window {
                match crate::services::scrcpy::launch(serial) {
                    Ok(exe) => {
                        self.papps_msg = Some((true, tr("ui.st.scrcpy_window").replacen("{}", &exe.display().to_string(), 1)));
                        self.data.push_activity("phone", format!("Launched scrcpy window for {serial}"));
                        self.save();
                    }
                    Err(_) => self.papps_msg = Some((false, tr("ui.papps.scrcpy_missing").to_string())),
                }
            }
        }
    }
}
