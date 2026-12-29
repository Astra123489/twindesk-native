// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// ReZume: hand off a link, file or window title to the connected computer. Native v0.3.3 offers are explicit;
// full upstream UI Automation / browser-tab reading is still planned.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_rezume(&mut self, ui: &mut Ui) {
        let p = self.p;
        let active = self.net.active();
        let offer = self.data.rezume_offer.clone();
        let title = platform::foreground_window_title().unwrap_or_default();
        let fg_proc = platform::foreground_process_name().unwrap_or_default();
        // What would be shared: a copied http(s) link wins, then an existing local path, then the window title.
        let clip = self.data.clipboard.iter().find(|c| c.kind == "text").map(|c| c.text.trim().to_string()).unwrap_or_default();
        let (kind, value, label) = if clip.starts_with("http://") || clip.starts_with("https://") {
            ("link".to_string(), clip.clone(), if title.is_empty() { clip.clone() } else { title.clone() })
        } else if !clip.is_empty() && std::path::Path::new(&clip).exists() {
            let name = std::path::Path::new(&clip).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| clip.clone());
            ("file".to_string(), clip.clone(), name)
        } else if !title.is_empty() {
            ("title".to_string(), title.clone(), title.clone())
        } else {
            ("none".to_string(), String::new(), String::new())
        };
        let mut share = false;
        let mut open_offer = false;
        let mut copy_offer = false;
        let mut dismiss = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "ReZume", Some("Pick up where you left off on the other computer. Off by default — nothing is read or sent until you turn it on."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.rezume_enabled;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.rezume_enabled = on;
                        self.net.set_rezume_enabled(on);
                        self.data.push_activity("rezume", if on { "ReZume on" } else { "ReZume off" });
                        self.save();
                    }
                    ui.label(RichText::new("ReZume").size(12.5).color(p.text));
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let mut auto = self.data.settings.rezume_auto;
                if theme::toggle(ui, &p, &mut auto, self.data.settings.rezume_enabled) {
                    self.data.settings.rezume_auto = auto;
                    self.save();
                }
                ui.label(RichText::new("Auto-offer copied links & files").size(12.5).color(if self.data.settings.rezume_enabled { p.text } else { p.faint }));
                ui.label(RichText::new("When a computer is connected, copying an http/https link offers it automatically. Off by default; turn ReZume on first.").size(11.5).color(p.muted));
            });
            ui.add_space(4.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("How the native handoff works").size(12.5).color(p.text).strong());
                ui.label(RichText::new("Share sends one explicit offer: a copied http/https link, else a copied existing file path, else this window's title. With Auto-offer copied links & files on, copying a link sends it automatically. Only the last offer is kept, and the other side must click Open here (links and existing files only). Automatic browser-tab/document detection with UI Automation is still planned.").size(12.0).color(p.muted));
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "What I'm doing now", None);
            ui.horizontal_wrapped(|ui| {
                let (col, txt) = match kind.as_str() {
                    "link" => (p.accent, "LINK"),
                    "file" => (p.good, "FILE"),
                    "title" => (p.warn, "WINDOW TITLE"),
                    _ => (p.faint, "NOTHING"),
                };
                theme::badge(ui, &p, txt, col);
                if !fg_proc.is_empty() { theme::badge(ui, &p, &format!("APP · {}", fg_proc.to_uppercase()), p.faint); }
            });
            ui.add_space(4.0);
            if kind == "none" {
                ui.label(RichText::new("Nothing to share yet. Copy a link or a file path, or focus a window, then come back.").size(13.0).color(p.muted));
            } else {
                ui.label(theme::strong(label.clone(), 15.0, p.text));
                ui.add(egui::Label::new(RichText::new(value.clone()).size(12.0).color(p.muted).monospace()).wrap());
                if kind == "title" {
                    ui.label(RichText::new("A window title cannot be opened on the other computer — it is shown as a hint. Copy a link or file path to hand something openable over.").size(11.5).color(p.faint));
                }
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let enabled = active.is_some() && kind != "none" && self.data.settings.rezume_enabled;
                let label = if let Some(a) = &active { format!("Share with {}", a.name) } else { "Connect a computer to share".to_string() };
                let btn = egui::Button::new(RichText::new(label).size(13.0).color(if enabled { p.on_accent } else { p.faint }).strong())
                    .fill(if enabled { p.accent } else { p.card_hi })
                    .stroke(if enabled { Stroke::NONE } else { Stroke::new(1.0, p.border) })
                    .corner_radius(CornerRadius::same(8))
                    .min_size(egui::vec2(0.0, 30.0));
                if ui.add_enabled(enabled, btn).clicked() {
                    share = true;
                }
                if kind != "none" && theme::button(ui, &p, "Copy detected", false, false).clicked() {
                    self.copy_text(&value, false);
                    self.toast("Detected item copied");
                }
                if (kind == "link" || kind == "file") && theme::button(ui, &p, "Open on this PC", false, false).on_hover_text("Open the detected link or file on this computer").clicked() {
                    if let Err(e) = platform::open_external(&value) {
                        self.toast(format!("Could not open: {e}"));
                    }
                }
                if active.is_some() && !self.data.settings.rezume_enabled {
                    ui.label(RichText::new("Turn ReZume on above first.").size(11.5).color(p.warn));
                }
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Offer from the other computer", Some("The newest ReZume offer received on this profile."));
            match &offer {
                None => {
                    ui.label(RichText::new("No offer yet. On the other computer, copy a link or file and press Share on its ReZume page.").size(13.0).color(p.muted));
                }
                Some(o) => {
                    let (col, txt) = match o.kind.as_str() {
                        "link" => (p.accent, "LINK"),
                        "file" => (p.good, "FILE"),
                        _ => (p.warn, "WINDOW TITLE"),
                    };
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &p, txt, col);
                        theme::badge(ui, &p, &format!("FROM {}", o.from.to_uppercase()), p.faint);
                        ui.label(RichText::new(format!("{} ago", fmt_ago(o.ts))).size(11.5).color(p.faint));
                    });
                    ui.add_space(4.0);
                    ui.label(theme::strong(o.title.clone(), 15.0, p.text));
                    ui.add(egui::Label::new(RichText::new(o.value.clone()).size(12.0).color(p.muted).monospace()).wrap());
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if o.kind == "link" || o.kind == "file" {
                            if theme::button(ui, &p, "Open here", true, false).clicked() { open_offer = true; }
                        } else {
                            ui.label(RichText::new("Titles are informational only.").size(11.5).color(p.faint));
                        }
                        if !o.value.is_empty() && theme::button(ui, &p, "Copy", false, false).clicked() { copy_offer = true; }
                        if theme::button(ui, &p, "Dismiss", false, true).clicked() { dismiss = true; }
                    });
                }
            }
        });

        if share {
            if let Some(a) = &active {
                if self.net.send_rezume(&kind, &value, &label) {
                    self.data.push_activity("rezume", format!("ReZume offer sent to {}: {label}", a.name));
                    self.save();
                    self.toast(format!("ReZume offer sent to {}", a.name));
                } else {
                    self.toast("Could not send the ReZume offer");
                }
            }
        }
        if open_offer {
            if let Some(o) = &offer {
                match platform::open_external(&o.value) {
                    Ok(_) => {
                        self.data.push_activity("rezume", format!("Opened ReZume offer: {}", o.title));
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
                self.toast("Offer copied to clipboard");
            }
        }
        if dismiss {
            self.data.rezume_offer = None;
            self.save();
        }
        let _ = Color32::WHITE;
    }
}
