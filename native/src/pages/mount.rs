// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Mount page: mirror a folder from the phone into a local folder over ADB and map a drive letter to the copy (subst).
use crate::app::TwinDeskApp;
use crate::services::adb;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};
use std::path::Path;
use std::process::Command;

/// A single free drive letter A–Z (uppercase). Refuses C so the system drive can never be shadowed.
pub(crate) fn valid_drive_letter(s: &str) -> Option<char> {
    let t = s.trim().trim_end_matches(':');
    let mut it = t.chars();
    let c = it.next()?.to_ascii_uppercase();
    if it.next().is_some() || !c.is_ascii_uppercase() || c == 'C' {
        return None;
    }
    Some(c)
}

/// `subst X: <dir>` argument list.
pub(crate) fn subst_map_args(letter: char, dir: &str) -> Vec<String> {
    vec!["subst".into(), format!("{}:", letter.to_ascii_uppercase()), dir.to_string()]
}

/// `subst X: /D` argument list.
pub(crate) fn subst_unmap_args(letter: char) -> Vec<String> {
    vec!["subst".into(), format!("{}:", letter.to_ascii_uppercase()), "/D".into()]
}

/// Parse `subst` output lines like `X:\: => C:\Users\me\Mirror`.
pub(crate) fn parse_subst(text: &str) -> Vec<(char, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some((left, right)) = line.split_once("=>") else { continue };
        let Some(c) = left.trim().chars().next() else { continue };
        if !c.is_ascii_alphabetic() {
            continue;
        }
        let dir = right.trim().to_string();
        if !dir.is_empty() {
            out.push((c.to_ascii_uppercase(), dir));
        }
    }
    out
}

/// Map a drive letter to a folder with `subst` (no console window).
pub(crate) fn run_subst(args: &[String]) -> Result<String, String> {
    let mut cmd = Command::new(&args[0]);
    cmd.args(&args[1..]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| format!("subst could not run: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
    if out.status.success() { Ok(text) } else { Err(if text.is_empty() { "subst failed".into() } else { text }) }
}

pub(crate) fn subst_entries() -> Vec<(char, String)> {
    match Command::new("subst").output() {
        Ok(out) => parse_subst(&String::from_utf8_lossy(&out.stdout)),
        Err(_) => Vec::new(),
    }
}

/// Pull one remote file into `dest_dir` under its own name, overwriting an earlier copy (a mirror is a snapshot).
/// Shared state of the background auto-sync of a mapped mirror folder (driven by a worker in app.rs).
#[derive(Default)]
pub struct MountAutoState {
    /// Phone folder to mirror (e.g. /sdcard/DCIM/Camera/).
    pub folder: Option<String>,
    /// Local folder the drive letter is mapped to.
    pub dir: Option<String>,
    /// Serial of the phone to pull from.
    pub serial: Option<String>,
    /// Files copied by the auto-sync since the drive was mapped.
    pub updated: u64,
    /// Last auto-sync error, cleared on the next successful pass.
    pub last_error: Option<String>,
}

/// A phone file needs pulling when there is no local copy or its size differs from the phone copy.
pub(crate) fn needs_pull(local_size: Option<u64>, remote_size: u64) -> bool {
    match local_size {
        Some(n) => n != remote_size,
        None => true,
    }
}

/// One sync pass: pull every file in `folder` that is missing locally or has a different size.
/// Returns how many files were copied.
pub(crate) fn sync_once(adb: &Path, serial: &str, folder: &str, dest: &Path) -> Result<usize, String> {
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let entries = adb::list_dir(adb, serial, folder)?;
    let mut copied = 0usize;
    for f in entries.iter().filter(|f| !f.is_dir) {
        let local = dest.join(&f.name);
        let local_size = std::fs::metadata(&local).ok().map(|m| m.len());
        if !needs_pull(local_size, f.size) {
            continue;
        }
        let remote = adb::remote_join(folder, &f.name);
        pull_overwrite(adb, serial, &remote, dest)?;
        copied += 1;
    }
    Ok(copied)
}

pub(crate) fn pull_overwrite(adb: &Path, serial: &str, remote: &str, dest_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let name = remote.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    if name.is_empty() || name == "." || name == ".." {
        return Err("Not a file path".into());
    }
    let target = dest_dir.join(name);
    let out = Command::new(adb).args(["-s", serial, "pull", remote, &target.to_string_lossy()]).output().map_err(|e| format!("adb could not run: {e}"))?;
    if out.status.success() && target.exists() {
        Ok(())
    } else {
        Err(format!("adb pull failed: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string())
    }
}

impl TwinDeskApp {
    pub(crate) fn page_mount(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let path = self.adb_path.clone();
        let selected = self.adb_selected.clone();
        let ready = selected.as_ref().map(|s| self.adb_devices.iter().any(|d| &d.serial == s && d.state == "device")).unwrap_or(false);
        if !self.mount_loaded {
            self.mount_loaded = true;
            if let Some(letter) = valid_drive_letter(&self.mount_letter) {
                let found = subst_entries().into_iter().find(|(c, _)| *c == letter).map(|(c, _)| c.to_string());
                if found.is_some() {
                    // Re-arm auto-sync for a drive that was already mapped before this start.
                    let dir = self.mount_dir.trim().to_string();
                    let folder = self.mount_phone_folder.trim().to_string();
                    let mut g = self.mount_auto.lock().unwrap();
                    if !dir.is_empty() {
                        g.folder = Some(folder);
                        g.dir = Some(dir);
                        g.serial = selected.clone();
                    }
                }
                self.mount_mapped = found;
            }
        }
        let letter = valid_drive_letter(&self.mount_letter);
        let mapped_here = letter.map(|c| self.mount_mapped.as_deref() == Some(c.to_string().as_str())).unwrap_or(false);

        let mut pick_folder = false;
        let mut sync = false;
        let mut map = false;
        let mut unmap = false;
        let mut goto_phone = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.mount.mirror_title"), Some(tr("ui.mount.mirror_hint")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let (label, col) = if mapped_here { (tr("ui.mount.mapped_badge").replace("{}", &letter.unwrap_or('?').to_string()), p.good) } else { (tr("ui.mount.not_mapped").to_string(), p.faint) };
                    theme::badge(ui, &p, &label, col);
                    theme::badge(ui, &p, tr("ui.mount.badge"), if ready { p.good } else { p.faint });
                });
            });
            ui.add_space(8.0);
            ui.label(RichText::new(tr("ui.mount.phone_folder")).size(10.5).color(p.faint).strong());
            ui.add(egui::TextEdit::singleline(&mut self.mount_phone_folder).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 6)));
            ui.add_space(6.0);
            ui.label(RichText::new(tr("ui.mount.mirror_title")).size(10.5).color(p.faint).strong());
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.mount_dir).hint_text(tr("ui.files.choose_folder")).desired_width(340.0).margin(egui::Margin::symmetric(8, 6)));
                if theme::button(ui, &p, tr("ui.files.choose_folder"), false, false).clicked() { pick_folder = true; }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr("ui.mount.drive_letter")).size(12.0).color(p.muted));
                ui.add(egui::TextEdit::singleline(&mut self.mount_letter).char_limit(2).desired_width(40.0).margin(egui::Margin::symmetric(6, 5)));
                if theme::button(ui, &p, tr("ui.mount.sync"), true, false).clicked() { sync = true; }
                if theme::button(ui, &p, tr("ui.mount.map"), false, false).clicked() { map = true; }
                if theme::button(ui, &p, tr("ui.mount.unmap"), false, mapped_here).clicked() { unmap = true; }
            });
            if mapped_here {
                let auto = self.mount_auto.lock().unwrap();
                let line = tr("ui.mount.auto").replacen("{}", &auto.updated.to_string(), 1);
                ui.add_space(3.0);
                ui.label(RichText::new(line).size(11.0).color(p.faint));
                if let Some(e) = &auto.last_error {
                    ui.add(egui::Label::new(RichText::new(e.clone()).size(11.0).color(p.warn)).wrap());
                }
            }
            if let Some((ok, msg)) = &self.mount_msg {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(msg).size(11.5).color(if *ok { p.good } else { p.bad })).wrap());
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.mount.notyet_title"), None);
            for key in ["ui.mount.notyet_1", "ui.mount.notyet_2"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
            ui.add_space(4.0);
            if theme::button(ui, &p, tr("ui.pfiles.title"), false, false).clicked() { goto_phone = true; }
        });

        if pick_folder {
            if let Some(dir) = rfd::FileDialog::new().set_title(tr("ui.mount.mirror_title")).pick_folder() {
                self.mount_dir = dir.to_string_lossy().to_string();
            }
        }
        if sync {
            let dir = self.mount_dir.trim().to_string();
            if dir.is_empty() {
                self.mount_msg = Some((false, tr("ui.mount.need_folder").to_string()));
            } else if let (Some(pb), Some(serial)) = (&path, &selected) {
                let folder = self.mount_phone_folder.trim().to_string();
                match sync_once(pb, serial, &folder, Path::new(&dir)) {
                    Ok(copied) => {
                        let msg = tr("ui.mount.synced").replace("{}", &copied.to_string()).replace("{}", &dir);
                        self.mount_msg = Some((true, msg.clone()));
                        self.data.push_activity_key("phone", "ui.act.drive_synced_to", &[&copied.to_string(), &folder, &dir]);
                        self.save();
                    }
                    Err(e) => self.mount_msg = Some((false, e)),
                }
            }
        }
        if map {
            let dir = self.mount_dir.trim().to_string();
            match (valid_drive_letter(&self.mount_letter), dir.is_empty()) {
                (None, _) => self.mount_msg = Some((false, tr("ui.mount.bad_letter").replace("{}", self.mount_letter.trim()))),
                (Some(_), true) => self.mount_msg = Some((false, tr("ui.mount.need_folder").to_string())),
                (Some(c), false) => match run_subst(&subst_map_args(c, &dir)) {
                    Ok(_) => {
                        self.mount_letter = c.to_string();
                        self.mount_mapped = Some(c.to_string());
                        // Hand the folder, destination and phone to the auto-sync worker.
                        {
                            let mut g = self.mount_auto.lock().unwrap();
                            g.folder = Some(self.mount_phone_folder.trim().to_string());
                            g.dir = Some(dir.clone());
                            g.serial = selected.clone();
                            g.updated = 0;
                            g.last_error = None;
                        }
                        self.mount_msg = Some((true, tr("ui.mount.mapped_badge").replace("{}", &c.to_string())));
                        self.data.push_activity_key("phone", "ui.act.drive_mapped", &[&c.to_string(), &dir]);
                        self.save();
                    }
                    Err(e) => self.mount_msg = Some((false, e)),
                },
            }
        }
        if unmap {
            match valid_drive_letter(&self.mount_letter) {
                Some(c) => match run_subst(&subst_unmap_args(c)) {
                    Ok(_) => {
                        self.mount_mapped = None;
                        {
                            let mut g = self.mount_auto.lock().unwrap();
                            g.folder = None;
                            g.dir = None;
                            g.serial = None;
                            g.last_error = None;
                        }
                        self.mount_msg = Some((true, tr("ui.mount.not_mapped").to_string()));
                        self.data.push_activity_key("phone", "ui.act.drive_unmapped", &[&c.to_string()]);
                        self.save();
                    }
                    Err(e) => self.mount_msg = Some((false, e)),
                },
                None => self.mount_msg = Some((false, tr("ui.mount.not_mapped").to_string())),
            }
        }
        if goto_phone { self.page = crate::pages::Page::PhoneFiles; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drive_letters_and_subst_commands_are_validated() {
        assert_eq!(valid_drive_letter("x"), Some('X'));
        assert_eq!(valid_drive_letter(" Y: "), Some('Y'));
        assert_eq!(valid_drive_letter("C"), None);
        assert_eq!(valid_drive_letter("XY"), None);
        assert_eq!(valid_drive_letter("1"), None);
        assert_eq!(valid_drive_letter(""), None);
        assert_eq!(subst_map_args('x', r"D:\Mirror"), vec!["subst".to_string(), "X:".to_string(), r"D:\Mirror".to_string()]);
        assert_eq!(subst_unmap_args('x'), vec!["subst".to_string(), "X:".to_string(), "/D".to_string()]);
    }

    #[test]
    fn subst_output_is_parsed() {
        let text = "M:\\: => C:\\Users\\me\\Mirror\r\nZ:\\: => D:\\Phone copy\r\n";
        let got = parse_subst(text);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0], ('M', "C:\\Users\\me\\Mirror".to_string()));
        assert_eq!(got[1], ('Z', "D:\\Phone copy".to_string()));
        assert!(parse_subst("").is_empty());
    }

    #[test]
    fn auto_sync_pulls_only_missing_or_changed_files() {
        assert!(needs_pull(None, 0));
        assert!(needs_pull(None, 1234));
        assert!(!needs_pull(Some(1234), 1234));
        assert!(needs_pull(Some(1234), 1235));
        assert!(needs_pull(Some(0), 1));
    }


    /// Live pass for the mount auto-sync on a connected device: mirror a phone folder into a local folder,
    /// pull new/changed files with `sync_once`, map a free drive letter with `subst` and read the synced
    /// files through it, then unmap and clean up.
    /// Run with `cargo test -- --ignored --nocapture mount_auto_sync_live_pass`.
    #[test]
    #[ignore]
    fn mount_auto_sync_live_pass() {
        let adb = crate::services::adb::find_adb().expect("adb not found");
        let serial = crate::services::adb::list_devices(&adb).expect("list_devices").into_iter().find(|d| d.state == "device").expect("no authorised device").serial;
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let remote_dir = format!("/sdcard/Download/tdn-mount-{stamp}");
        crate::services::adb::mkdir(&adb, &serial, &remote_dir).expect("mkdir on phone");
        let tmp = std::env::temp_dir().join(format!("tdn-mount-live-{stamp}"));
        let src = tmp.join("src");
        let dest = tmp.join("mirror");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("a.txt"), b"alpha v1").unwrap();
        std::fs::write(src.join("b.bin"), vec![7u8; 4096]).unwrap();
        crate::services::adb::push(&adb, &serial, &src.join("a.txt"), &remote_dir).expect("push a");
        crate::services::adb::push(&adb, &serial, &src.join("b.bin"), &remote_dir).expect("push b");

        // 1. First pass pulls both files.
        let n1 = sync_once(&adb, &serial, &remote_dir, &dest).expect("sync_once 1");
        let names: Vec<String> = std::fs::read_dir(&dest).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
        println!("sync pass 1 pulled {n1} file(s): {names:?}");
        assert_eq!(n1, 2);
        assert_eq!(std::fs::read(dest.join("a.txt")).unwrap(), b"alpha v1");
        assert_eq!(std::fs::read(dest.join("b.bin")).unwrap().len(), 4096);

        // 2. Nothing changed -> nothing pulled.
        let n2 = sync_once(&adb, &serial, &remote_dir, &dest).expect("sync_once 2");
        println!("sync pass 2 pulled {n2} file(s) (unchanged)");
        assert_eq!(n2, 0);

        // 3. A changed file on the phone is pulled again and overwrites the local copy.
        std::fs::write(src.join("a.txt"), b"alpha version two").unwrap();
        crate::services::adb::push(&adb, &serial, &src.join("a.txt"), &remote_dir).expect("push a v2");
        let n3 = sync_once(&adb, &serial, &remote_dir, &dest).expect("sync_once 3");
        println!("sync pass 3 pulled {n3} file(s) after the phone file changed");
        assert_eq!(n3, 1);
        assert_eq!(std::fs::read(dest.join("a.txt")).unwrap(), b"alpha version two");

        // 4. A deleted local file is restored from the phone.
        std::fs::remove_file(dest.join("b.bin")).unwrap();
        let n4 = sync_once(&adb, &serial, &remote_dir, &dest).expect("sync_once 4");
        println!("sync pass 4 pulled {n4} file(s) after a local delete");
        assert_eq!(n4, 1);
        assert_eq!(std::fs::read(dest.join("b.bin")).unwrap().len(), 4096);

        // 5. Map a free drive letter to the mirror folder with subst and read the mirror through it.
        let used: Vec<char> = subst_entries().into_iter().map(|(c, _)| c).collect();
        let letter = ('M'..='Z').find(|c| !used.contains(c)).expect("no free drive letter");
        let map_out = run_subst(&subst_map_args(letter, &dest.to_string_lossy())).expect("subst map");
        let mapped = subst_entries().into_iter().find(|(c, _)| *c == letter);
        println!("subst {letter}: -> {mapped:?} (out: {})", map_out.trim());
        assert!(mapped.is_some(), "drive letter not listed by subst after mapping");
        assert_eq!(std::fs::read(format!("{letter}:\\a.txt")).unwrap(), b"alpha version two");

        // 6. A file that appears on the phone while mapped shows up in the mirror on the next pass, visible through the drive letter.
        std::fs::write(src.join("c.txt"), b"gamma").unwrap();
        crate::services::adb::push(&adb, &serial, &src.join("c.txt"), &remote_dir).expect("push c");
        let n5 = sync_once(&adb, &serial, &remote_dir, &dest).expect("sync_once 5");
        let through_drive = std::fs::read(format!("{letter}:\\c.txt")).map(|b| String::from_utf8_lossy(&b).to_string());
        println!("sync pass 5 pulled {n5} file(s) while mapped; through {letter}: = {through_drive:?}");
        assert_eq!(n5, 1);
        assert_eq!(through_drive.as_deref().ok(), Some("gamma"));
        let unmap_out = run_subst(&subst_unmap_args(letter)).expect("subst unmap");
        println!("subst /D: {}", unmap_out.trim());
        assert!(!subst_entries().iter().any(|(c, _)| *c == letter), "drive letter still mapped after unmap");

        // Clean up the phone folder and temp files.
        for name in ["a.txt", "b.bin", "c.txt"] {
            let _ = crate::services::adb::remove(&adb, &serial, &crate::services::adb::remote_join(&remote_dir, name));
        }
        let _ = crate::services::adb::shell(&adb, &serial, &format!("rmdir {remote_dir}"));
        let _ = std::fs::remove_dir_all(&tmp);
        println!("mount auto-sync live pass done on {serial}");
    }

}
