// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::Settings;
use crate::store;
use crate::theme;
use eframe::egui::{self, Align, Color32, Layout, Margin, RichText, Stroke, Ui, Vec2};

impl TwinDeskApp {
    pub(crate) fn page_settings(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let mut changed_theme = false;
        let mut save = false;
        let mut autostart_change: Option<bool> = None;
        let mut reset = false;
        let mut change_received = false;
        let mut open_received = false;
        let mut open_data = false;
        let mut export_settings = false;
        let mut import_settings = false;
        let mut check_update = false;
        let mut open_update_url: Option<String> = None;
        let mut download_update: Option<(String, String, String)> = None;
        let mut open_update_folder: Option<String> = None;
        let mut ask_install = false;
        let mut cancel_install = false;
        let mut do_install = false;
        let mut maint: Option<&'static str> = None;
        let mut set_pin = false;
        let mut change_pin = false;
        let mut remove_pin = false;
        let mut lock_now = false;

        // Electron-style General page: in-page section nav on the left (206 px) and the open section
        // on the right (max 640 px). Only the chosen card is drawn; action handling below stays shared.
        let sec_items = [
            (0, tr("ui.settings.appearance")),
            (1, tr("ui.settings.behaviour")),
            (2, tr("ui.settings.network")),
            (3, tr("ui.settings.language")),
            (4, tr("ui.settings.folders")),
            (5, tr("ui.settings.updates")),
            (6, tr("ui.settings.maintenance")),
            (7, tr("ui.settings.lock_title")),
        ];
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            ui.allocate_ui_with_layout(Vec2::new(206.0, 620.0), Layout::top_down(Align::LEFT), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (id, label) in &sec_items {
                    if theme::section_link(ui, &p, label, self.settings_section == *id).clicked() {
                        self.settings_section = *id;
                    }
                }
            });
            ui.vertical(|ui| {
                ui.set_width(ui.available_width().min(640.0));

        if self.settings_section == 6 {
        // Maintenance
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.maintenance"), Some(tr("ui.settings.maintenance_sub")));
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.settings.clear_activity"), false, false).clicked() { maint = Some("activity"); }
                if theme::button(ui, &p, tr("ui.settings.clear_transfers"), false, false).clicked() { maint = Some("transfers"); }
                if theme::button(ui, &p, tr("ui.settings.clear_drop"), false, false).clicked() { maint = Some("drop"); }
                if theme::button(ui, &p, tr("ui.settings.clear_notifs"), false, false).clicked() { maint = Some("notifications"); }
                if theme::button(ui, &p, tr("ui.settings.clear_clipboard"), false, true).clicked() { maint = Some("clipboard"); }
                if theme::button(ui, &p, tr("ui.settings.reset_home"), false, false).clicked() { maint = Some("home"); }
                if theme::button(ui, &p, tr("ui.settings.reset_routes"), false, false).clicked() { maint = Some("routes"); }
                if theme::button(ui, &p, tr("ui.settings.copy_summary"), false, false).clicked() { maint = Some("summary"); }
                if theme::button(ui, &p, tr("ui.settings.backup_btn"), false, false).on_hover_text(tr("ui.settings.backup_hint")).clicked() { maint = Some("backup"); }
                if theme::button(ui, &p, tr("ui.settings.restore_btn"), false, true).on_hover_text(tr("ui.settings.restore_hint")).clicked() { maint = Some("restore"); }
                if theme::button(ui, &p, tr("ui.settings.elevate_btn"), false, false).on_hover_text(tr("ui.settings.elevate_hint")).clicked() { maint = Some("elevate"); }
                let menu_on = crate::services::shell_integration::is_explorer_menu_installed();
                let menu_label = if menu_on { crate::services::i18n_ui::tr(&ui_lang, "ui.settings.explorer_remove") } else { crate::services::i18n_ui::tr(&ui_lang, "ui.settings.explorer_install") };
                if theme::button(ui, &p, menu_label, false, false).on_hover_text(crate::services::i18n_ui::tr(&ui_lang, "ui.settings.explorer_hint")).clicked() { maint = Some("explorer"); }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(format!("Profile '{}' · {} clipboard · {} notifications · {} activity · {} transfers · {} Drop · {} plugins", self.paths.profile, self.data.clipboard.len(), self.data.notifications.len(), self.data.activity.len(), self.data.transfers.len(), self.data.drop_messages.len(), self.plugins.len())).size(11.5).color(p.faint));
        });
        ui.add_space(16.0);
        }

        if self.settings_section == 7 {
        // App lock (PIN)
        let has_pin = crate::services::applock::has_pin(&self.data.settings.lock_pin_hash);
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.settings.lock_title"), Some(tr("ui.settings.lock_sub")));
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, if has_pin { tr("ui.settings.badge_pin_set") } else { tr("ui.settings.badge_no_pin") }, if has_pin { p.good } else { p.faint });
                if has_pin {
                    theme::badge(ui, &p, if self.data.settings.lock_on_start { "LOCKS ON START" } else { "NO LOCK ON START" }, if self.data.settings.lock_on_start { p.accent } else { p.faint });
                    let auto_txt = if self.data.settings.lock_auto_minutes > 0 { format!("AUTO-LOCK {} MIN", self.data.settings.lock_auto_minutes) } else { "NO AUTO-LOCK".to_string() };
                    theme::badge(ui, &p, &auto_txt, if self.data.settings.lock_auto_minutes > 0 { p.accent } else { p.faint });
                }
            });
            ui.add_space(6.0);
            if !has_pin {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("ui.settings.lock_new")).size(12.5).color(p.muted));
                    ui.add(egui::TextEdit::singleline(&mut self.lock_new).password(true).hint_text(tr("ui.settings.pin_hint")).desired_width(110.0).margin(Margin::symmetric(8, 6)));
                    ui.label(RichText::new(tr("ui.settings.confirm")).size(12.5).color(p.muted));
                    ui.add(egui::TextEdit::singleline(&mut self.lock_new2).password(true).hint_text(tr("ui.settings.lock_repeat")).desired_width(110.0).margin(Margin::symmetric(8, 6)));
                    if theme::button(ui, &p, tr("ui.settings.set_pin"), true, false).clicked() { set_pin = true; }
                });
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(tr("ui.settings.lock_current")).size(12.5).color(p.muted));
                    ui.add(egui::TextEdit::singleline(&mut self.lock_cur).password(true).desired_width(100.0).margin(Margin::symmetric(8, 6)));
                    ui.label(RichText::new(tr("ui.settings.new_pin")).size(12.5).color(p.muted));
                    ui.add(egui::TextEdit::singleline(&mut self.lock_new).password(true).desired_width(100.0).margin(Margin::symmetric(8, 6)));
                    ui.label(RichText::new(tr("ui.settings.confirm")).size(12.5).color(p.muted));
                    ui.add(egui::TextEdit::singleline(&mut self.lock_new2).password(true).desired_width(100.0).margin(Margin::symmetric(8, 6)));
                    if theme::button(ui, &p, tr("ui.settings.change_pin"), false, false).clicked() { change_pin = true; }
                    if theme::button(ui, &p, tr("ui.settings.remove_pin"), false, true).clicked() { remove_pin = true; }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let mut los = self.data.settings.lock_on_start;
                    if theme::toggle(ui, &p, &mut los, true) {
                        self.data.settings.lock_on_start = los;
                        self.data.push_activity_key("security", if los { "ui.act.lock_start_on" } else { "ui.act.lock_start_off" }, &[]);
                        self.save();
                    }
                    ui.label(RichText::new(tr("ui.settings.lock_start")).size(12.5).color(p.text));
                    ui.add_space(10.0);
                    ui.label(RichText::new(tr("ui.settings.lock_auto")).size(12.5).color(p.muted));
                    let mut m = self.data.settings.lock_auto_minutes;
                    if ui.add(egui::DragValue::new(&mut m).range(0..=240).speed(1).suffix(" min")).changed() {
                        self.data.settings.lock_auto_minutes = m;
                        self.save();
                    }
                    ui.label(RichText::new(tr("ui.settings.lock_auto_hint")).size(11.5).color(p.faint));
                    ui.add_space(10.0);
                    if theme::button(ui, &p, tr("ui.settings.lock_now"), false, false).on_hover_text(tr("ui.settings.lock_now_hint")).clicked() { lock_now = true; }
                });
            }
            if let Some((ok, msg)) = &self.lock_msg {
                ui.add_space(4.0);
                ui.label(RichText::new(msg.clone()).size(12.0).color(if *ok { p.good } else { p.bad }));
            }
        });
        if set_pin || change_pin {
            let new = self.lock_new.trim().to_string();
            let confirm = self.lock_new2.trim().to_string();
            let mut result: Result<(), String> = Ok(());
            if change_pin && !crate::services::applock::verify_pin(&self.data.settings.lock_pin_hash, &self.lock_cur) {
                result = Err(tr("ui.settings.lock_wrong").into());
            } else if new != confirm {
                result = Err("The two PIN entries do not match".into());
            } else {
                match crate::services::applock::set_pin(&new) {
                    Ok(hash) => {
                        self.data.settings.lock_pin_hash = hash;
                        self.data.push_activity_key("security", if change_pin { "ui.act.pin_changed" } else { "ui.act.pin_set" }, &[]);
                        self.save();
                    }
                    Err(e) => result = Err(e),
                }
            }
            match result {
                Ok(()) => {
                    self.lock_cur.clear();
                    self.lock_new.clear();
                    self.lock_new2.clear();
                    self.lock_msg = Some((true, crate::services::i18n_ui::tr(&ui_lang, "ui.st.pin_saved").to_string()));
                    self.toast(crate::services::i18n_ui::tr(&ui_lang, "ui.st.t.pin_saved").to_string());
                }
                Err(e) => { self.lock_msg = Some((false, e)); }
            }
        }
        if remove_pin {
            if !crate::services::applock::verify_pin(&self.data.settings.lock_pin_hash, &self.lock_cur) {
                self.lock_msg = Some((false, crate::services::i18n_ui::tr(&ui_lang, "ui.st.pin_wrong").to_string()));
            } else {
                self.data.settings.lock_pin_hash.clear();
                self.data.settings.lock_auto_minutes = 0;
                self.lock_cur.clear();
                self.lock_new.clear();
                self.lock_new2.clear();
                self.data.push_activity_key("security", "ui.act.pin_removed", &[]);
                self.save();
                self.lock_msg = Some((true, crate::services::i18n_ui::tr(&ui_lang, "ui.st.pin_removed").to_string()));
                self.toast(crate::services::i18n_ui::tr(&ui_lang, "ui.st.t.pin_removed").to_string());
            }
        }
        if lock_now {
            let c = ui.ctx().clone();
            self.lock_now(&c);
        }
        ui.add_space(16.0);
        }

        if self.settings_section == 3 {
        // Language
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.language"), Some(tr("ui.settings.lang_sub")));
            ui.horizontal_wrapped(|ui| {
                let current = self.data.settings.language.clone();
                for (code, name) in crate::services::i18n::LANGS {
                    let selected = current == *code;
                    // Native names whose script font is not loaded yet fall back to the English name.
                    let latin_ok = matches!(*code, "en" | "de" | "es" | "fr" | "it" | "pt" | "nl" | "ru" | "tr" | "id" | "pl" | "sv" | "uk" | "vi") || selected;
                    let label = if latin_ok { *name } else { crate::services::i18n::english_name(code) };
                    if theme::pill_chip(ui, &p, label, selected).clicked() && !selected {
                        self.data.settings.language = (*code).to_string();
                        theme::install_fonts(ui.ctx(), code);
                        save = true;
                        ui.ctx().request_repaint();
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(format!("Current: {} ({}) · {} of 18 upstream languages started", crate::services::i18n::lang_name(&self.data.settings.language), self.data.settings.language, crate::services::i18n::LANGS.len())).size(11.5).color(p.faint));
            ui.label(RichText::new(format!("Translated in-page strings: {} keys × 18 languages ({})", crate::services::i18n_ui::key_count(), crate::services::i18n_ui::coverage())).size(11.5).color(p.faint));
        });
        ui.add_space(16.0);
        }

        if self.settings_section == 5 {
        // Updates
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.updates"), Some(tr("ui.settings.updates_sub")));
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.settings.upd_url")).size(12.5).color(p.muted));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.data.settings.update_url).hint_text("http://192.168.1.10:8000/latest.json  or  C:\\path\\latest.json").desired_width(430.0).margin(Margin::symmetric(10, 6)));
                if resp.changed() { save = true; }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.settings.upd_pubkey")).size(12.5).color(p.muted));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.data.settings.update_pubkey).hint_text(tr("ui.settings.upd_pubkey_hint")).desired_width(430.0).margin(Margin::symmetric(10, 6)));
                if resp.changed() { save = true; }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let mut auto = self.data.settings.update_auto_check;
                if theme::toggle(ui, &p, &mut auto, true) {
                    self.data.settings.update_auto_check = auto;
                    save = true;
                }
                ui.label(RichText::new(tr("ui.settings.upd_auto")).size(12.5).color(p.text));
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let can = !self.update_running && !self.data.settings.update_url.trim().is_empty();
                if theme::primary_enabled(ui, &p, if self.update_running { "Checking…" } else { "Check now" }, can, 96.0, 28.0).clicked() {
                    check_update = true;
                }
                match &self.update_check {
                    Some(Ok(c)) => {
                        if c.newer {
                            theme::badge(ui, &p, &format!("NEWER {} AVAILABLE", c.latest.to_uppercase()), p.good);
                        } else {
                            theme::badge(ui, &p, &format!("UP TO DATE · {}", c.latest.to_uppercase()), p.faint);
                        }
                        if c.signature_ok == Some(true) {
                            theme::badge(ui, &p, tr("ui.settings.badge_signed"), p.good);
                        } else if self.data.settings.update_pubkey.trim().is_empty() {
                            theme::badge(ui, &p, tr("ui.settings.badge_unsigned"), p.warn);
                        }
                    }
                    Some(Err(_)) => { theme::badge(ui, &p, tr("ui.settings.badge_check_failed"), p.bad); }
                    None => { theme::badge(ui, &p, tr("ui.settings.badge_not_checked"), p.faint); }
                }
            });
            if let Some(res) = &self.update_check {
                ui.add_space(4.0);
                match res {
                    Ok(c) => {
                        ui.label(RichText::new(crate::services::updater::summary(c)).size(12.5).color(if c.newer { p.good } else { p.text }));
                        if !c.published.is_empty() { ui.label(RichText::new(format!("Published {}", c.published)).size(11.5).color(p.faint)); }
                        if !c.notes.is_empty() { ui.add(egui::Label::new(RichText::new(c.notes.clone()).size(12.0).color(p.muted)).wrap()); }
                        if !c.url.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                if theme::button(ui, &p, tr("ui.settings.open_dl_page"), true, false).clicked() { open_update_url = Some(c.url.clone()); }
                                if c.newer {
                                    let can_dl = !self.update_downloading && !c.url.trim().starts_with("https://");
                                    if theme::primary_enabled(ui, &p, if self.update_downloading { tr("ui.settings.downloading") } else { tr("ui.settings.download_update") }, can_dl, 0.0, 28.0).on_disabled_hover_text("HTTPS downloads are not fetched in-app — use Open download page").clicked() {
                                        download_update = Some((c.url.clone(), c.sha256.clone(), c.latest.clone()));
                                    }
                                    ui.label(RichText::new(if c.sha256.is_empty() { tr("ui.settings.no_sha_warn") } else { tr("ui.settings.sha_will_check") }).size(11.0).color(if c.sha256.is_empty() { p.warn } else { p.good }));
                                }
                            });
                            ui.add(egui::Label::new(RichText::new(c.url.clone()).size(10.5).color(p.faint).monospace()).wrap());
                        }
                    }
                    Err(e) => { ui.add(egui::Label::new(RichText::new(e.clone()).size(12.0).color(p.bad)).wrap()); }
                }
            }
            if let Some(res) = &self.update_download {
                ui.add_space(4.0);
                match res {
                    Ok(r) => {
                        ui.horizontal_wrapped(|ui| {
                            theme::badge(ui, &p, if r.verified { tr("ui.settings.badge_dl_verified") } else { tr("ui.settings.badge_dl_unverified") }, if r.verified { p.good } else { p.warn });
                            ui.label(RichText::new(format!("{} ({})", r.path, crate::model::fmt_bytes(r.bytes))).size(11.5).color(p.muted));
                            if theme::button(ui, &p, tr("ui.api.open_folder"), false, false).clicked() { open_update_folder = Some(r.path.clone()); }
                        });
                        ui.add(egui::Label::new(RichText::new(format!("sha256 {}", r.sha256)).size(10.5).color(p.faint).monospace()).wrap());
                        ui.add_space(2.0);
                        if r.verified {
                            if self.confirm_install_update {
                                ui.horizontal_wrapped(|ui| {
                                    theme::badge(ui, &p, tr("ui.settings.badge_confirm_install"), p.warn);
                                    if theme::button(ui, &p, tr("ui.settings.install_now"), true, false).clicked() { do_install = true; }
                                    if theme::button(ui, &p, tr("ui.files.cancel"), false, false).clicked() { cancel_install = true; }
                                });
                                ui.label(RichText::new(tr("ui.settings.install_warn")).size(11.5).color(p.muted));
                            } else if theme::button(ui, &p, tr("ui.settings.install_restart"), false, false).clicked() {
                                ask_install = true;
                            }
                        } else {
                            ui.label(RichText::new(tr("ui.settings.install_need_sha")).size(11.5).color(p.warn));
                        }
                    }
                    Err(e) => { ui.add(egui::Label::new(RichText::new(tr("ui.settings.dl_failed").replacen("{}", &format!("{e}"), 1)).size(12.0).color(p.bad)).wrap()); }
                }
            }
            ui.label(RichText::new(tr("ui.settings.version_manifest").replacen("{}", crate::app::VERSION, 1)).size(11.5).color(p.faint));
        });
        ui.add_space(16.0);
        }

        if self.settings_section == 0 {
        // Appearance
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.appearance"), Some(tr("ui.settings.appearance_sub")));
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.settings.theme")).size(13.0).color(p.muted));
                ui.add_space(8.0);
                if let Some(value) = theme::segmented(ui, &p, &[("dark", "Dark"), ("light", "Light")], &self.data.settings.theme) {
                    self.data.settings.theme = value;
                    changed_theme = true;
                    save = true;
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr("ui.settings.ui_scale")).size(13.0).color(p.muted));
                ui.add_space(8.0);
                let cur_scale = format!("{}", (self.data.settings.ui_scale * 100.0).round() as u32);
                if let Some(value) = theme::segmented(ui, &p, &[("90", "90%"), ("100", "100%"), ("110", "110%"), ("125", "125%"), ("150", "150%")], &cur_scale) {
                    if let Ok(pct) = value.parse::<u32>() {
                        let scale = pct as f32 / 100.0;
                        self.data.settings.ui_scale = scale;
                        ui.ctx().set_zoom_factor(scale);
                        save = true;
                    }
                }
            });
            ui.add(egui::Label::new(RichText::new(tr("ui.settings.applies_immediately")).size(11.5).color(p.faint)).wrap());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let mut large = self.data.settings.large_targets;
                if theme::toggle(ui, &p, &mut large, true) {
                    self.data.settings.large_targets = large;
                    changed_theme = true;
                    save = true;
                }
                ui.label(RichText::new(tr("ui.settings.larger_controls")).size(12.5).color(p.text));
            });
            ui.add(egui::Label::new(RichText::new(tr("ui.settings.focus_hint")).size(11.5).color(p.faint)).wrap());
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.settings.accent")).size(13.0).color(p.muted));
                ui.add_space(8.0);
                for (value, label) in theme::accent_names() {
                    let col = theme::accent_tone(theme::accent_color(value), 0.72, 0.16, 1.0);
                    let selected = self.data.settings.accent == *value;
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                    let resp = resp.on_hover_text(*label).on_hover_cursor(egui::CursorIcon::PointingHand);
                    ui.painter().circle_filled(rect.center(), 10.0, col);
                    if selected {
                        ui.painter().circle_stroke(rect.center(), 12.0, Stroke::new(2.0, p.text));
                    } else if resp.hovered() {
                        ui.painter().circle_stroke(rect.center(), 12.0, Stroke::new(1.5, p.muted));
                    }
                    if resp.clicked() && !selected {
                        self.data.settings.accent = (*value).into();
                        changed_theme = true;
                        save = true;
                    }
                }
            });
        });
        ui.add_space(16.0);
        }

        if self.settings_section == 1 {
        // General behaviour
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.behaviour"), None);
            ui.horizontal(|ui| {
                let mut v = self.data.settings.start_with_windows;
                if theme::toggle(ui, &p, &mut v, true) {
                    autostart_change = Some(v);
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("ui.settings.start_with_windows")).size(13.5).color(p.text));
                    ui.label(RichText::new(tr("ui.settings.start_with_windows_hint")).size(12.0).color(p.muted));
                });
            });
            ui.horizontal(|ui| {
                let mut v = self.data.settings.minimize_on_close;
                if theme::toggle(ui, &p, &mut v, self.has_tray()) {
                    self.data.settings.minimize_on_close = v;
                    save = true;
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("ui.settings.close_to_tray")).size(13.5).color(if self.has_tray() { p.text } else { p.faint }));
                    ui.label(RichText::new(if self.has_tray() { "The window hides; clipboard sync, discovery and connected peers keep running. Use the tray menu to quit." } else { "Tray icon is unavailable in this session, so closing quits." }).size(12.0).color(p.muted));
                });
            });
            ui.horizontal(|ui| {
                let mut v = self.data.settings.discovery_enabled;
                if theme::toggle(ui, &p, &mut v, true) {
                    self.data.settings.discovery_enabled = v;
                    self.net.set_discovery(v);
                    save = true;
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("ui.settings.lan_discovery")).size(13.5).color(p.text));
                    ui.label(RichText::new(tr("ui.settings.lan_discovery_hint")).size(12.0).color(p.muted));
                });
            });
            ui.horizontal(|ui| {
                let mut v = self.data.settings.clipboard_sync;
                if theme::toggle(ui, &p, &mut v, true) {
                    self.data.settings.clipboard_sync = v;
                    save = true;
                }
                ui.label(RichText::new(tr("ui.settings.clipboard_sync")).size(13.5).color(p.text));
            });
            ui.horizontal(|ui| {
                let mut v = self.data.settings.clipboard_auto_apply;
                if theme::toggle(ui, &p, &mut v, true) {
                    self.data.settings.clipboard_auto_apply = v;
                    save = true;
                }
                ui.label(RichText::new(tr("ui.settings.clipboard_apply")).size(13.5).color(p.text));
            });
            ui.horizontal(|ui| {
                let mut v = self.data.settings.notifications_enabled;
                if theme::toggle(ui, &p, &mut v, true) {
                    self.data.settings.notifications_enabled = v;
                    save = true;
                }
                ui.label(RichText::new(tr("ui.settings.inapp_notifs")).size(13.5).color(p.text));
            });
            ui.horizontal(|ui| {
                let mut v = self.data.settings.os_toasts;
                if theme::toggle(ui, &p, &mut v, true) {
                    self.data.settings.os_toasts = v;
                    save = true;
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(tr("ui.settings.toast_notifs")).size(13.5).color(p.text));
                    ui.label(RichText::new(tr("ui.settings.toast_hint")).size(12.0).color(p.muted));
                });
            });
        });
        ui.add_space(16.0);
        }

        if self.settings_section == 2 {
        // Network
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.network"), Some(tr("ui.settings.network_sub")));
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.settings.tcp_port")).size(13.0).color(p.muted));
                let mut tcp = self.data.settings.tcp_port as u32;
                if ui.add(egui::DragValue::new(&mut tcp).range(1024..=65535).speed(1)).changed() {
                    self.data.settings.tcp_port = tcp as u16;
                    save = true;
                }
                ui.label(RichText::new(tr("ui.settings.listening_on").replacen("{}", &self.net.own_port().to_string(), 1)).size(11.5).color(p.faint));
                ui.add_space(16.0);
                ui.label(RichText::new(tr("ui.settings.udp_port")).size(13.0).color(p.muted));
                let mut udp = self.data.settings.udp_port as u32;
                if ui.add(egui::DragValue::new(&mut udp).range(1024..=65535).speed(1)).changed() {
                    self.data.settings.udp_port = udp as u16;
                    save = true;
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.settings.computer_name")).size(13.0).color(p.muted));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.data.settings.device_name).desired_width(260.0).margin(Margin::symmetric(10, 6)));
                if resp.changed() {
                    save = true;
                }
                ui.label(RichText::new(tr("ui.settings.computer_name_hint")).size(11.5).color(p.faint));
            });
        });
        ui.add_space(16.0);
        }

        if self.settings_section == 4 {
        // Folders & data
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.folders"), None);
            let dir = self.paths.received_dir(&self.data);
            theme::kv(ui, &p, "Received files", &dir.display().to_string());
            theme::kv(ui, &p, "Data folder", &self.paths.dir.display().to_string());
            theme::kv(ui, &p, "Profile", &self.paths.profile);
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.diag.open_recv"), false, false).clicked() { open_received = true; }
                if theme::button(ui, &p, tr("ui.settings.change_received"), false, false).clicked() { change_received = true; }
                if theme::button(ui, &p, tr("ui.about.open_data"), false, false).clicked() { open_data = true; }
                if theme::button(ui, &p, tr("ui.settings.copy_data_path"), false, false).clicked() {
                    let dir = self.paths.dir.to_string_lossy().to_string();
                    self.copy_text(&dir, false);
                    self.toast(tr("ui.toast.data_path_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.settings.copy_device_name"), false, false).clicked() {
                    let n = self.data.settings.device_name.clone();
                    self.copy_text(&n, false);
                    self.toast(tr("ui.toast.s_devname_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.settings.copy_profile"), false, false).clicked() {
                    let prof = self.paths.profile.clone();
                    self.copy_text(&prof, false);
                    self.toast(tr("ui.toast.s_profile_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.settings.copy_version"), false, false).clicked() {
                    let v = crate::app::VERSION.to_string();
                    self.copy_text(&v, false);
                    self.toast(tr("ui.toast.s_version_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.settings.copy_web_url"), false, false).clicked() {
                    let port = self.web.as_ref().map(|w| w.port).unwrap_or(self.data.settings.web_port);
                    let scheme = if self.data.settings.web_https { "https" } else { "http" };
                    let url = format!("{scheme}://{}:{}?k={}", self.last_ip, port, self.data.settings.web_token);
                    self.copy_text(&url, false);
                    self.toast(tr("ui.toast.s_weburl_copied").to_string());
                }
                if theme::button(ui, &p, tr("ui.settings.reset_settings"), false, true).clicked() { reset = true; }
                if theme::button(ui, &p, tr("ui.settings.export_settings"), false, false).clicked() { export_settings = true; }
                if theme::button(ui, &p, tr("ui.settings.import_settings"), false, false).clicked() { import_settings = true; }
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.settings.reset_note")).size(11.5).color(p.faint));
        });
        ui.add_space(16.0);

        // Upstream settings not yet ported
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&ui_lang, "ui.settings.todo"), Some(tr("ui.settings.todo_sub")));
            ui.label(RichText::new(tr("ui.settings.todo_list")).size(12.5).color(p.muted));
        });
        }
            });
        });

        // Apply
        if changed_theme {
            self.refresh_theme();
        }
        if let Some(v) = autostart_change {
            match store::set_autostart(v) {
                Ok(_) => {
                    self.data.settings.start_with_windows = v;
                    save = true;
                    self.toast(tr(if v { "ui.toast.s_start_on" } else { "ui.toast.s_start_off" }).to_string());
                }
                Err(e) => self.toast(tr("ui.toast.s_start_failed").replacen("{}", &format!("{e}"), 1)),
            }
        }
        if export_settings {
            if let Some(path) = rfd::FileDialog::new().set_title(tr("ui.settings.dlg_export")).set_file_name("twindesk-native-settings.json").add_filter("JSON", &["json"]).save_file() {
                match serde_json::to_string_pretty(&self.data.settings) {
                    Ok(js) => match std::fs::write(&path, js) {
                        Ok(_) => self.toast(tr("ui.toast.s_exported").replacen("{}", &path.display().to_string(), 1)),
                        Err(e) => self.toast(tr("ui.toast.export_failed").replacen("{}", &format!("{e}"), 1)),
                    },
                    Err(e) => self.toast(tr("ui.toast.export_failed").replacen("{}", &format!("{e}"), 1)),
                }
            }
        }
        if import_settings {
            if let Some(path) = rfd::FileDialog::new().set_title(tr("ui.settings.dlg_import")).add_filter("JSON", &["json"]).pick_file() {
                match std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Settings>(&t).ok()) {
                    Some(imported) => {
                        self.data.settings = imported;
                        self.data.settings.device_name = self.data.settings.device_name.trim().to_string();
                        self.net.set_discovery(self.data.settings.discovery_enabled);
                        self.net.set_allow_remote_control(self.data.settings.allow_remote_control);
                        self.net.set_allow_remote_terminal(self.data.settings.allow_remote_terminal);
                        self.net.set_rezume_enabled(self.data.settings.rezume_enabled);
                        self.net.set_drive_dir(std::path::PathBuf::from(&self.data.settings.drive_dir));
                        self.net.set_received_dir(self.paths.received_dir(&self.data));
                        changed_theme = true;
                        save = true;
                        self.toast(tr("ui.toast.s_imported").to_string());
                    }
                    None => self.toast(tr("ui.toast.s_import_invalid").to_string()),
                }
            }
        }
        if reset {
            let name = self.data.settings.device_name.clone();
            let mut s = Settings::default();
            s.device_name = name;
            self.data.settings = s;
            self.net.set_discovery(true);
            changed_theme = true;
            save = true;
            self.toast(tr("ui.toast.s_reset").to_string());
        }
        if changed_theme {
            self.refresh_theme();
        }
        if check_update { self.start_update_check(); }
        if let Some((url, sha, ver)) = download_update { self.start_update_download(url, sha, ver); }
        if ask_install { self.confirm_install_update = true; }
        if cancel_install { self.confirm_install_update = false; }
        if do_install {
            self.confirm_install_update = false;
            self.install_update(ui.ctx());
        }
        if let Some(path) = open_update_folder {
            let dir = std::path::Path::new(&path).parent().map(|d| d.to_path_buf()).unwrap_or_else(|| self.paths.dir.clone());
            crate::store::open_folder(&dir);
        }
        if let Some(u) = open_update_url {
            if let Err(e) = crate::platform::open_external(&u) { self.toast(tr("ui.toast.rez_open_failed").replacen("{}", &format!("{e}"), 1)); }
        }
        if let Some(what) = maint {
            match what {
                "explorer" => {
                    let on = crate::services::shell_integration::is_explorer_menu_installed();
                    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("twindesk-native.exe"));
                    match crate::services::shell_integration::set_explorer_menu(&exe, !on) {
                        Ok(_) => {
                            let key = if on { "ui.toast.s_menu_removed" } else { "ui.toast.s_menu_installed" };
                            let msg = tr(key);
                            self.data.push_activity_key("general", key, &[]);
                            self.save();
                            self.toast(msg.to_string());
                        }
                        Err(e) => self.toast(tr("ui.toast.s_menu_failed").replacen("{}", &format!("{e}"), 1)),
                    }
                }
                "activity" => { self.data.activity.clear(); self.save(); self.toast(tr("ui.toast.s_cleared_activity").to_string()); }
                "transfers" => { self.data.transfers.clear(); self.save(); self.toast(tr("ui.toast.s_cleared_transfers").to_string()); }
                "drop" => { self.data.drop_messages.clear(); self.data.push_activity_key("drop", "ui.act.drop_cleared_settings", &[]); self.save(); self.toast(tr("ui.toast.drop_cleared").to_string()); }
                "notifications" => { self.data.notifications.clear(); self.save(); self.toast(tr("ui.toast.s_cleared_notifs").to_string()); }
                "clipboard" => { self.data.clipboard.clear(); self.data.push_activity_key("clipboard", "ui.act.clip_cleared_settings", &[]); self.save(); self.toast(tr("ui.toast.history_cleared").to_string()); }
                "home" => { self.data.settings.home_cards = crate::model::default_home_cards(); self.data.settings.home_hidden.clear(); self.save(); self.toast(tr("ui.toast.s_home_reset").to_string()); }
                "routes" => {
                    self.data.settings.route_files.clear(); self.data.settings.route_terminal.clear();
                    self.data.settings.route_input.clear(); self.data.settings.route_drive.clear();
                    self.data.push_activity_key("multi", "ui.act.routes_reset", &[]);
                    self.save();
                    self.toast(tr("ui.toast.s_routing_reset").to_string());
                }
                "backup" => {
                    if let Some(dest) = rfd::FileDialog::new().set_title(tr("ui.settings.dlg_backup")).add_filter("JSON backup", &["json"]).set_file_name(format!("twindesk-backup-{}.json", self.paths.profile)).save_file() {
                        let res = if self.paths.data_file.is_file() {
                            std::fs::copy(&self.paths.data_file, &dest).map(|_| ()).map_err(|e| e.to_string())
                        } else {
                            self.save();
                            std::fs::copy(&self.paths.data_file, &dest).map(|_| ()).map_err(|e| e.to_string())
                        };
                        match res {
                            Ok(_) => { self.toast(tr("ui.toast.s_backup_saved").replacen("{}", &dest.display().to_string(), 1)); }
                            Err(e) => { self.toast(tr("ui.toast.s_backup_failed").replacen("{}", &format!("{e}"), 1)); }
                        }
                    }
                }
                "restore" => {
                    if let Some(src) = rfd::FileDialog::new().set_title(tr("ui.settings.dlg_choose_backup")).add_filter("JSON backup", &["json"]).pick_file() {
                        match std::fs::read_to_string(&src).map_err(|e| e.to_string()).and_then(|t| crate::store::validate_backup(&t)) {
                            Ok(backup) => {
                                self.data = backup;
                                self.screen_share.store(self.data.settings.screen_share, std::sync::atomic::Ordering::Relaxed);
                                self.pointer_handoff.store(self.data.settings.pointer_handoff, std::sync::atomic::Ordering::Relaxed);
                                self.sync_web_tokens();
                                if let Some(w) = &self.web { w.set_enabled(self.data.settings.web_enabled); }
                                self.save();
                                self.toast(tr("ui.toast.s_restored").to_string());
                            }
                            Err(e) => { self.toast(tr("ui.toast.s_restore_failed").replacen("{}", &format!("{e}"), 1)); }
                        }
                    }
                }
                "elevate" => {
                    match crate::platform::relaunch_elevated() {
                        Ok(_) => { self.toast(tr("ui.toast.s_elevate").to_string()); }
                        Err(e) => { self.toast(e); }
                    }
                }
                "summary" => {
                    let v = serde_json::json!({
                        "profile": self.paths.profile,
                        "version": crate::app::VERSION,
                        "computer": self.data.settings.device_name,
                        "language": self.data.settings.language,
                        "encrypted_at_rest": self.data.settings.clipboard_encrypt,
                        "clipboard": self.data.clipboard.len(),
                        "notifications": self.data.notifications.len(),
                        "activity": self.data.activity.len(),
                        "transfers": self.data.transfers.len(),
                        "drop_messages": self.data.drop_messages.len(),
                        "peers": self.data.peers.len(),
                        "plugins": self.plugins.len(),
                        "active_links": self.net.actives().len(),
                        "routes": {"files": self.data.settings.route_files, "terminal": self.data.settings.route_terminal, "input": self.data.settings.route_input, "drive": self.data.settings.route_drive},
                    }).to_string();
                    self.copy_text(&v, false);
                    self.toast(tr("ui.toast.s_profile_json").to_string());
                }
                _ => {}
            }
        }
        if save {
            self.save();
        }
        if open_received {
            store::open_folder(&self.paths.received_dir(&self.data));
        }
        if open_data {
            store::open_folder(&self.paths.dir);
        }
        if change_received {
            if let Some(dir) = rfd::FileDialog::new().set_title(tr("ui.settings.dlg_received")).pick_folder() {
                self.data.settings.received_dir = dir.to_string_lossy().to_string();
                self.net.set_received_dir(dir);
                self.save();
                self.toast(tr("ui.toast.f_recv_changed").to_string());
            }
        }
        let _ = (Align::LEFT, Color32::WHITE, Layout::left_to_right(Align::Center));
    }
}
