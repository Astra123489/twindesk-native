// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, Margin, RichText, Stroke, Ui, Vec2};

impl TwinDeskApp {
    pub(crate) fn page_clipboard(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let items: Vec<ClipItem> = self.data.clipboard.clone();
        let pinned = items.iter().filter(|c| c.pinned).count();
        let active = self.net.active();

        let subtitle = if let Some(a) = &active {
            if self.data.settings.clipboard_sync {
                tr("ui.clip.sub_connected_live").replace("{}", a.name.as_str())
            } else {
                tr("ui.clip.sub_connected_off").to_string()
            }
        } else {
            tr("ui.clip.sub_local").to_string()
        };
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.clip.title"), Some(subtitle.as_str()));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.clipboard_sync;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.clipboard_sync = on;
                        self.data.push_activity_key("clipboard", if on { "ui.act.clip_sync_on" } else { "ui.act.clip_sync_off" }, &[]);
                        self.save();
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &tr("ui.clip.items_badge").replace("{}", &items.len().to_string()), p.accent);
                theme::badge(ui, &p, &tr("ui.clip.pinned_badge").replace("{}", &pinned.to_string()), p.faint);
                theme::badge(ui, &p, &tr("ui.clip.images_badge").replace("{}", &items.iter().filter(|c| c.kind == "image").count().to_string()), p.faint);
                theme::badge(ui, &p, tr("ui.clip.badge_text"), p.good);
                theme::badge(ui, &p, if self.data.settings.clipboard_encrypt { tr("ui.clip.enc_on") } else { tr("ui.clip.enc_off") }, if self.data.settings.clipboard_encrypt { p.good } else { p.warn });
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
            theme::section_title(ui, &p, tr("ui.clip.recent_title"), Some(tr("ui.clip.recent_sub")));
            // Toolbar on its own wrapped row so longer translations wrap instead of widening the card.
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, &p, tr("ui.clip.clear_all"), false, true).clicked() {
                        clear_all = true;
                    }
                    if theme::button(ui, &p, tr("ui.clip.clear_unpinned"), false, false).clicked() {
                        clear_unpinned = true;
                    }
                    if items.iter().any(|c| c.pinned) && theme::button(ui, &p, tr("ui.clip.unpin_all"), false, false).clicked() {
                        unpin_all = true;
                    }
                    if !items.is_empty() && theme::button(ui, &p, tr("ui.clip.export"), false, false).clicked() {
                        export_clip = true;
                    }
                    if items.iter().any(|c| c.kind == "text") && theme::button(ui, &p, tr("ui.clip.copy_all_text"), false, false).clicked() {
                        copy_all_text = true;
                    }
                    if !items.is_empty() && theme::button(ui, &p, tr("ui.clip.copy_newest"), false, false).clicked() {
                        copy_newest = true;
                    }
                    if !items.is_empty() && theme::button(ui, &p, tr("ui.clip.copy_sources"), false, false).clicked() {
                        copy_sources = true;
                    }
                    if items.iter().any(|c| c.kind == "text") && theme::button(ui, &p, tr("ui.clip.copy_oldest"), false, false).clicked() {
                        copy_oldest = true;
                    }
                    if items.iter().any(|c| c.kind == "image") && theme::button(ui, &p, tr("ui.clip.clear_images"), false, false).clicked() {
                        clear_images = true;
                    }
                    if items.iter().any(|c| c.pinned && c.kind == "text") && theme::button(ui, &p, tr("ui.clip.copy_pinned"), false, false).clicked() {
                        copy_pinned = true;
                    }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.clip_query).hint_text(tr("ui.clip.search")).desired_width(320.0).margin(Margin::symmetric(10, 6)));
                if !self.clip_query.trim().is_empty() {
                    let q = self.clip_query.trim().to_lowercase();
                    let matches = items.iter().filter(|c| c.text.to_lowercase().contains(&q) || c.source.to_lowercase().contains(&q) || c.kind.contains(&q)).count();
                    ui.label(RichText::new(tr("ui.clip.match").replacen("{}", &matches.to_string(), 1).replacen("{}", &items.len().to_string(), 1)).size(11.5).color(p.muted));
                    if theme::small_button(ui, &p, tr("ui.clip.copy_results")).clicked() { copy_search = true; }
                    if theme::small_button(ui, &p, tr("ui.clip.clear")).clicked() { self.clip_query.clear(); }
                }
            });
            ui.add_space(4.0);
            if items.is_empty() {
                ui.add_space(44.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 22.0, p.accent_soft);
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "❐", FontId::new(18.0, egui::FontFamily::Proportional), p.accent);
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(RichText::new(tr("ui.clip.empty")).size(13.0).color(p.muted)).wrap());
                });
                ui.add_space(44.0);
            }
            let query = self.clip_query.trim().to_lowercase();
            egui::ScrollArea::vertical().id_salt("clip-scroll").max_height(440.0).show(ui, |ui| {
                let mut shown = 0usize;
                for (i, item) in items.iter().enumerate() {
                    if !query.is_empty() && !item.text.to_lowercase().contains(&query) && !item.source.to_lowercase().contains(&query) && !item.kind.contains(&query) {
                        continue;
                    }
                    shown += 1;
                    egui::Frame::new().fill(if item.pinned { p.accent_soft } else { p.card_hi }).stroke(Stroke::NONE).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if ui.add(egui::Button::new(RichText::new(if item.pinned { "★" } else { "☆" }).size(15.0).color(if item.pinned { p.warn } else { p.faint })).fill(Color32::TRANSPARENT).stroke(Stroke::NONE)).on_hover_text(if item.pinned { tr("ui.clip.unpin") } else { tr("ui.clip.pin") }).clicked() {
                                pin_idx = Some(i);
                            }
                            ui.vertical(|ui| {
                                ui.set_width((ui.available_width() - 150.0).max(120.0));
                                let preview: String = item.text.replace('\n', " ⏎ ").chars().take(180).collect();
                                ui.add(egui::Label::new(RichText::new(preview).size(13.0).color(p.text)).truncate());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{} · {}", item.source, crate::services::i18n_time::fmt_ago(&ui_lang, item.ts))).size(11.0).color(p.faint));
                                    if item.kind == "image" {
                                        if item.image_png.is_some() {
                                            ui.label(RichText::new(tr("ui.clip.image_replayable")).size(11.0).color(p.good));
                                        } else {
                                            ui.label(RichText::new(tr("ui.clip.image_live")).size(11.0).color(p.warn));
                                        }
                                    } else {
                                        ui.label(RichText::new(tr("ui.clip.chars").replace("{}", &item.text.chars().count().to_string())).size(11.0).color(p.faint));
                                    }
                                });
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if theme::button(ui, &p, tr("ui.clip.delete"), false, true).clicked() {
                                    del_idx = Some(i);
                                }
                                if item.kind == "image" && item.image_png.is_none() {
                                    theme::badge(ui, &p, tr("ui.clip.image_live_badge"), p.warn);
                                } else if theme::button(ui, &p, tr("ui.clip.copy"), true, false).clicked() {
                                    copy_idx = Some(i);
                                }
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
                if shown == 0 && !items.is_empty() {
                    ui.add(egui::Label::new(RichText::new(tr("ui.clip.no_match")).size(13.0).color(p.muted)).wrap());
                }
            });
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.clip.settings_title"), Some(tr("ui.clip.settings_sub")));
            ui.horizontal(|ui| {
                let mut auto = self.data.settings.clipboard_auto_apply;
                if theme::toggle(ui, &p, &mut auto, true) {
                    self.data.settings.clipboard_auto_apply = auto;
                    self.save();
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(tr("ui.clip.auto_title")).size(13.5).color(p.text));
                    ui.add(egui::Label::new(RichText::new(tr("ui.clip.auto_hint")).size(12.0).color(p.muted)).wrap());
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let mut enc = self.data.settings.clipboard_encrypt;
                if theme::toggle(ui, &p, &mut enc, true) {
                    self.data.settings.clipboard_encrypt = enc;
                    self.save();
                    self.toast(tr(if enc { "ui.toast.c_enc_on" } else { "ui.toast.c_enc_off" }).to_string());
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(tr("ui.clip.enc_title")).size(13.5).color(p.text));
                    ui.add(egui::Label::new(RichText::new(tr("ui.clip.enc_hint")).size(12.0).color(p.muted)).wrap());
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.clip.max_label")).size(13.0).color(p.muted));
                for kb in [16u32, 64, 256] {
                    let sel = self.data.settings.clipboard_max_kb == kb;
                    if theme::chip_enabled(ui, &p, &format!("{kb} KB"), sel, true).clicked() && !sel {
                        self.data.settings.clipboard_max_kb = kb;
                        self.save();
                    }
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.clip.max_hint")).size(11.5).color(p.faint)).wrap());
            });
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(tr("ui.clip.excluded")).size(13.0).color(p.muted));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.data.settings.clipboard_excluded).hint_text("keepass.exe, bitwarden.exe, …").desired_width(360.0).margin(Margin::symmetric(10, 6)));
                if resp.changed() {
                    self.save();
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.clip.excluded_hint")).size(11.5).color(p.faint)).wrap());
            });
            ui.add_space(4.0);
            ui.label(RichText::new(tr("ui.clip.history_file").replace("{}", &self.paths.data_file.display().to_string())).size(11.5).color(p.faint));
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
                                        self.data.push_activity_key("clipboard", "ui.act.image_from_history", &[&w.to_string(), &h.to_string()]);
                                        self.save();
                                        self.toast(tr("ui.toast.image_copied").to_string());
                                    }
                                    Err(e) => self.toast(tr("ui.toast.image_set_failed").replacen("{}", &e.to_string(), 1)),
                                }
                            }
                            None => self.toast(tr("ui.toast.image_decode_failed").to_string()),
                        }
                    }
                } else {
                    let text = item.text.clone();
                    self.copy_text(&text, true);
                    self.toast(tr("ui.toast.copied").to_string());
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
            self.toast(tr("ui.toast.unpinned_cleared").to_string());
        }
        if unpin_all {
            for c in &mut self.data.clipboard { c.pinned = false; }
            self.save();
            self.toast(tr("ui.toast.all_unpinned").to_string());
        }
        if clear_images {
            self.data.clipboard.retain(|c| c.kind != "image" || c.pinned);
            self.save();
            self.toast(tr("ui.toast.images_cleared").to_string());
        }
        if copy_search {
            let q = self.clip_query.trim().to_lowercase();
            let txt = items.iter().filter(|c| c.kind == "text" && (c.text.to_lowercase().contains(&q) || c.source.to_lowercase().contains(&q))).map(|c| c.text.clone()).collect::<Vec<_>>().join("\n\n");
            if txt.is_empty() { self.toast(tr("ui.toast.no_match").to_string()); } else { self.copy_text(&txt, false); self.toast(tr("ui.toast.matching_copied").to_string()); }
        }
        if copy_sources {
            let mut srcs: Vec<String> = items.iter().map(|c| c.source.clone()).collect();
            srcs.sort(); srcs.dedup();
            let txt = format!("{}", srcs.join(", "));
            self.copy_text(&txt, false);
            self.toast(tr("ui.toast.sources_copied").to_string());
        }
        if copy_oldest {
            if let Some(c) = items.iter().rev().find(|c| c.kind == "text") {
                let t = c.text.clone();
                self.copy_text(&t, false);
                self.toast(tr("ui.toast.oldest_copied").to_string());
            }
        }
        if copy_newest {
            if let Some(c) = items.first() {
                if c.kind == "text" { let t = c.text.clone(); self.copy_text(&t, false); self.toast(tr("ui.toast.newest_copied").to_string()); }
                else { self.toast(tr("ui.toast.newest_is_image").to_string()); }
            }
        }
        if copy_pinned {
            let joined = items.iter().filter(|c| c.pinned && c.kind == "text").map(|c| c.text.clone()).collect::<Vec<_>>().join("\n\n");
            if !joined.is_empty() { self.copy_text(&joined, false); self.toast(tr("ui.toast.pinned_copied").to_string()); }
        }
        if copy_all_text {
            let joined = items.iter().filter(|c| c.kind == "text").map(|c| c.text.clone()).collect::<Vec<_>>().join("\n\n");
            if !joined.is_empty() {
                self.copy_text(&joined, false);
                self.toast(tr("ui.toast.text_items_copied").replacen("{}", &items.iter().filter(|c| c.kind == "text").count().to_string(), 1));
            }
        }
        if export_clip {
            if let Some(path) = rfd::FileDialog::new().set_title("Export clipboard history").set_file_name("twindesk-clipboard.txt").add_filter("Text", &["txt"]).save_file() {
                let mut out = String::from("TwinDesk Native — clipboard history export\n\n");
                for c in &items {
                    out.push_str(&format!("[{}] {} ({}){}\n{}\n\n", fmt_datetime(c.ts), c.source, c.kind, if c.pinned { " [pinned]" } else { "" }, c.text));
                }
                match std::fs::write(&path, out) {
                    Ok(_) => self.toast(tr("ui.toast.history_exported").replacen("{}", &path.display().to_string(), 1)),
                    Err(e) => self.toast(tr("ui.toast.export_failed").replacen("{}", &e.to_string(), 1)),
                }
            }
        }
        if clear_all {
            self.data.clipboard.clear();
            self.save();
            self.toast(tr("ui.toast.history_cleared").to_string());
        }
    }
}
