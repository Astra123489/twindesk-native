// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// ReZume: hand off a link, file or window title to the connected computer. Explicit offers; the active
// browser tab's URL is read from the Chromium address bar (Chrome/Edge/Brave/Vivaldi/Opera). Full
// upstream UI Automation reading of arbitrary apps is still planned.
use crate::app::TwinDeskApp;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_rezume(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let active = self.net.active();
        let offer = self.data.rezume_offer.clone();
        let title = platform::foreground_window_title().unwrap_or_default();
        let fg_proc = platform::foreground_process_name().unwrap_or_default();
        // What would be shared: a copied http(s) link wins, then the active browser tab's URL
        // (Chromium address bar), then an existing local path, then the window title.
        let clip = self.data.clipboard.iter().find(|c| c.kind == "text").map(|c| c.text.trim().to_string()).unwrap_or_default();
        let browser_url = self.rezume_browser_url.clone();
        let mut from_browser = false;
        let (kind, value, label) = if clip.starts_with("http://") || clip.starts_with("https://") {
            ("link".to_string(), clip.clone(), if title.is_empty() { clip.clone() } else { title.clone() })
        } else if let Some(url) = browser_url {
            from_browser = true;
            ("link".to_string(), url.clone(), if title.is_empty() { url } else { title.clone() })
        } else if !clip.is_empty() && std::path::Path::new(&clip).exists() {
            let name = std::path::Path::new(&clip).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| clip.clone());
            ("file".to_string(), clip.clone(), name)
        } else if !title.is_empty() {
            ("title".to_string(), title.clone(), title.clone())
        } else {
            ("none".to_string(), String::new(), String::new())
        };
        let mut share = false;
        let mut capture_browser = false;
        let mut open_offer = false;
        let mut copy_offer = false;
        let mut dismiss = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.rezume.title"), Some(tr("ui.rezume.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.rezume_enabled;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.rezume_enabled = on;
                        self.net.set_rezume_enabled(on);
                        self.data.push_activity_key("rezume", if on { "ui.act.rezume_on" } else { "ui.act.rezume_off" }, &[]);
                        self.save();
                    }
                    ui.label(RichText::new(tr("ui.rezume.title")).size(12.5).color(p.text));
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut auto = self.data.settings.rezume_auto;
                if theme::toggle(ui, &p, &mut auto, self.data.settings.rezume_enabled) {
                    self.data.settings.rezume_auto = auto;
                    self.save();
                }
                ui.label(RichText::new(tr("ui.rezume.auto_offer")).size(12.5).color(if self.data.settings.rezume_enabled { p.text } else { p.faint }));
                ui.add(egui::Label::new(RichText::new(tr("ui.rezume.auto_offer_hint")).size(11.5).color(p.muted)).wrap());
            });
            ui.add_space(4.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.rezume.how_title")).size(12.5).color(p.text).strong());
                ui.add(egui::Label::new(RichText::new(tr("ui.rezume.how_body")).size(12.0).color(p.muted)).wrap());
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.rezume.now_title"), None);
            ui.horizontal_wrapped(|ui| {
                let (col, txt) = match kind.as_str() {
                    "link" => (p.accent, tr("ui.rezume.kind_link")),
                    "file" => (p.good, tr("ui.rezume.kind_file")),
                    "title" => (p.warn, tr("ui.rezume.kind_title")),
                    _ => (p.faint, tr("ui.rezume.kind_none")),
                };
                theme::badge(ui, &p, txt, col);
                if from_browser { theme::badge(ui, &p, tr("ui.rezume.kind_browser"), p.accent); }
                if !fg_proc.is_empty() { theme::badge(ui, &p, &format!("APP · {}", fg_proc.to_uppercase()), p.faint); }
            });
            ui.add_space(4.0);
            if kind == "none" {
                ui.add(egui::Label::new(RichText::new(tr("ui.rezume.nothing")).size(13.0).color(p.muted)).wrap());
            } else {
                ui.label(theme::strong(label.clone(), 15.0, p.text));
                ui.add(egui::Label::new(RichText::new(value.clone()).size(12.0).color(p.muted).monospace()).wrap());
                if from_browser {
                    ui.add(egui::Label::new(RichText::new(tr("ui.rezume.browser_hint")).size(11.5).color(p.faint)).wrap());
                } else if kind == "title" {
                    ui.add(egui::Label::new(RichText::new(tr("ui.rezume.title_hint")).size(11.5).color(p.faint)).wrap());
                }
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let enabled = active.is_some() && kind != "none" && self.data.settings.rezume_enabled;
                let label = if let Some(a) = &active { tr("ui.rezume.share_with").replace("{}", a.name.as_str()) } else { tr("ui.rezume.connect_to_share").to_string() };
                let btn = egui::Button::new(RichText::new(label).size(13.0).color(if enabled { p.on_accent } else { p.faint }).strong())
                    .fill(if enabled { p.accent } else { p.card_hi })
                    .stroke(if enabled { Stroke::NONE } else { Stroke::new(1.0, p.border) })
                    .corner_radius(CornerRadius::same(8))
                    .min_size(egui::vec2(0.0, 30.0));
                if ui.add_enabled(enabled, btn).clicked() {
                    share = true;
                }
                if kind != "none" && theme::button(ui, &p, tr("ui.rezume.copy_detected"), false, false).clicked() {
                    self.copy_text(&value, false);
                    self.toast(tr("ui.toast.rez_detected_copied").to_string());
                }
                if (kind == "link" || kind == "file") && theme::button(ui, &p, tr("ui.rezume.open_pc"), false, false).on_hover_text(tr("ui.rezume.open_pc")).clicked() {
                    if let Err(e) = platform::open_external(&value) {
                        self.toast(tr("ui.toast.rez_open_failed").replacen("{}", &e.to_string(), 1));
                    }
                }
                if theme::button(ui, &p, tr("ui.rezume.capture_btn"), false, false).on_hover_text(tr("ui.rezume.capture_hint")).clicked() {
                    capture_browser = true;
                }
                if active.is_some() && !self.data.settings.rezume_enabled {
                    ui.add(egui::Label::new(RichText::new(tr("ui.rezume.turn_on_first")).size(11.5).color(p.warn)).wrap());
                }
            });
            ui.add(egui::Label::new(RichText::new(tr("ui.rezume.capture_hint")).size(11.0).color(p.faint)).wrap());
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.rezume.offer_title"), Some(tr("ui.rezume.offer_subtitle")));
            match &offer {
                None => {
                    ui.add(egui::Label::new(RichText::new(tr("ui.rezume.no_offer")).size(13.0).color(p.muted)).wrap());
                }
                Some(o) => {
                    let (col, txt) = match o.kind.as_str() {
                        "link" => (p.accent, tr("ui.rezume.kind_link")),
                        "file" => (p.good, tr("ui.rezume.kind_file")),
                        _ => (p.warn, tr("ui.rezume.kind_title")),
                    };
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &p, txt, col);
                        theme::badge(ui, &p, &format!("FROM {}", o.from.to_uppercase()), p.faint);
                        ui.label(RichText::new(crate::services::i18n_time::fmt_ago(&ui_lang, o.ts)).size(11.5).color(p.faint));
                    });
                    ui.add_space(4.0);
                    ui.label(theme::strong(o.title.clone(), 15.0, p.text));
                    ui.add(egui::Label::new(RichText::new(o.value.clone()).size(12.0).color(p.muted).monospace()).wrap());
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if o.kind == "link" || o.kind == "file" {
                            if theme::button(ui, &p, tr("ui.rezume.open_here"), true, false).clicked() { open_offer = true; }
                        } else {
                            ui.label(RichText::new(tr("ui.rezume.title_info")).size(11.5).color(p.faint));
                        }
                        if !o.value.is_empty() && theme::button(ui, &p, tr("ui.rezume.copy"), false, false).clicked() { copy_offer = true; }
                        if theme::button(ui, &p, tr("ui.rezume.dismiss"), false, true).clicked() { dismiss = true; }
                    });
                }
            }
        });

        if capture_browser {
            let c = ui.ctx().clone();
            self.start_browser_capture(&c);
        }
        if share {
            if let Some(a) = &active {
                if self.net.send_rezume(&kind, &value, &label) {
                    self.data.push_activity_key("rezume", "ui.act.rezume_sent", &[&a.name, &label]);
                    self.save();
                    self.toast(tr("ui.toast.rez_offer_sent").replacen("{}", &a.name, 1));
                } else {
                    self.toast(tr("ui.toast.rez_offer_failed").to_string());
                }
            }
        }
        if open_offer {
            if let Some(o) = &offer {
                match platform::open_external(&o.value) {
                    Ok(_) => {
                        self.data.push_activity_key("rezume", "ui.act.rezume_opened", &[&o.title]);
                        self.save();
                    }
                    Err(e) => self.toast(e),
                }
            }
        }
        if copy_offer {
            if let Some(o) = &offer {
                let v = o.value.clone();
                self.copy_text(&v, false);
                self.toast(tr("ui.toast.rez_offer_copied").to_string());
            }
        }
        if dismiss {
            self.data.rezume_offer = None;
            self.save();
        }
        let _ = Color32::WHITE;
    }
}
