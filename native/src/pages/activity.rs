// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Activity page: one filterable timeline of everything TwinDesk did on this profile.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

/// Filter id -> activity kinds it includes (empty = everything).
pub(crate) const FILTERS: &[(&str, &[&str])] = &[
    ("all", &[]),
    ("files", &["files"]),
    ("clipboard", &["clipboard"]),
    ("drop", &["drop"]),
    ("screen", &["screen", "input"]),
    ("phone", &["phone", "rezume"]),
    ("mesh", &["multi", "connection", "web"]),
    ("api", &["api", "terminal"]),
    ("system", &["general", "notifications", "updates", "security", "warn"]),
];

/// True when an activity item passes the kind filter and the text search.
pub(crate) fn activity_matches(kind: &str, filter: &str, query: &str, text: &str) -> bool {
    let kinds = FILTERS.iter().find(|(id, _)| *id == filter).map(|(_, k)| *k).unwrap_or(&[]);
    let kind_ok = filter.is_empty() || filter == "all" || kinds.contains(&kind);
    let q = query.trim().to_lowercase();
    kind_ok && (q.is_empty() || text.to_lowercase().contains(&q) || kind.to_lowercase().contains(&q))
}

/// Escape one CSV field (RFC 4180 style): wrap in quotes when it contains a comma, quote or newline.
pub(crate) fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Build the CSV text for a list of activity items (header + one row per item).
pub(crate) fn activity_csv(items: &[ActivityItem]) -> String {
    let mut out = String::from("timestamp_ms,kind,text\n");
    for a in items {
        out.push_str(&format!("{},{},{}\n", a.ts, csv_field(&a.kind), csv_field(&a.text)));
    }
    out
}

fn kind_color(kind: &str, p: &crate::theme::Palette) -> Color32 {
    match kind {
        "files" => Color32::from_rgb(0x64, 0xd2, 0xff),
        "clipboard" => Color32::from_rgb(0x30, 0xb0, 0xc7),
        "drop" => p.accent,
        "screen" | "input" => Color32::from_rgb(0xbf, 0x5a, 0xf2),
        "phone" | "rezume" => Color32::from_rgb(0xff, 0x9f, 0x0a),
        "api" | "terminal" => Color32::from_rgb(0x30, 0xd1, 0x58),
        "multi" | "connection" | "web" => Color32::from_rgb(0x5e, 0x9b, 0xff),
        "warn" | "security" => p.warn,
        "updates" => Color32::from_rgb(0xff, 0x45, 0x3a),
        _ => p.muted,
    }
}

impl TwinDeskApp {
    pub(crate) fn page_activity(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let all: Vec<ActivityItem> = self.data.activity.clone();
        let filter = self.activity_filter.clone();
        let query = self.activity_query.clone();
        let shown: Vec<ActivityItem> = all.iter().filter(|a| activity_matches(&a.kind, &filter, &query, &a.text)).cloned().collect();
        let mut copy_all = false;
        let mut copy_shown = false;
        let mut export_csv = false;
        let mut clear = false;
        let mut cancel_clear = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.activity.title"), Some(tr("ui.activity.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    theme::badge(ui, &p, &tr("ui.activity.badge_count").replace("{}", &all.len().to_string()), p.accent);
                    theme::badge(ui, &p, &tr("ui.activity.badge_shown").replace("{}", &shown.len().to_string()), p.faint);
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, tr("ui.activity.copy_all"), false, false).clicked() { copy_all = true; }
                if theme::button(ui, &p, tr("ui.activity.copy_shown"), false, false).clicked() { copy_shown = true; }
                if theme::button(ui, &p, tr("ui.activity.export_csv"), false, false).clicked() { export_csv = true; }
                if self.activity_clear_confirm {
                    if theme::button(ui, &p, tr("ui.activity.confirm_clear"), false, true).clicked() { clear = true; }
                    if theme::button(ui, &p, tr("ui.files.cancel"), false, false).clicked() { cancel_clear = true; }
                } else if theme::button(ui, &p, tr("ui.activity.clear"), false, false).clicked() {
                    self.activity_clear_confirm = true;
                    self.toast("Press Confirm clear to delete all activity");
                }
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (id, key) in [
                    ("all", "ui.activity.filter_all"), ("files", "ui.activity.filter_files"), ("clipboard", "ui.activity.filter_clipboard"),
                    ("drop", "ui.activity.filter_drop"), ("screen", "ui.activity.filter_screen"), ("phone", "ui.activity.filter_phone"),
                    ("mesh", "ui.activity.filter_mesh"), ("api", "ui.activity.filter_api"), ("system", "ui.activity.filter_system"),
                ] {
                    let sel = filter == id || (id == "all" && filter.is_empty());
                    let btn = egui::Button::new(RichText::new(tr(key)).size(12.0).color(if sel { p.on_accent } else { p.text }).strong())
                        .fill(if sel { p.accent } else { p.card_hi })
                        .stroke(if sel { Stroke::NONE } else { Stroke::new(1.0, p.border) })
                        .corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 26.0));
                    if ui.add(btn).clicked() && !sel {
                        self.activity_filter = id.to_string();
                    }
                }
                ui.add_space(6.0);
                ui.add(egui::TextEdit::singleline(&mut self.activity_query).hint_text(tr("ui.activity.search_hint")).desired_width(220.0).margin(Margin::symmetric(8, 6)));
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if all.is_empty() {
                ui.label(RichText::new(tr("ui.activity.empty")).size(13.0).color(p.muted));
            } else if shown.is_empty() {
                ui.label(RichText::new(tr("ui.activity.empty_filtered")).size(13.0).color(p.muted));
            }
            for a in &shown {
                let col = kind_color(&a.kind, &p);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, col);
                    ui.label(RichText::new(fmt_time(a.ts)).size(11.0).color(p.faint).monospace());
                    ui.label(RichText::new(a.kind.clone()).size(10.5).color(col).strong());
                    ui.add(egui::Label::new(RichText::new(a.display(&ui_lang)).size(12.5).color(p.text)).wrap());
                });
                ui.add_space(1.0);
            }
        });

        if cancel_clear {
            self.activity_clear_confirm = false;
        }
        if clear {
            let n = self.data.activity.len();
            self.data.activity.clear();
            self.save();
            self.activity_clear_confirm = false;
            self.toast(format!("Activity cleared ({n} events)"));
        }
        if copy_all {
            let txt = all.iter().map(|a| format!("[{}] {} — {}", fmt_time(a.ts), a.kind, a.text)).collect::<Vec<_>>().join("\n");
            if txt.is_empty() { self.toast("No activity to copy"); } else { self.copy_text(&txt, false); self.toast(format!("{} activity event(s) copied", all.len())); }
        }
        if copy_shown {
            let txt = shown.iter().map(|a| format!("[{}] {} — {}", fmt_time(a.ts), a.kind, a.text)).collect::<Vec<_>>().join("\n");
            if txt.is_empty() { self.toast("Nothing matches the current filter"); } else { self.copy_text(&txt, false); self.toast(format!("{} shown event(s) copied", shown.len())); }
        }
        if export_csv {
            let csv = activity_csv(&shown);
            if let Some(dest) = rfd::FileDialog::new().set_title("Export activity as CSV").add_filter("CSV", &["csv"]).set_file_name("twindesk-activity.csv").save_file() {
                match std::fs::write(&dest, csv) {
                    Ok(_) => self.toast(format!("Exported {} event(s) to {}", shown.len(), dest.display())),
                    Err(e) => self.toast(format!("Export failed: {e}")),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: &str, text: &str) -> ActivityItem {
        ActivityItem { ts: 1_700_000_000_000, kind: kind.into(), text: text.into(), key: String::new(), args: Vec::new() }
    }

    #[test]
    fn activity_filter_and_search_match_expected_kinds() {
        assert!(activity_matches("files", "all", "", "Sent a.txt"));
        assert!(activity_matches("files", "files", "", "Sent a.txt"));
        assert!(!activity_matches("clipboard", "files", "", "Copied text"));
        assert!(activity_matches("input", "screen", "", "Remote click"));
        assert!(activity_matches("rezume", "phone", "", "Handed off"));
        assert!(activity_matches("web", "mesh", "", "Web upload"));
        assert!(activity_matches("terminal", "api", "", "Ran ls"));
        assert!(activity_matches("warn", "system", "", "Low memory"));
        assert!(activity_matches("files", "all", "  A.TXT ", "Sent a.txt"));
        assert!(activity_matches("clipboard", "all", "clip", "Copied text"));
        assert!(!activity_matches("files", "all", "zzz", "Sent a.txt"));
        assert!(!activity_matches("files", "clipboard", "a.txt", "Sent a.txt"));
    }

    #[test]
    fn activity_csv_escapes_commas_quotes_and_newlines() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field("line1\nline2"), "\"line1\nline2\"");
        let csv = activity_csv(&[item("files", "Sent a.txt"), item("clipboard", "Copied \"x\", y")]);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines[0], "timestamp_ms,kind,text");
        assert_eq!(lines[1], "1700000000000,files,Sent a.txt");
        assert_eq!(lines[2], "1700000000000,clipboard,\"Copied \"\"x\"\", y\"");
    }
}
