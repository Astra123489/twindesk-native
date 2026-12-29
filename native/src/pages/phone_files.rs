// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Phone Files page: two-pane file manager — phone storage over ADB on the left, a folder on this PC on the right.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use crate::model::*;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

/// List one local folder: (name, is_dir, size), directories first, case-insensitive name order.
pub(crate) fn list_local(dir: &str) -> Result<Vec<(String, bool, u64)>, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let md = e.metadata().ok();
        let is_dir = md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let size = if is_dir { 0 } else { md.as_ref().map(|m| m.len()).unwrap_or(0) };
        out.push((name, is_dir, size));
    }
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    Ok(out)
}

/// Parent folder of a local path, or None at a drive root.
pub(crate) fn parent_dir(path: &str) -> Option<String> {
    std::path::Path::new(path).parent().map(|x| x.to_string_lossy().to_string()).filter(|s| !s.is_empty())
}

pub(crate) fn join_local(dir: &str, name: &str) -> String {
    std::path::Path::new(dir).join(name).to_string_lossy().to_string()
}

impl TwinDeskApp {
    pub(crate) fn page_phone_files(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        if self.pf_local_path.is_empty() {
            let dir = self.paths.received_dir(&self.data);
            self.pf_local_path = dir.to_string_lossy().to_string();
            self.pf_local_entries = list_local(&self.pf_local_path).unwrap_or_default();
        }

        let mut browse_phone = false;
        let mut up_phone = false;
        let mut mkdir_phone = false;
        let mut rename_phone: Option<(String, String)> = None;
        let mut delete_phone: Option<String> = None;
        let mut pull_file: Option<String> = None;
        let mut push_folder = false;
        let mut open_phone_dir: Option<String> = None;
        let mut open_local_dir: Option<String> = None;
        let mut browse_local = false;
        let mut up_local = false;
        let mut mkdir_local = false;
        let mut rename_local: Option<(String, String)> = None;
        let mut delete_local: Option<String> = None;
        let mut push_file: Option<String> = None;
        let mut goto_phone = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.pfiles.title"), Some(tr("ui.pfiles.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.phone.adb_files_badge"), if ready { p.good } else { p.faint });
                    if ready && theme::button(ui, &p, tr("ui.phone.push_folder"), false, false).on_hover_text(tr("ui.phone.push_folder_hint")).clicked() {
                        push_folder = true;
                    }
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
            ui.columns(2, |cols| {
                // ---------- Phone pane ----------
                theme::card_frame(&p).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr("ui.pfiles.phone_pane")).size(10.5).color(p.faint).strong());
                    ui.horizontal(|ui| {
                        let resp = ui.add(egui::TextEdit::singleline(&mut self.pf_phone_path).hint_text("/sdcard/").desired_width(ui.available_width() - 150.0).margin(Margin::symmetric(8, 6)));
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if theme::button(ui, &p, tr("ui.phone.browse"), true, false).clicked() || enter { browse_phone = true; }
                        if theme::button(ui, &p, tr("ui.phone.up"), false, false).clicked() { up_phone = true; }
                    });
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.pf_phone_new).hint_text(tr("ui.phone.new_folder_hint")).desired_width(170.0).margin(Margin::symmetric(8, 6)));
                        let can = ready && adb::valid_entry_name(&self.pf_phone_new);
                        if ui.add_enabled(can, egui::Button::new(RichText::new(tr("ui.phone.create")).size(12.0).color(if can { p.on_accent } else { p.faint }).strong()).fill(if can { p.accent } else { p.card_hi }).stroke(if can { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 26.0))).clicked() {
                            mkdir_phone = true;
                        }
                    });
                    if let Some((ok, msg)) = &self.pf_phone_msg {
                        ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                    }
                    ui.add_space(4.0);
                    if self.pf_phone_files.is_empty() {
                        ui.label(RichText::new(if ready { tr("ui.phone.files_browse_hint") } else { tr("ui.phone.files_not_ready") }).size(12.0).color(p.muted));
                    }
                    for f in &self.pf_phone_files {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if f.is_dir { "▸" } else { "·" }).size(13.0).color(if f.is_dir { p.accent } else { p.faint }).strong());
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.label(RichText::new(f.name.clone()).size(12.5).color(p.text));
                                ui.label(RichText::new(if f.is_dir { tr("ui.phone.folder_meta").replace("{}", &f.perms) } else { format!("{} · {}", fmt_bytes(f.size), f.perms) }).size(10.0).color(p.faint).monospace());
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if self.pf_phone_confirm.as_deref() == Some(f.name.as_str()) {
                                    if theme::small_button(ui, &p, tr("ui.phone.confirm_delete")).clicked() { delete_phone = Some(f.name.clone()); }
                                    if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() { self.pf_phone_confirm = None; }
                                } else if self.pf_phone_rename.as_ref().map(|(n, _)| n == &f.name).unwrap_or(false) {
                                    if theme::small_button(ui, &p, tr("ui.phone.save")).clicked() {
                                        if let Some((n, v)) = self.pf_phone_rename.take() {
                                            if adb::valid_entry_name(&v) && v.trim() != n { rename_phone = Some((n, v.trim().to_string())); } else { self.pf_phone_msg = Some((false, tr("ui.st.bad_name").to_string())); }
                                        }
                                    }
                                    if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() { self.pf_phone_rename = None; }
                                    if let Some((_, v)) = self.pf_phone_rename.as_mut() {
                                        ui.add(egui::TextEdit::singleline(v).hint_text(tr("ui.phone.rename_hint")).desired_width(110.0).margin(Margin::symmetric(5, 3)));
                                    }
                                } else {
                                    if f.is_dir {
                                        if theme::small_button(ui, &p, tr("ui.files.open")).clicked() { open_phone_dir = Some(f.name.clone()); }
                                    } else if theme::small_button(ui, &p, tr("ui.pfiles.pull_to_pc")).clicked() { pull_file = Some(f.name.clone()); }
                                    if theme::small_button(ui, &p, tr("ui.phone.rename")).clicked() { self.pf_phone_rename = Some((f.name.clone(), f.name.clone())); }
                                    if theme::small_button(ui, &p, tr("ui.clip.delete")).clicked() { self.pf_phone_confirm = Some(f.name.clone()); }
                                }
                            });
                        });
                    }
                });

                // ---------- PC pane ----------
                theme::card_frame(&p).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(tr("ui.pfiles.pc_pane")).size(10.5).color(p.faint).strong());
                    ui.horizontal(|ui| {
                        let resp = ui.add(egui::TextEdit::singleline(&mut self.pf_local_path).hint_text(tr("ui.pfiles.local_hint")).desired_width(ui.available_width() - 150.0).margin(Margin::symmetric(8, 6)));
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if theme::button(ui, &p, tr("ui.pfiles.open"), true, false).clicked() || enter { browse_local = true; }
                        if theme::button(ui, &p, tr("ui.phone.up"), false, false).clicked() { up_local = true; }
                    });
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.pf_local_new).hint_text(tr("ui.phone.new_folder_hint")).desired_width(170.0).margin(Margin::symmetric(8, 6)));
                        let can = adb::valid_entry_name(&self.pf_local_new);
                        if ui.add_enabled(can, egui::Button::new(RichText::new(tr("ui.phone.create")).size(12.0).color(if can { p.on_accent } else { p.faint }).strong()).fill(if can { p.accent } else { p.card_hi }).stroke(if can { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 26.0))).clicked() {
                            mkdir_local = true;
                        }
                    });
                    if let Some((ok, msg)) = &self.pf_local_msg {
                        ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                    }
                    ui.add_space(4.0);
                    if self.pf_local_entries.is_empty() {
                        ui.label(RichText::new(tr("ui.pfiles.empty_local")).size(12.0).color(p.muted));
                    }
                    for (name, is_dir, size) in &self.pf_local_entries {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if *is_dir { "▸" } else { "·" }).size(13.0).color(if *is_dir { p.accent } else { p.faint }).strong());
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.label(RichText::new(name.clone()).size(12.5).color(p.text));
                                ui.label(RichText::new(if *is_dir { tr("ui.pfiles.dir_label").to_string() } else { fmt_bytes(*size) }).size(10.0).color(p.faint).monospace());
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if self.pf_local_confirm.as_deref() == Some(name.as_str()) {
                                    if theme::small_button(ui, &p, tr("ui.phone.confirm_delete")).clicked() { delete_local = Some(name.clone()); }
                                    if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() { self.pf_local_confirm = None; }
                                } else if self.pf_local_rename.as_ref().map(|(n, _)| n == name).unwrap_or(false) {
                                    if theme::small_button(ui, &p, tr("ui.phone.save")).clicked() {
                                        if let Some((n, v)) = self.pf_local_rename.take() {
                                            if adb::valid_entry_name(&v) && v.trim() != n { rename_local = Some((n, v.trim().to_string())); } else { self.pf_local_msg = Some((false, tr("ui.st.bad_name").to_string())); }
                                        }
                                    }
                                    if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() { self.pf_local_rename = None; }
                                    if let Some((_, v)) = self.pf_local_rename.as_mut() {
                                        ui.add(egui::TextEdit::singleline(v).hint_text(tr("ui.phone.rename_hint")).desired_width(110.0).margin(Margin::symmetric(5, 3)));
                                    }
                                } else {
                                    if *is_dir {
                                        if theme::small_button(ui, &p, tr("ui.files.open")).clicked() { open_local_dir = Some(name.clone()); }
                                    } else if ready && theme::small_button(ui, &p, tr("ui.pfiles.push")).clicked() { push_file = Some(name.clone()); }
                                    if theme::small_button(ui, &p, tr("ui.phone.rename")).clicked() { self.pf_local_rename = Some((name.clone(), name.clone())); }
                                    if !*is_dir && theme::small_button(ui, &p, tr("ui.clip.delete")).clicked() { self.pf_local_confirm = Some(name.clone()); }
                                }
                            });
                        });
                    }
                });
            });
        }

        // ---------- Apply actions ----------
        if goto_phone { self.page = Page::Phone; }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if up_phone {
                let cur = self.pf_phone_path.trim().trim_end_matches('/').to_string();
                if !cur.is_empty() && cur != "/sdcard" && cur != "/storage/emulated/0" {
                    self.pf_phone_path = match cur.rsplit_once('/') { Some((d, _)) if !d.is_empty() => format!("{d}/"), _ => "/sdcard/".into() };
                    browse_phone = true;
                }
            }
            if let Some(name) = &open_phone_dir {
                self.pf_phone_path = adb::remote_join(self.pf_phone_path.trim(), name);
                browse_phone = true;
            }
            if browse_phone {
                self.pf_reload_phone(pb, serial);
            }
            if mkdir_phone {
                let name = self.pf_phone_new.trim().to_string();
                let remote = adb::remote_join(self.pf_phone_path.trim(), &name);
                match adb::mkdir(pb, serial, &remote) {
                    Ok(_) => { self.pf_phone_msg = Some((true, tr("ui.st.folder_created").replacen("{}", &name, 1))); self.pf_phone_new.clear(); self.pf_reload_phone(pb, serial); }
                    Err(e) => self.pf_phone_msg = Some((false, e)),
                }
            }
            if let Some((from, to)) = rename_phone {
                let remote = adb::remote_join(self.pf_phone_path.trim(), &from);
                match adb::rename(pb, serial, &remote, &to) {
                    Ok(_) => { self.pf_phone_rename = None; self.pf_phone_msg = Some((true, tr("ui.st.renamed").replacen("{}", &from, 1).replacen("{}", &to, 1))); self.pf_reload_phone(pb, serial); }
                    Err(e) => self.pf_phone_msg = Some((false, e)),
                }
            }
            if let Some(name) = delete_phone {
                let remote = adb::remote_join(self.pf_phone_path.trim(), &name);
                match adb::remove(pb, serial, &remote) {
                    Ok(_) => { self.pf_phone_confirm = None; self.pf_phone_msg = Some((true, tr("ui.st.deleted").replacen("{}", &name, 1))); self.pf_reload_phone(pb, serial); }
                    Err(e) => { self.pf_phone_confirm = None; self.pf_phone_msg = Some((false, e)); }
                }
            }
            if let Some(name) = pull_file {
                let remote = adb::remote_join(self.pf_phone_path.trim(), &name);
                let dest = self.pf_local_path.clone();
                match adb::pull(pb, serial, &remote, std::path::Path::new(&dest)) {
                    Ok(local) => {
                        let size = std::fs::metadata(&local).map(|m| m.len()).unwrap_or(0);
                        self.data.transfers.insert(0, TransferRecord { id: new_id("f"), name: name.clone(), direction: "in".into(), bytes: size, total: size, status: "done".into(), path: local.to_string_lossy().to_string(), ts: now_ms(), error: String::new() });
                        self.data.transfers.truncate(50);
                        self.data.push_activity("files", format!("Copied {name} from phone to PC ({})", fmt_bytes(size)));
                        self.save();
                        self.pf_phone_msg = Some((true, tr("ui.st.copied_to_pc").replacen("{}", &name, 1)));
                        self.toast(tr("ui.st.t.copied_pc").replacen("{}", &name, 1));
                        browse_local = true;
                    }
                    Err(e) => self.pf_phone_msg = Some((false, e)),
                }
            }
            if let Some(name) = push_file {
                let local = std::path::PathBuf::from(join_local(&self.pf_local_path, &name));
                match adb::push(pb, serial, &local, self.pf_phone_path.trim()) {
                    Ok(_) => {
                        let size = std::fs::metadata(&local).map(|m| m.len()).unwrap_or(0);
                        self.data.transfers.insert(0, TransferRecord { id: new_id("f"), name: name.clone(), direction: "out".into(), bytes: size, total: size, status: "done".into(), path: adb::remote_join(self.pf_phone_path.trim(), &name), ts: now_ms(), error: String::new() });
                        self.data.transfers.truncate(50);
                        self.data.push_activity("files", format!("Sent {name} to phone ({})", fmt_bytes(size)));
                        self.save();
                        self.pf_local_msg = Some((true, tr("ui.st.sent_to_phone").replacen("{}", &name, 1)));
                        self.toast(tr("ui.st.t.sent_file").replacen("{}", &name, 1));
                        self.pf_reload_phone(pb, serial);
                    }
                    Err(e) => self.pf_local_msg = Some((false, e)),
                }
            }
            if push_folder {
                if let Some(dir) = rfd::FileDialog::new().set_title("Choose a folder to send to the phone").pick_folder() {
                    let folder_name = dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "folder".into());
                    match adb::push_folder(pb, serial, &dir, self.pf_phone_path.trim()) {
                        Ok((pushed, first_err)) => {
                            if pushed > 0 {
                                self.data.push_activity("files", format!("Sent folder {folder_name} to phone ({pushed} file(s))"));
                                self.save();
                                self.pf_phone_msg = Some((true, tr("ui.st.folder_sent").replacen("{}", &pushed.to_string(), 1).replacen("{}", &folder_name, 1)));
                                self.toast(tr("ui.st.t.sent_files").replacen("{}", &pushed.to_string(), 1));
                                self.pf_reload_phone(pb, serial);
                            }
                            if !first_err.is_empty() { self.pf_phone_msg = Some((false, first_err)); }
                        }
                        Err(e) => self.pf_phone_msg = Some((false, e)),
                    }
                }
            }
        }

        if up_local {
            if let Some(parent) = parent_dir(self.pf_local_path.trim()) {
                self.pf_local_path = parent;
                browse_local = true;
            }
        }
        if let Some(name) = &open_local_dir {
            self.pf_local_path = join_local(self.pf_local_path.trim(), name);
            browse_local = true;
        }
        if browse_local {
            self.pf_reload_local(&tr("ui.pfiles.bad_local"));
        }
        if mkdir_local {
            let name = self.pf_local_new.trim().to_string();
            let dir = join_local(self.pf_local_path.trim(), &name);
            match std::fs::create_dir(&dir) {
                Ok(_) => { self.pf_local_new.clear(); self.pf_local_msg = Some((true, format!("Created folder {name}"))); self.pf_reload_local(&tr("ui.pfiles.bad_local")); }
                Err(e) => self.pf_local_msg = Some((false, e.to_string())),
            }
        }
        if let Some((from, to)) = rename_local {
            let a = join_local(self.pf_local_path.trim(), &from);
            let b = join_local(self.pf_local_path.trim(), &to);
            match std::fs::rename(&a, &b) {
                Ok(_) => { self.pf_local_rename = None; self.pf_local_msg = Some((true, format!("Renamed {from} to {to}"))); self.pf_reload_local(&tr("ui.pfiles.bad_local")); }
                Err(e) => self.pf_local_msg = Some((false, e.to_string())),
            }
        }
        if let Some(name) = delete_local {
            let target = join_local(self.pf_local_path.trim(), &name);
            match std::fs::remove_file(&target) {
                Ok(_) => { self.pf_local_confirm = None; self.pf_local_msg = Some((true, format!("Deleted {name}"))); self.pf_reload_local(&tr("ui.pfiles.bad_local")); }
                Err(e) => { self.pf_local_confirm = None; self.pf_local_msg = Some((false, e.to_string())); }
            }
        }
    }

    fn pf_reload_phone(&mut self, pb: &std::path::Path, serial: &str) {
        let dir = self.pf_phone_path.trim().to_string();
        match adb::list_dir(pb, serial, &dir) {
            Ok(list) => {
                let n = list.len();
                self.pf_phone_files = list;
                self.pf_phone_msg = Some((true, crate::services::i18n_ui::trf(&self.data.settings.language, "ui.st.items", &[&n.to_string(), &dir])));
            }
            Err(e) => { self.pf_phone_files.clear(); self.pf_phone_msg = Some((false, e)); }
        }
    }

    fn pf_reload_local(&mut self, bad_msg: &str) {
        let dir = self.pf_local_path.trim().to_string();
        match list_local(&dir) {
            Ok(list) => {
                let n = list.len();
                self.pf_local_entries = list;
                self.pf_local_msg = Some((true, crate::services::i18n_ui::trf(&self.data.settings.language, "ui.st.items", &[&n.to_string(), &dir])));
            }
            Err(_) => { self.pf_local_entries.clear(); self.pf_local_msg = Some((false, bad_msg.to_string())); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_listing_sorts_dirs_first_and_parent_works() {
        let dir = std::env::temp_dir().join(format!("tdn-pfiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Zeta")).unwrap();
        std::fs::write(dir.join("b.txt"), b"hello").unwrap();
        std::fs::write(dir.join("A.txt"), b"hi").unwrap();
        let list = list_local(dir.to_string_lossy().as_ref()).unwrap();
        let names: Vec<&str> = list.iter().map(|(n, _, _)| n.as_str()).collect();
        assert_eq!(names, vec!["Zeta", "A.txt", "b.txt"]);
        assert!(list[0].1 && !list[1].1);
        assert_eq!(list[1].2, 2);
        let child = join_local(dir.to_string_lossy().as_ref(), "Zeta");
        assert_eq!(parent_dir(&child).as_deref(), Some(dir.to_string_lossy().as_ref()));
        assert!(parent_dir("").is_none());
        assert!(list_local(&dir.join("missing").to_string_lossy()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
