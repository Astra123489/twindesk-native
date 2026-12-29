// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Apps page: list the Start menu shortcuts on this computer, search them and launch or reveal them.
use crate::app::TwinDeskApp;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Layout, RichText, Ui};
use std::path::{Path, PathBuf};

/// Recursively collect `.lnk` shortcuts under one Start menu Programs folder: (display name, path).
pub(crate) fn scan_start_menu_dir(dir: &Path, out: &mut Vec<(String, PathBuf)>, depth: usize) {
    if depth > 5 || out.len() > 2000 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            scan_start_menu_dir(&path, out, depth + 1);
        } else if path.extension().map(|x| x.eq_ignore_ascii_case("lnk")).unwrap_or(false) {
            let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| name.clone());
            let low = stem.to_lowercase();
            // Skip vendor uninstall/help shortcuts — they are noise in a launcher list.
            if low.contains("uninstall") || low.starts_with("readme") {
                continue;
            }
            out.push((stem, path));
        }
    }
}

/// Every Start menu shortcut for the current user and all users, deduplicated by name and sorted.
pub(crate) fn list_start_menu_apps() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        scan_start_menu_dir(&Path::new(&pd).join("Microsoft/Windows/Start Menu/Programs"), &mut out, 0);
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        scan_start_menu_dir(&Path::new(&ad).join("Microsoft/Windows/Start Menu/Programs"), &mut out, 0);
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then(a.1.cmp(&b.1)));
    let mut seen = std::collections::HashSet::new();
    out.retain(|(name, _)| seen.insert(name.to_lowercase()));
    out
}

impl TwinDeskApp {
    pub(crate) fn page_apps(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        if self.apps_list.is_empty() && !self.apps_scanned {
            self.apps_list = list_start_menu_apps().into_iter().map(|(n, path)| (n, path.to_string_lossy().to_string())).collect();
            self.apps_scanned = true;
        }
        let mut rescan = false;
        let mut launch: Option<String> = None;
        let mut reveal: Option<String> = None;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.apps.title"), Some(tr("ui.apps.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, tr("ui.apps.badge"), p.accent);
                    if theme::button(ui, &p, tr("ui.phone.refresh"), false, false).clicked() { rescan = true; }
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.apps_query).hint_text(tr("ui.apps.search_hint")).desired_width(240.0).margin(egui::Margin::symmetric(8, 6)));
                theme::badge(ui, &p, &self.apps_list.len().to_string(), p.faint);
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.apps_list.is_empty() {
                ui.label(RichText::new(tr("ui.apps.empty")).size(13.0).color(p.muted));
            }
            let q = self.apps_query.trim().to_lowercase();
            let mut shown = 0usize;
            for (name, path) in &self.apps_list {
                if !q.is_empty() && !name.to_lowercase().contains(&q) { continue; }
                shown += 1;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("▪").size(12.0).color(p.accent));
                    ui.add(egui::Label::new(RichText::new(name.clone()).size(12.5).color(p.text)).truncate());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::small_button(ui, &p, tr("ui.files.open")).clicked() { launch = Some(path.clone()); }
                        if theme::small_button(ui, &p, tr("ui.apps.show_folder")).clicked() { reveal = Some(path.clone()); }
                    });
                });
            }
            if shown == 0 && !self.apps_list.is_empty() {
                ui.label(RichText::new(tr("ui.apps.empty")).size(13.0).color(p.muted));
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.apps.notyet_title"), None);
            for key in ["ui.apps.notyet_1", "ui.apps.notyet_2", "ui.apps.notyet_3"] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("○").size(12.0).color(p.faint));
                    ui.add(egui::Label::new(RichText::new(tr(key)).size(12.5).color(p.muted)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if rescan {
            self.apps_list = list_start_menu_apps().into_iter().map(|(n, path)| (n, path.to_string_lossy().to_string())).collect();
            let msg = tr("ui.apps.count").replace("{}", &self.apps_list.len().to_string());
            self.toast(msg);
        }
        if let Some(path) = launch {
            match platform::open_external(&path) {
                Ok(_) => self.data.push_activity_key("general", "ui.act.app_launched", &[path.rsplit('\\').next().unwrap_or(&path)]),
                Err(e) => self.toast(format!("Could not launch the app: {e}")),
            }
        }
        if let Some(path) = reveal {
            platform::show_in_folder(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_menu_scan_finds_lnk_recursively_and_skips_noise() {
        let base = std::env::temp_dir().join(format!("tdn-apps-test-{}", std::process::id()));
        let sub = base.join("Vendor").join("Tool");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(base.join("Notepad.lnk"), b"x").unwrap();
        std::fs::write(sub.join("Widget.lnk"), b"x").unwrap();
        std::fs::write(sub.join("Uninstall Widget.lnk"), b"x").unwrap();
        std::fs::write(base.join("readme.txt"), b"x").unwrap();
        let mut out = Vec::new();
        scan_start_menu_dir(&base, &mut out, 0);
        let names: Vec<String> = out.iter().map(|(n, _)| n.clone()).collect();
        assert!(names.contains(&"Notepad".to_string()));
        assert!(names.contains(&"Widget".to_string()));
        assert!(!names.iter().any(|n| n.starts_with("Uninstall")));
        assert_eq!(names.len(), 2);
        let _ = std::fs::remove_dir_all(&base);
    }
}
