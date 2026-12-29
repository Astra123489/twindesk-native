// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Photos page: browse the phone's photos and videos over ADB, preview images and copy them to this computer.
use crate::app::TwinDeskApp;
use crate::pages::Page;
use crate::services::adb;
use crate::theme;
use crate::model::*;
use eframe::egui::{self, Align, Layout, RichText, Ui};

pub(crate) fn is_image_name(name: &str) -> bool {
    let n = name.to_lowercase();
    [".jpg", ".jpeg", ".png", ".webp", ".gif", ".bmp"].iter().any(|e| n.ends_with(e))
}

pub(crate) fn is_video_name(name: &str) -> bool {
    let n = name.to_lowercase();
    [".mp4", ".mkv", ".mov", ".3gp", ".webm", ".m4v"].iter().any(|e| n.ends_with(e))
}

impl TwinDeskApp {
    pub(crate) fn page_media(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        let received_dir = self.paths.received_dir(&self.data);
        let mut browse = false;
        let mut up = false;
        let mut copy_one: Option<String> = None;
        let mut copy_all = false;
        let mut preview: Option<String> = None;
        let mut open_dir: Option<String> = None;
        let mut open_folder = false;
        let mut goto_phone = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.media.title"), Some(tr("ui.media.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.media.badge"), if ready { p.good } else { p.faint });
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
                ui.horizontal(|ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.media_path).hint_text(tr("ui.media.folder_hint")).desired_width(ui.available_width() - 210.0).margin(egui::Margin::symmetric(8, 6)));
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if theme::button(ui, &p, tr("ui.phone.refresh"), true, false).clicked() || enter { browse = true; }
                    if theme::button(ui, &p, tr("ui.phone.up"), false, false).clicked() { up = true; }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.media.copy_all"), false, false).clicked() { copy_all = true; }
                    if theme::button(ui, &p, tr("ui.api.open_folder"), false, false).clicked() { open_folder = true; }
                    let imgs = self.media_files.iter().filter(|f| !f.is_dir && is_image_name(&f.name)).count();
                    let vids = self.media_files.iter().filter(|f| !f.is_dir && is_video_name(&f.name)).count();
                    theme::badge(ui, &p, &tr("ui.media.summary").replacen("{}", &imgs.to_string(), 1).replacen("{}", &vids.to_string(), 1), p.faint);
                });
                if let Some((ok, msg)) = &self.media_msg {
                    ui.add_space(3.0);
                    ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
                }
                ui.add_space(6.0);
                let media: Vec<&adb::AdbFile> = self.media_files.iter().filter(|f| f.is_dir || is_image_name(&f.name) || is_video_name(&f.name)).collect();
                if media.is_empty() {
                    ui.label(RichText::new(tr("ui.media.empty")).size(13.0).color(p.muted));
                }
                for f in media {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if f.is_dir { "▸" } else if is_image_name(&f.name) { "▣" } else { "▶" }).size(13.0).color(if f.is_dir { p.accent } else { p.faint }).strong());
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(RichText::new(f.name.clone()).size(12.5).color(p.text));
                            ui.label(RichText::new(if f.is_dir { tr("ui.phone.folder_meta").replace("{}", &f.perms) } else { fmt_bytes(f.size) }).size(10.0).color(p.faint).monospace());
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if f.is_dir {
                                if theme::small_button(ui, &p, tr("ui.files.open")).clicked() { open_dir = Some(f.name.clone()); }
                            } else {
                                if theme::small_button(ui, &p, tr("ui.pfiles.pull_to_pc")).clicked() { copy_one = Some(f.name.clone()); }
                                if is_image_name(&f.name) && theme::small_button(ui, &p, tr("ui.files.open")).clicked() { preview = Some(f.name.clone()); }
                            }
                        });
                    });
                }
                if let Some((name, tex, w, h)) = &self.media_preview {
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("{name} · {w}×{h}")).size(11.0).color(p.faint).monospace());
                    ui.add(egui::Image::new((tex.id(), egui::vec2(*w as f32, *h as f32))).fit_to_exact_size(egui::vec2(*w as f32, *h as f32)));
                }
            });
        }

        if goto_phone { self.page = Page::Phone; }
        if open_folder { crate::store::open_folder(&received_dir); }
        if let (Some(pb), Some(serial)) = (&path, &selected) {
            if up {
                let cur = self.media_path.trim().trim_end_matches('/').to_string();
                if !cur.is_empty() && cur != "/sdcard" && cur != "/storage/emulated/0" {
                    self.media_path = match cur.rsplit_once('/') { Some((d, _)) if !d.is_empty() => format!("{d}/"), _ => "/sdcard/".into() };
                    browse = true;
                }
            }
            if let Some(name) = &open_dir {
                self.media_path = adb::remote_join(self.media_path.trim(), name);
                browse = true;
            }
            if browse {
                let dir = self.media_path.trim().to_string();
                match adb::list_dir(pb, serial, &dir) {
                    Ok(list) => {
                        let n = list.iter().filter(|f| !f.is_dir && (is_image_name(&f.name) || is_video_name(&f.name))).count();
                        self.media_files = list;
                        self.media_msg = Some((true, tr("ui.media.summary").replacen("{}", &n.to_string(), 1).replacen("{}", &self.media_files.iter().filter(|f| !f.is_dir && is_video_name(&f.name)).count().to_string(), 1)));
                    }
                    Err(e) => { self.media_files.clear(); self.media_msg = Some((false, e)); }
                }
            }
            let pull_to_pc = |pb: &std::path::Path, serial: &str, remote_dir: &str, name: &str, dest: &std::path::Path| -> Result<std::path::PathBuf, String> {
                adb::pull(pb, serial, &adb::remote_join(remote_dir, name), dest)
            };
            if let Some(name) = copy_one {
                let remote_dir = self.media_path.trim().to_string();
                match pull_to_pc(pb, serial, &remote_dir, &name, &received_dir) {
                    Ok(local) => {
                        let size = std::fs::metadata(&local).map(|m| m.len()).unwrap_or(0);
                        self.data.transfers.insert(0, TransferRecord { id: new_id("f"), name: name.clone(), direction: "in".into(), bytes: size, total: size, status: "done".into(), path: local.to_string_lossy().to_string(), ts: now_ms(), error: String::new() });
                        self.data.transfers.truncate(50);
                        self.data.push_activity("files", format!("Copied photo {name} from phone ({})", fmt_bytes(size)));
                        self.save();
                        let msg = tr("ui.media.copied").replacen("{}", "1", 1).replacen("{}", &received_dir.to_string_lossy(), 1);
                        self.media_msg = Some((true, msg.clone()));
                        self.toast(msg);
                    }
                    Err(e) => self.media_msg = Some((false, e)),
                }
            }
            if let Some(name) = preview {
                let remote = adb::remote_join(self.media_path.trim(), &name);
                let tmp = std::env::temp_dir().join("tdn-photo-preview");
                match adb::pull(pb, serial, &remote, &tmp) {
                    Ok(local) => {
                        let bytes = std::fs::read(&local).unwrap_or_default();
                        match image::load_from_memory(&bytes) {
                            Ok(img) => {
                                let rgba = image::imageops::thumbnail(&img, 360, 360);
                                let (w, h) = rgba.dimensions();
                                let cimg = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
                                let tex = ui.ctx().load_texture("media-preview", cimg, egui::TextureOptions::LINEAR);
                                self.media_preview = Some((name.clone(), tex, w, h));
                            }
                            Err(_) => self.media_msg = Some((false, tr("ui.media.preview_fail").to_string())),
                        }
                        let _ = std::fs::remove_file(&local);
                    }
                    Err(e) => self.media_msg = Some((false, e)),
                }
            }
            if copy_all {
                let remote_dir = self.media_path.trim().to_string();
                let names: Vec<String> = self.media_files.iter().filter(|f| !f.is_dir && (is_image_name(&f.name) || is_video_name(&f.name))).map(|f| f.name.clone()).collect();
                let mut copied = 0usize;
                let mut last_err = String::new();
                for name in &names {
                    if received_dir.join(name).exists() { continue; }
                    match pull_to_pc(pb, serial, &remote_dir, name, &received_dir) {
                        Ok(_) => copied += 1,
                        Err(e) => last_err = e,
                    }
                }
                if copied > 0 {
                    self.data.push_activity("files", format!("Copied {copied} photo/video file(s) from phone"));
                    self.save();
                    let msg = tr("ui.media.copied").replacen("{}", &copied.to_string(), 1).replacen("{}", &received_dir.to_string_lossy(), 1);
                    self.media_msg = Some((true, msg.clone()));
                    self.toast(msg);
                } else if last_err.is_empty() {
                    self.media_msg = Some((true, tr("ui.media.nothing").to_string()));
                } else {
                    self.media_msg = Some((false, last_err));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_and_video_extensions_are_recognised() {
        for n in ["IMG_001.JPG", "a.jpeg", "b.png", "c.webp", "d.gif", "e.bmp"] { assert!(is_image_name(n), "{n}"); }
        for n in ["clip.mp4", "a.MKV", "b.mov", "c.3gp", "d.webm", "e.m4v"] { assert!(is_video_name(n), "{n}"); }
        assert!(!is_image_name("notes.txt") && !is_image_name("doc.pdf") && !is_image_name("clip.mp4"));
        assert!(!is_video_name("photo.jpg") && !is_video_name(""));
    }
}
