// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Home card deck: cards can be reordered and shown/hidden (Customize Home, Ctrl+E), persisted in settings.
use crate::app::{TwinDeskApp, ELECTRON_BASELINE_WS_MB};
use crate::catalog::PAGES;
use crate::model::*;
use crate::pages::Page;
use crate::theme;
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, Margin, RichText, Stroke, Ui, Vec2};

enum HomeAct {
    Up(String),
    Down(String),
    Toggle(String),
    Reset,
}

fn card_label(id: &str) -> &'static str {
    match id {
        "hero" => "This computer & live memory",
        "stats" => "Quick stats",
        "actions" => "Quick actions",
        "peers" => "Paired & nearby",
        "coverage" => "Native coverage",
        "activity" => "Recent activity",
        _ => "Card",
    }
}

impl TwinDeskApp {
    pub(crate) fn page_home(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let cards = if self.data.settings.home_cards.is_empty() { default_home_cards() } else { self.data.settings.home_cards.clone() };
        let hidden = self.data.settings.home_hidden.clone();
        let mut act: Option<HomeAct> = None;

        // Edit mode only: reorder/hide toolbar. Outside edit mode Home stays as quiet as Electron's
        // (the Quick actions card carries the "Customize Home" link).
        if self.home_edit {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Use ↑ ↓ to move a card, Hide/Show to toggle it. Saved automatically.").size(12.0).color(p.muted));
                let rest = ui.available_width();
                ui.allocate_ui_with_layout(Vec2::new(rest.max(0.0), 28.0), Layout::right_to_left(Align::Center), |ui| {
                    if theme::small_button(ui, &p, "Done").clicked() {
                        self.home_edit = false;
                    }
                    if theme::small_button(ui, &p, "Reset layout").clicked() {
                        act = Some(HomeAct::Reset);
                    }
                });
            });
            ui.add_space(12.0);
        }

        let total = cards.len();
        for (idx, id) in cards.iter().enumerate() {
            let is_hidden = hidden.contains(id);
            if self.home_edit {
                egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(9)).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{}", idx + 1)).size(11.0).color(p.faint).strong());
                        ui.label(theme::strong(card_label(id), 12.5, if is_hidden { p.muted } else { p.text }));
                        if is_hidden {
                            theme::badge(ui, &p, "HIDDEN", p.warn);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::small_button(ui, &p, if is_hidden { "Show" } else { "Hide" }).clicked() {
                                act = Some(HomeAct::Toggle(id.clone()));
                            }
                            if ui.add_enabled(idx + 1 < total, egui::Button::new(RichText::new("↓").size(13.0).color(p.text)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(6)).min_size(Vec2::splat(26.0))).clicked() {
                                act = Some(HomeAct::Down(id.clone()));
                            }
                            if ui.add_enabled(idx > 0, egui::Button::new(RichText::new("↑").size(13.0).color(p.text)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(6)).min_size(Vec2::splat(26.0))).clicked() {
                                act = Some(HomeAct::Up(id.clone()));
                            }
                        });
                    });
                });
                ui.add_space(6.0);
                if is_hidden {
                    continue;
                }
            } else if is_hidden {
                continue;
            }
            self.home_render_card(ui, id);
            ui.add_space(16.0);
        }

        if self.home_edit && hidden.len() >= total {
            theme::card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("ui.home.all_hidden")).size(13.5).color(p.text));
                if theme::button(ui, &p, "Restore default cards", true, false).clicked() {
                    act = Some(HomeAct::Reset);
                }
            });
        }

        if let Some(a) = act {
            match a {
                HomeAct::Up(id) => {
                    if let Some(i) = self.data.settings.home_cards.iter().position(|x| x == &id) {
                        if i > 0 {
                            self.data.settings.home_cards.swap(i - 1, i);
                        }
                    }
                }
                HomeAct::Down(id) => {
                    if let Some(i) = self.data.settings.home_cards.iter().position(|x| x == &id) {
                        if i + 1 < self.data.settings.home_cards.len() {
                            self.data.settings.home_cards.swap(i, i + 1);
                        }
                    }
                }
                HomeAct::Toggle(id) => {
                    if let Some(i) = self.data.settings.home_hidden.iter().position(|x| x == &id) {
                        self.data.settings.home_hidden.remove(i);
                    } else {
                        self.data.settings.home_hidden.push(id);
                    }
                }
                HomeAct::Reset => {
                    self.data.settings.home_cards = default_home_cards();
                    self.data.settings.home_hidden.clear();
                }
            }
            self.save();
        }
    }

    fn home_render_card(&mut self, ui: &mut Ui, id: &str) {
        match id {
            "hero" => self.home_card_hero(ui),
            "stats" => self.home_card_stats(ui),
            "actions" => self.home_card_actions(ui),
            "peers" => self.home_card_peers(ui),
            "coverage" => self.home_card_coverage(ui),
            "activity" => self.home_card_activity(ui),
            _ => {}
        }
    }

    fn home_card_hero(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ws_mb = self.mem.working_set as f64 / 1_048_576.0;
        let priv_mb = self.mem.private_bytes as f64 / 1_048_576.0;
        let active = self.net.active();
        let own_port = self.net.own_port();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let total_w = ui.available_width();
            let top = ui.cursor().top();
            let right = ui.max_rect().right();
            let facts_w = 186.0;
            // Left: monitor drawing + device name, status and Electron-style actions.
            ui.allocate_ui_with_layout(Vec2::new((total_w - facts_w - 20.0).max(240.0), 118.0), Layout::top_down(Align::LEFT), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::new(92.0, 82.0), egui::Sense::hover());
                    let screen = egui::Rect::from_min_size(r.min + egui::vec2(0.0, 2.0), Vec2::new(92.0, 60.0));
                    let glass = theme::lerp_color(p.card, p.accent_raw, 0.22);
                    ui.painter().rect_filled(screen, CornerRadius::same(7), glass);
                    ui.painter().rect_stroke(screen, CornerRadius::same(7), Stroke::new(2.0, p.text.gamma_multiply(0.85)), egui::StrokeKind::Inside);
                    let cx = screen.center().x;
                    ui.painter().rect_filled(egui::Rect::from_center_size(egui::pos2(cx, screen.bottom() + 3.0), Vec2::new(8.0, 7.0)), CornerRadius::same(2), p.text.gamma_multiply(0.85));
                    ui.painter().rect_filled(egui::Rect::from_center_size(egui::pos2(cx, screen.bottom() + 9.0), Vec2::new(24.0, 4.0)), CornerRadius::same(2), p.text.gamma_multiply(0.85));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(theme::strong(self.data.settings.device_name.clone(), 21.0, p.text));
                        let (dot, status) = if let Some(a) = &active {
                            (p.good, format!("Connected · {} · {}:{}", a.name, a.address, own_port))
                        } else if self.allow_pairing {
                            (p.warn, "Pairing mode is on — enter the code on the other computer".to_string())
                        } else {
                            (p.faint, "Not paired · Windows PC".to_string())
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (d, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                            ui.painter().circle_filled(d.center(), 3.5, dot);
                            ui.label(RichText::new(status).size(12.5).color(p.muted));
                        });
                        ui.add_space(2.0);
                        ui.label(RichText::new(format!("Windows PC · {}:{} · {}", self.last_ip, own_port, self.paths.profile)).size(11.5).color(p.faint));
                    });
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let pair_label = if self.allow_pairing { "Stop pairing" } else { "Allow pairing" };
                    if theme::button(ui, &p, pair_label, true, false).clicked() {
                        if self.allow_pairing { self.allow_pairing_off() } else { self.allow_pairing_on(); }
                    }
                    if theme::button(ui, &p, "Copy address", false, false).clicked() {
                        self.copy_address();
                    }
                    if theme::button(ui, &p, "Open Received", false, false).clicked() {
                        let d = self.paths.received_dir(&self.data);
                        crate::store::open_folder(&d);
                    }
                    if theme::button(ui, &p, "Details", false, false).clicked() {
                        self.page = Page::Connection;
                    }
                });
            });
            // Right: the facts column (Address / Link / TwinDesk / Memory), like Electron's device card.
            let facts_rect = egui::Rect::from_min_size(egui::pos2(right - facts_w, top), Vec2::new(facts_w, 118.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(facts_rect).layout(Layout::top_down(Align::LEFT)), |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let fact = |ui: &mut Ui, label: &str, value: String| {
                    ui.label(RichText::new(label).size(10.5).color(p.faint).strong());
                    ui.add(egui::Label::new(RichText::new(value).size(12.5).color(p.text)).wrap());
                    ui.add_space(5.0);
                };
                fact(ui, "ADDRESS", format!("{}:{}", self.last_ip, own_port));
                fact(ui, "LINK", if active.is_some() { "Connected".to_string() } else if self.allow_pairing { "Pairing".to_string() } else { "LAN · not connected".to_string() });
                fact(ui, "TWINDESK", format!("v{} · Native · {} private", crate::app::VERSION, format!("{priv_mb:.1} MB")));
                ui.label(RichText::new("MEMORY").size(10.5).color(p.faint).strong());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new(format!("{ws_mb:.0} MB")).size(12.5).color(p.text).strong());
                    let pct = (1.0 - ws_mb / ELECTRON_BASELINE_WS_MB).clamp(0.0, 1.0) * 100.0;
                    ui.label(RichText::new(format!("{pct:.0}% under Electron")).size(11.0).color(p.good));
                });
                theme::progress_bar(ui, &p, (ws_mb / ELECTRON_BASELINE_WS_MB) as f32, facts_w, p.good);
            });
        });
    }

    fn home_card_stats(&mut self, ui: &mut Ui) {
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let p = self.p;
        let active = self.net.active();
        let active_count = self.net.actives().len();
        let paired = self.net.paired();
        let clip_count = self.data.clipboard.len();
        let pinned = self.data.clipboard.iter().filter(|c| c.pinned).count();
        let images = self.data.clipboard.iter().filter(|c| c.kind == "image").count();
        let transfers_active = self.data.transfers.iter().filter(|t| t.status == "sending" || t.status == "queued").count();
        let transfers_done = self.data.transfers.iter().filter(|t| t.status == "done").count();
        let unread = self.data.unread_notifications();
        ui.columns(3, |cols| {
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(crate::services::i18n_ui::tr(&self.data.settings.language, "ui.home.connected_device").to_uppercase()).size(10.5).color(p.faint).strong());
                ui.add_space(4.0);
                ui.label(theme::strong(active.as_ref().map(|a| a.name.clone()).unwrap_or_else(|| "No device".into()), 20.0, p.text));
                ui.label(RichText::new(if active_count > 1 { format!("{active_count} connected · {} paired · native v1", paired.len()) } else if active.is_some() { format!("{} paired · native v1", paired.len()) } else if paired.is_empty() { "Pair a computer in Connection".into() } else { format!("{} paired, none connected", paired.len()) }).size(12.0).color(p.muted));
                ui.add_space(6.0);
                if theme::link_button(ui, &p, tr("ui.home.open_conn")).clicked() {
                    self.page = Page::Connection;
                }
            });
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(crate::services::i18n_ui::tr(&self.data.settings.language, "ui.home.clipboard_history").to_uppercase()).size(10.5).color(p.faint).strong());
                ui.add_space(4.0);
                ui.label(theme::strong(format!("{clip_count} items"), 20.0, p.text));
                ui.label(RichText::new(format!("{pinned} pinned · {images} images · text sync {}", if self.data.settings.clipboard_sync { "on" } else { "off" })).size(12.0).color(p.muted));
                ui.add_space(6.0);
                if theme::link_button(ui, &p, tr("ui.home.open_clip")).clicked() {
                    self.page = Page::Clipboard;
                }
            });
            theme::card_frame(&p).show(&mut cols[2], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(crate::services::i18n_ui::tr(&self.data.settings.language, "ui.home.files_events").to_uppercase()).size(10.5).color(p.faint).strong());
                ui.add_space(4.0);
                ui.label(theme::strong(format!("{transfers_done} transfers"), 20.0, p.text));
                ui.label(RichText::new(format!("{transfers_active} active · {unread} unread notifications")).size(12.0).color(p.muted));
                ui.add_space(6.0);
                if theme::link_button(ui, &p, tr("ui.home.open_files")).clicked() {
                    self.page = Page::Files;
                }
            });
        });
    }

    fn home_card_actions(&mut self, ui: &mut Ui) {
        let p = self.p;
        enum A { Pair, Copy, Received, Palette, Go(Page) }
        let actions: Vec<(&str, &str, A)> = vec![
            (if self.allow_pairing { "Stop pairing" } else { "Allow pairing" }, "connection", A::Pair),
            ("Copy address", "connection", A::Copy),
            ("Open Received folder", "files", A::Received),
            ("Command palette", "plugins", A::Palette),
            ("Explore features", "activity", A::Go(Page::Explore)),
            ("Open Web page", "web", A::Go(Page::Web)),
            ("Open Drop", "drop", A::Go(Page::Drop)),
            ("Open Terminal", "terminal", A::Go(Page::Terminal)),
            ("Open Mesh", "multi", A::Go(Page::Mesh)),
            ("Open ReZume", "rezume", A::Go(Page::Rezume)),
            ("Open Files", "files", A::Go(Page::Files)),
            ("Open Diagnostics", "plugins", A::Go(Page::Debug)),
            ("Open Devices", "display", A::Go(Page::Devices)),
            ("Open Settings", "settings", A::Go(Page::Settings)),
            ("Open Local API", "terminal", A::Go(Page::Api)),
            ("Open Keyboard", "keyboard", A::Go(Page::Keyboard)),
            ("Open Cursor & Input", "mouse", A::Go(Page::Cursor)),
            ("Open Deck", "deck", A::Go(Page::Deck)),
        ];
        let mut clicked: Option<A> = None;
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(theme::strong(crate::services::i18n_ui::tr(&self.data.settings.language, "ui.home.quick_actions"), 14.0, p.text));
                let rest = ui.available_width();
                ui.allocate_ui_with_layout(Vec2::new(rest.max(0.0), 24.0), Layout::right_to_left(Align::Center), |ui| {
                    if theme::link_button(ui, &p, "Customize Home").clicked() {
                        self.home_edit = !self.home_edit;
                    }
                });
            });
            ui.add_space(8.0);
            let gap = 10.0;
            let tile_w = ((ui.available_width() - gap * 3.0) / 4.0).max(96.0);
            for row in actions.chunks(4) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (label, icon, action) in row {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(tile_w, 92.0), egui::Sense::click());
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        let fill = if resp.hovered() { theme::lerp_color(p.card_hi, p.text, 0.04) } else { p.card_hi };
                        ui.painter().rect_filled(rect, CornerRadius::same(16), fill);
                        let icon_rect = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 34.0), Vec2::splat(32.0));
                        let tex = Page::all().into_iter().find(|pg| pg.nav_icon() == *icon).and_then(|pg| self.nav_icons.get(&pg));
                        if let Some(t) = tex {
                            ui.painter().image(t.id(), icon_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                        } else {
                            ui.painter().text(icon_rect.center(), egui::Align2::CENTER_CENTER, "•", FontId::new(22.0, egui::FontFamily::Proportional), p.accent);
                        }
                        ui.painter().text(egui::pos2(rect.center().x, rect.top() + 66.0), egui::Align2::CENTER_CENTER, *label, FontId::new(12.5, egui::FontFamily::Proportional), p.text);
                        if resp.has_focus() {
                            ui.painter().rect_stroke(rect, CornerRadius::same(16), Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
                        }
                        if resp.clicked() {
                            clicked = Some(match action {
                                A::Pair => A::Pair, A::Copy => A::Copy, A::Received => A::Received, A::Palette => A::Palette, A::Go(pg) => A::Go(*pg),
                            });
                        }
                    }
                });
                ui.add_space(gap);
            }
        });
        if let Some(a) = clicked {
            match a {
                A::Pair => {
                    if self.allow_pairing { self.allow_pairing_off() } else { self.allow_pairing_on(); self.page = Page::Connection; }
                }
                A::Copy => self.copy_address(),
                A::Received => {
                    let d = self.paths.received_dir(&self.data);
                    crate::store::open_folder(&d);
                }
                A::Palette => self.open_palette(),
                A::Go(pg) => self.page = pg,
            }
        }
    }

    fn home_card_peers(&mut self, ui: &mut Ui) {
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let p = self.p;
        let active = self.net.active();
        let paired = self.net.paired();
        let discovered = self.net.discovered();
        let mut connect_to: Option<String> = None;
        let mut disconnect = false;
        let mut pair_addr: Option<String> = None;
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&self.data.settings.language, "ui.home.paired_nearby"), Some("Native TwinDesk instances on this LAN. Upstream Electron, phone apps and browsers are not compatible yet."));
            if paired.is_empty() && discovered.is_empty() {
                ui.label(RichText::new(tr("ui.home.nothing")).size(13.0).color(p.muted));
            }
            for peer in paired.iter() {
                ui.horizontal(|ui| {
                    let is_active = active.as_ref().map(|a| a.id == peer.id).unwrap_or(false);
                    ui.label(RichText::new(if is_active { "●" } else { "○" }).size(13.0).color(if is_active { p.good } else { p.faint }));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(theme::strong(peer.name.clone(), 13.5, p.text));
                        ui.label(RichText::new(format!("{} · paired {}", peer.endpoint(), crate::services::i18n_time::fmt_ago(&self.data.settings.language, peer.paired_at))).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_active {
                            if theme::button(ui, &p, "Disconnect", false, true).clicked() {
                                disconnect = true;
                            }
                        } else if theme::button(ui, &p, "Connect", true, false).clicked() {
                            connect_to = Some(peer.endpoint());
                        }
                    });
                });
            }
            for d in discovered.iter().filter(|d| !paired.iter().any(|p| p.id == d.id)) {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◇").size(13.0).color(p.warn));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(theme::strong(d.name.clone(), 13.5, p.text));
                        ui.label(RichText::new(format!("Nearby · {}:{} · {}", d.address, d.tcp_port, if d.pairing { "pairing mode on" } else { "pairing off" })).size(11.5).color(p.muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, "Pair…", false, false).clicked() {
                            pair_addr = Some(format!("{}:{}", d.address, d.tcp_port));
                        }
                    });
                });
            }
        });
        if let Some(addr) = connect_to {
            self.connect_addr = addr;
            self.connect_code.clear();
            self.connect_msg = None;
            self.page = Page::Connection;
            self.toast(crate::services::i18n_ui::tr(&self.data.settings.language, "ui.toast.press_connect").to_string());
        }
        if let Some(addr) = pair_addr {
            self.connect_addr = addr;
            self.page = Page::Connection;
        }
        if disconnect {
            self.net.disconnect();
        }
    }

    fn home_card_coverage(&mut self, ui: &mut Ui) {
        let p = self.p;
        let working = PAGES.iter().filter(|x| x.status == "working").count();
        let partial = PAGES.iter().filter(|x| x.status == "partial").count();
        let planned = PAGES.iter().filter(|x| x.status == "planned").count();
        let total = PAGES.len();
        let pct = if total > 0 { (working + partial) as f32 / total as f32 * 100.0 } else { 0.0 };
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, crate::services::i18n_ui::tr(&self.data.settings.language, "ui.home.coverage"), Some("Upstream pages with a native equivalent today (working or partial). The vault holds the full inventory."));
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, &format!("{working} WORKING"), p.good);
                theme::badge(ui, &p, &format!("{partial} PARTIAL"), p.warn);
                theme::badge(ui, &p, &format!("{planned} PLANNED"), p.faint);
                theme::badge(ui, &p, &format!("{} PAGES", total), p.accent);
            });
            ui.add_space(4.0);
            theme::progress_bar(ui, &p, pct / 100.0, ui.available_width(), p.accent);
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, &p, "Open Explore", true, false).clicked() { self.page = Page::Explore; }
                if theme::button(ui, &p, "View roadmap", false, false).clicked() { self.page = Page::Roadmap; }
            });
        });
    }

    fn home_card_activity(&mut self, ui: &mut Ui) {
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let p = self.p;
        let activity: Vec<ActivityItem> = self.data.activity.iter().take(6).cloned().collect();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::section_title(ui, &p, crate::services::i18n_ui::tr(&self.data.settings.language, "ui.home.recent_activity"), None);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::link_button(ui, &p, tr("ui.home.view_all")).clicked() {
                        self.page = Page::Notifications;
                    }
                });
            });
            if activity.is_empty() {
                ui.label(RichText::new(tr("ui.home.no_activity")).size(13.0).color(p.muted));
            }
            for item in activity {
                ui.horizontal(|ui| {
                    let col = match item.kind.as_str() {
                        "connection" => p.accent, "clipboard" => Color32::from_rgb(0x30, 0xb0, 0xc7),
                        "files" => Color32::from_rgb(0x64, 0xd2, 0xff), "warn" => p.warn, _ => p.muted,
                    };
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.0, col);
                    ui.label(RichText::new(item.display(&ui_lang)).size(13.0).color(p.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(crate::services::i18n_time::fmt_ago(&self.data.settings.language, item.ts)).size(11.5).color(p.faint));
                    });
                });
            }
        });
    }
}
