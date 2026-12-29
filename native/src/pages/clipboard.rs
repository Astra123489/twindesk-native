// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_clipboard(&mut self, ui: &mut Ui) {
        let p = self.p;
        let items: Vec<ClipItem> = self.data.clipboard.clone();
        let pinned = items.iter().filter(|c| c.pinned).count();
        let active = self.net.active();

        let subtitle = if let Some(a) = &active {
            if self.data.settings.clipboard_sync {
                format!("Live with {} — text is sent as you copy and pasted here when it arrives.", a.name)
            } else {
                "Connected, but clipboard sync is off.".to_string()
            }
        } else {
            "History works locally. Connect a native peer to sync text both ways.".to_string()
        };
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "Clipboard sync", Some(subtitle.as_str()));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.clipboard_sync;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.clipboard_sync = on;
                        self.data.push_activity("clipboard", if on { "Clipboard sync on" } else { "Clipboard sync off" });
                        self.save();
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &format!("{} ITEMS", items.len()), p.accent);
                theme::badge(ui, &p, &format!("{pinned} PINNED"), p.faint);
                theme::badge(ui, &p, &format!("{} IMAGES", items.iter().filter(|c| c.kind == "image").count()), p.faint);
                theme::badge(ui, &p, "TEXT + IMAGES · V0.2", p.good);
                theme::badge(ui, &p, if self.data.settings.clipboard_encrypt { "ENCRYPTED AT REST · DPAPI" } else { "PLAIN TEXT AT REST" }, if self.data.settings.clipboard_encrypt { p.good } else { p.warn });
            });
        });
        ui.add_space(12.0);

        let mut copy_idx: Option<usize> = None;
        let mut pin_idx: Option<usize> = None;
        let mut del_idx: Option<usize> = None;
        let mut clear_unpinned = false;
        let mut clear_all = false;
        let mut unpin_all = false;
        let mut export_clip = false;
        let mut copy_all_text = false;
        let mut copy_pinned = false;
        let mut copy_newest = false;
        let mut clear_images = false;
        let mut copy_oldest = false;
        let mut copy_search = false;
        let mut copy_sources = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, "Recent items", Some("Click copy to put an item back on the clipboard. Pinned items are never trimmed."));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::button(ui, &p, "Clear all", false, true).clicked() {
                        clear_all = true;
                    }
                    if theme::button(ui, &p, "Clear unpinned", false, false).clicked() {
                        clear_unpinned = true;
                    }
                    if items.iter().any(|c| c.pinned) && theme::button(ui, &p, "Unpin all", false, false).clicked() {
                        unpin_all = true;
                    }
                    if !items.is_empty() && theme::button(ui, &p, "Export…", false, false).clicked() {
                        export_clip = true;
                    }
                    if items.iter().any(|c| c.kind == "text") && theme::button(ui, &p, "Copy all text", false, false).clicked() {
                        copy_all_text = true;
                    }
                    if !items.is_empty() && theme::button(ui, &p, "Copy newest", false, false).clicked() {
                        copy_newest = true;
                    }
                    if !items.is_empty() && theme::button(ui, &p, "Copy sources", false, false).clicked() {
                        copy_sources = true;
                    }
                    if items.iter().any(|c| c.kind == "text") && theme::button(ui, &p, "Copy oldest", false, false).clicked() {
                        copy_oldest = true;
                    }
                    if items.iter().any(|c| c.kind == "image") && theme::button(ui, &p, "Clear images", false, false).clicked() {
                        clear_images = true;
                    }
                    if items.iter().any(|c| c.pinned && c.kind == "text") && theme::button(ui, &p, "Copy pinned", false, false).clicked() {
                        copy_pinned = true;
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.clip_query).hint_text("Search clipboard history by text or source…").desired_width(320.0).margin(Margin::symmetric(10, 6)));
                if !self.clip_query.trim().is_empty() {
                    let q = self.clip_query.trim().to_lowercase();
                    let matches = items.iter().filter(|c| c.text.to_lowercase().contains(&q) || c.source.to_lowercase().contains(&q) || c.kind.contains(&q)).count();
                    ui.label(RichText::new(format!("{matches} of {} match", items.len())).size(11.5).color(p.muted));
                    if theme::small_button(ui, &p, "Copy results").clicked() { copy_search = true; }
                    if theme::small_button(ui, &p, "Clear").clicked() { self.clip_query.clear(); }
                }
            });
            ui.add_space(4.0);
            if items.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new("Nothing copied yet. Copy some text in any app — it will appear here within half a second.").size(13.0).color(p.muted));
                ui.add_space(10.0);
            }
            let query = self.clip_query.trim().to_lowercase();
            egui::ScrollArea::vertical().id_salt("clip-scroll").max_height(440.0).show(ui, |ui| {
                let mut shown = 0usize;
                for (i, item) in items.iter().enumerate() {
                    if !query.is_empty() && !item.text.to_lowercase().contains(&query) && !item.source.to_lowercase().contains(&query) && !item.kind.contains(&query) {
                        continue;
                    }
                    shown += 1;
                    egui::Frame::new().fill(if item.pinned { p.accent_soft } else { p.inset }).stroke(Stroke::new(1.0, if item.pinned { p.accent.linear_multiply(0.5) } else { p.border })).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(10)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if ui.add(egui::Button::new(RichText::new(if item.pinned { "★" } else { "☆" }).size(15.0).color(if item.pinned { p.warn } else { p.faint })).fill(Color32::TRANSPARENT).stroke(Stroke::NONE)).on_hover_text(if item.pinned { "Unpin" } else { "Pin" }).clicked() {
                                pin_idx = Some(i);
                            }
                            ui.vertical(|ui| {
                                ui.set_width((ui.available_width() - 150.0).max(120.0));
                                let preview: String = item.text.replace('\n', " ⏎ ").chars().take(180).collect();
                                ui.add(egui::Label::new(RichText::new(preview).size(13.0).color(p.text)).truncate());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{} · {}", item.source, crate::services::i18n_time::fmt_ago(&self.data.settings.language, item.ts))).size(11.0).color(p.faint));
                                    if item.kind == "image" {
                                        if item.image_png.is_some() {
                                            ui.label(RichText::new("· image (replayable)").size(11.0).color(p.good));
                                        } else {
                                            ui.label(RichText::new("· image (live only)").size(11.0).color(p.warn));
                                        }
                                    } else {
                                        ui.label(RichText::new(format!("· {} chars", item.text.chars().count())).size(11.0).color(p.faint));
                                    }
                                });
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if theme::button(ui, &p, "Delete", false, true).clicked() {
                                    del_idx = Some(i);
                                }
                                if item.kind == "image" && item.image_png.is_none() {
                                    theme::badge(ui, &p, "IMAGE · LIVE ONLY", p.warn);
                                } else if theme::button(ui, &p, "Copy", true, false).clicked() {
                                    copy_idx = Some(i);
                                }
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
                if shown == 0 && !items.is_empty() {
                    ui.label(RichText::new("No clipboard items match that search.").size(13.0).color(p.muted));
                }
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Settings", Some("Images cross live (PNG, up to 10 MB) and are applied to the clipboard. The 5 most recent images up to 2 MB each are kept as PNG and can be copied back from the list; larger ones are live-only. Clipboard text, Drop messages, notifications and ReZume offers are encrypted at rest with Windows DPAPI by default; queue-while-away is still planned."));
            ui.horizontal(|ui| {
                let mut auto = self.data.settings.clipboard_auto_apply;
                if theme::toggle(ui, &p, &mut auto, true) {
                    self.data.settings.clipboard_auto_apply = auto;
                    self.save();
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new("Put received copies on the clipboard").size(13.5).color(p.text));
                    ui.label(RichText::new("When a connected computer sends text or an image, apply it here automatically (an echo guard prevents loops).").size(12.0).color(p.muted));
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let mut enc = self.data.settings.clipboard_encrypt;
                if theme::toggle(ui, &p, &mut enc, true) {
                    self.data.settings.clipboard_encrypt = enc;
                    self.save();
                    self.toast(if enc { "Clipboard history will be saved encrypted (Windows DPAPI)" } else { "Clipboard history will be saved as plain text" });
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new("Encrypt clipboard & message history at rest (Windows DPAPI)").size(13.5).color(p.text));
                    ui.label(RichText::new("Clipboard text, Drop messages, notification titles/bodies and the last ReZume offer are encrypted in data.json for your Windows user on this PC and decrypt automatically on load. Only the same Windows user on the same machine can read them — copying the profile to another PC or user leaves those entries unreadable.").size(12.0).color(p.muted));
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Largest text sent").size(13.0).color(p.muted));
                for kb in [16u32, 64, 256] {
                    let sel = self.data.settings.clipboard_max_kb == kb;
                    if ui.add(egui::Button::new(RichText::new(format!("{kb} KB")).size(12.0).color(if sel { p.on_accent } else { p.text }).strong()).fill(if sel { p.accent } else { p.card_hi }).stroke(if sel { Stroke::NONE } else { Stroke::new(1.0, p.border) }).corner_radius(CornerRadius::same(8)).min_size(egui::vec2(0.0, 26.0))).clicked() && !sel {
                        self.data.settings.clipboard_max_kb = kb;
                        self.save();
                    }
                }
                ui.label(RichText::new("Longer copies are skipped with an activity note.").size(11.5).color(p.faint));
            });
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("Leave out these apps").size(13.0).color(p.muted));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.data.settings.clipboard_excluded).hint_text("keepass.exe, bitwarden.exe, …").desired_width(360.0).margin(Margin::symmetric(10, 6)));
                if resp.changed() {
                    self.save();
                }
                ui.add(egui::Label::new(RichText::new("Process names, comma separated. Copies made while one of these is in front are skipped.").size(11.5).color(p.faint)).wrap());
            });
            ui.add_space(4.0);
            ui.label(RichText::new(format!("History file: {}", self.paths.data_file.display())).size(11.5).color(p.faint));
        });

        if let Some(i) = copy_idx {
            if let Some(item) = items.get(i) {
                if item.kind == "image" {
                    if let Some(hex) = &item.image_png {
                        match crate::net::hex_decode(hex).ok().and_then(|bytes| image::load_from_memory(&bytes).ok()) {
                            Some(dec) => {
                                let rgba = dec.to_rgba8();
                                let (w, h) = rgba.dimensions();
                                match self.clip.set_image(w as usize, h as usize, rgba.as_raw()) {
                                    Ok(_) => {
                                        self.data.push_activity("clipboard", format!("Image {w}×{h} copied from history"));
                                        self.save();
                                        self.toast("Image copied to clipboard");
                                    }
                                    Err(e) => self.toast(format!("Could not set image: {e}")),
                                }
                            }
                            None => self.toast("Stored image could not be decoded"),
                        }
                    }
                } else {
                    let text = item.text.clone();
                    self.copy_text(&text, true);
                    self.toast("Copied to clipboard");
                }
            }
        }
        if let Some(i) = pin_idx {
            if let Some(item) = self.data.clipboard.get_mut(i) {
                item.pinned = !item.pinned;
                self.save();
            }
        }
        if let Some(i) = del_idx {
            if i < self.data.clipboard.len() {
                self.data.clipboard.remove(i);
                self.save();
            }
        }
        if clear_unpinned {
            self.data.clipboard.retain(|c| c.pinned);
            self.save();
            self.toast("Unpinned items cleared");
        }
        if unpin_all {
            for c in &mut self.data.clipboard { c.pinned = false; }
            self.save();
            self.toast("All clipboard items unpinned");
        }
        if clear_images {
            self.data.clipboard.retain(|c| c.kind != "image" || c.pinned);
            self.save();
            self.toast("Clipboard images cleared (pinned kept)");
        }
        if copy_search {
            let q = self.clip_query.trim().to_lowercase();
            let txt = items.iter().filter(|c| c.kind == "text" && (c.text.to_lowercase().contains(&q) || c.source.to_lowercase().contains(&q))).map(|c| c.text.clone()).collect::<Vec<_>>().join("\n\n");
            if txt.is_empty() { self.toast("No matching text items"); } else { self.copy_text(&txt, false); self.toast("Matching items copied"); }
        }
        if copy_sources {
            let mut srcs: Vec<String> = items.iter().map(|c| c.source.clone()).collect();
            srcs.sort(); srcs.dedup();
            let txt = format!("{}", srcs.join(", "));
            self.copy_text(&txt, false);
            self.toast("Clipboard sources copied");
        }
        if copy_oldest {
            if let Some(c) = items.iter().rev().find(|c| c.kind == "text") {
                let t = c.text.clone();
                self.copy_text(&t, false);
                self.toast("Oldest text item copied");
            }
        }
        if copy_newest {
            if let Some(c) = items.first() {
                if c.kind == "text" { let t = c.text.clone(); self.copy_text(&t, false); self.toast("Newest item copied"); }
                else { self.toast("Newest item is an image — use its Copy button"); }
            }
        }
        if copy_pinned {
            let joined = items.iter().filter(|c| c.pinned && c.kind == "text").map(|c| c.text.clone()).collect::<Vec<_>>().join("\n\n");
            if !joined.is_empty() { self.copy_text(&joined, false); self.toast("Pinned text copied"); }
        }
        if copy_all_text {
            let joined = items.iter().filter(|c| c.kind == "text").map(|c| c.text.clone()).collect::<Vec<_>>().join("\n\n");
            if !joined.is_empty() {
                self.copy_text(&joined, false);
                self.toast(format!("{} text item(s) copied", items.iter().filter(|c| c.kind == "text").count()));
            }
        }
        if export_clip {
            if let Some(path) = rfd::FileDialog::new().set_title("Export clipboard history").set_file_name("twindesk-clipboard.txt").add_filter("Text", &["txt"]).save_file() {
                let mut out = String::from("TwinDesk Native — clipboard history export\n\n");
                for c in &items {
                    out.push_str(&format!("[{}] {} ({}){}\n{}\n\n", fmt_datetime(c.ts), c.source, c.kind, if c.pinned { " [pinned]" } else { "" }, c.text));
                }
                match std::fs::write(&path, out) {
                    Ok(_) => self.toast(format!("Clipboard history exported to {}", path.display())),
                    Err(e) => self.toast(format!("Export failed: {e}")),
                }
            }
        }
        if clear_all {
            self.data.clipboard.clear();
            self.save();
            self.toast("Clipboard history cleared");
        }
    }
}
