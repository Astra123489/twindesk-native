// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// TwinDesk Web (basic): local HTTP companion with live status + Drop. Off by default.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::platform;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_web(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let port = self.web.as_ref().map(|w| w.port).unwrap_or(self.data.settings.web_port);
        let https = self.web.as_ref().map(|w| w.https).unwrap_or(self.data.settings.web_https);
        let scheme = if https { "https" } else { "http" };
        let token = self.data.settings.web_token.clone();
        let url = format!("{scheme}://{}:{}?k={}", self.last_ip, port, token);
        let requests = self.web.as_ref().map(|w| w.requests()).unwrap_or(0);
        let last_used = self.web.as_ref().map(|w| w.last_used()).unwrap_or_default();
        let active = self.net.active();
        let mut copy_url = false;
        let mut open_browser = false;
        let mut rotate_token = false;
        let mut add_client = false;
        let mut revoke_client: Option<usize> = None;
        let mut copy_client_url: Option<String> = None;
        let mut revoke_all_clients = false;
        let mut toggle_readonly: Option<usize> = None;
        let mut pair_new = false;
        let mut pair_cancel = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.web.title"), Some(tr("ui.web.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.web_enabled;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.web_enabled = on;
                        if let Some(w) = &self.web { w.set_enabled(on); }
                        self.data.push_activity_key("web", if on { "ui.act.web_on" } else { "ui.act.web_off" }, &[]);
                        self.save();
                    }
                    ui.label(RichText::new(tr("ui.web.web_access")).size(12.5).color(p.text));
                });
            });
            ui.add_space(4.0);
            if self.web.is_none() {
                ui.add(egui::Label::new(RichText::new(tr("ui.web.server_failed")).size(13.0).color(p.bad)).wrap());
            } else if !self.data.settings.web_enabled {
                ui.add(egui::Label::new(RichText::new(tr("ui.web.off_hint")).size(13.0).color(p.muted)).wrap());
            } else {
                ui.add(egui::Label::new(RichText::new(if active.is_some() { tr("ui.web.on_connected") } else { tr("ui.web.on_no_peer") }).size(13.0).color(p.text)).wrap());
            }
            ui.add_space(8.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr("ui.web.address_label")).size(10.5).color(p.faint).strong());
                        ui.label(RichText::new(url.clone()).size(20.0).color(p.text).strong().monospace());
                        let used_txt = last_used.get(&token).map(|t| tr("ui.web.last_used").replace("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, *t))).unwrap_or_else(|| tr("ui.web.never_used").to_string());
                        ui.label(RichText::new(tr("ui.web.primary_token").replace("{}", &used_txt)).size(11.0).color(p.faint));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, tr("ui.web.open_browser"), true, false).clicked() { open_browser = true; }
                        if theme::button(ui, &p, tr("ui.web.copy_url"), false, false).clicked() { copy_url = true; }
                        if theme::button(ui, &p, tr("ui.web.copy_health"), false, false).clicked() {
                            let h = format!("{scheme}://{}:{}/api/health?k={}", self.last_ip, port, self.data.settings.web_token);
                            self.copy_text(&h, false);
                            self.toast(tr("ui.toast.web_health_copied").to_string());
                        }
                        if theme::button(ui, &p, tr("ui.web.new_token"), false, false).on_hover_text(tr("ui.web.new_token_hint")).clicked() { rotate_token = true; }
                    });
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.web.web_port")).size(12.5).color(p.muted));
                let mut port_edit = self.data.settings.web_port as u32;
                if ui.add(egui::DragValue::new(&mut port_edit).range(1024..=65535).speed(1)).changed() {
                    self.data.settings.web_port = port_edit as u16;
                    self.save();
                }
                ui.label(RichText::new(tr("ui.web.running_on").replace("{}", &port.to_string())).size(11.5).color(p.faint));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let mut tls = self.data.settings.web_https;
                if theme::toggle(ui, &p, &mut tls, true) {
                    self.data.settings.web_https = tls;
                    self.save();
                    self.toast(tr("ui.toast.web_https_saved").to_string());
                }
                ui.label(RichText::new(tr("ui.web.https_label")).size(12.5).color(p.text));
                ui.add(egui::Label::new(RichText::new(if https { tr("ui.web.https_active") } else { tr("ui.web.https_plain") }).size(11.5).color(if https { p.good } else { p.warn })).wrap());
            });
            ui.add_space(4.0);
            ui.add_space(6.0);
            ui.label(RichText::new(tr("ui.web.named_tokens")).size(12.5).color(p.text).strong());
            ui.add(egui::Label::new(RichText::new(tr("ui.web.named_tokens_hint")).size(11.5).color(p.muted)).wrap());
            let clients = self.data.settings.web_clients.clone();
            for (i, c) in clients.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◍").size(13.0).color(p.accent));
                    ui.label(theme::strong(c.name.clone(), 12.5, p.text));
                    let used_c = last_used.get(&c.token).map(|t| tr("ui.web.last_used").replace("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, *t))).unwrap_or_else(|| tr("ui.web.never_used").to_string());
                    ui.label(RichText::new(tr("ui.web.token_meta").replacen("{}", &c.token.chars().take(4).collect::<String>(), 1).replacen("{}", &crate::services::i18n_time::fmt_ago(&ui_lang, c.created_at), 1).replacen("{}", &used_c, 1)).size(11.0).color(p.faint).monospace());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::small_button(ui, &p, tr("ui.web.revoke")).clicked() { revoke_client = Some(i); }
                        if theme::small_button(ui, &p, if c.read_only { tr("ui.web.allow_writes") } else { tr("ui.web.make_readonly") }).on_hover_text(tr("ui.web.readonly_hint")).clicked() { toggle_readonly = Some(i); }
                        if theme::small_button(ui, &p, tr("ui.web.copy_url")).clicked() {
                            copy_client_url = Some(format!("{scheme}://{}:{}?k={}", self.last_ip, port, c.token));
                        }
                        theme::badge(ui, &p, if c.read_only { tr("ui.web.badge_readonly") } else { tr("ui.web.badge_full") }, if c.read_only { p.warn } else { p.good });
                    });
                });
            }
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.web_client_name).hint_text(tr("ui.web.browser_name_hint")).desired_width(260.0).margin(Margin::symmetric(10, 6)));
                if theme::button(ui, &p, tr("ui.web.add_browser"), false, false).clicked() { add_client = true; }
                if !clients.is_empty() && theme::button(ui, &p, tr("ui.web.revoke_all"), false, true).clicked() { revoke_all_clients = true; }
            });
            ui.add_space(6.0);
            ui.label(RichText::new(tr("ui.web.pair_title")).size(12.5).color(p.text).strong());
            ui.add(egui::Label::new(RichText::new(tr("ui.web.pair_hint")).size(11.5).color(p.muted)).wrap());
            let pair_state = self.web.as_ref().and_then(|w| w.pair_code_state());
            let now = crate::model::now_ms();
            ui.horizontal(|ui| {
                match &pair_state {
                    Some((code, expires)) if *expires > now => {
                        ui.label(RichText::new(tr("ui.web.pair_code_label")).size(10.5).color(p.faint).strong());
                        ui.label(theme::strong(code.clone(), 22.0, p.accent).monospace());
                        ui.label(RichText::new(tr("ui.web.pair_expires").replace("{}", &((*expires - now + 999) / 1000).to_string())).size(11.5).color(p.warn));
                        if theme::button(ui, &p, tr("ui.web.pair_cancel"), false, false).clicked() { pair_cancel = true; }
                    }
                    _ => {
                        ui.label(RichText::new(tr("ui.web.pair_none")).size(11.5).color(p.faint));
                        if theme::button(ui, &p, tr("ui.web.pair_btn"), false, false).clicked() { pair_new = true; }
                    }
                }
            });
            if matches!(&pair_state, Some((_, e)) if *e > now) {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, if self.data.settings.web_enabled { tr("ui.web.web_on") } else { tr("ui.web.web_off") }, if self.data.settings.web_enabled { p.good } else { p.faint });
                theme::badge(ui, &p, &tr("ui.web.requests").replace("{}", &requests.to_string()), p.accent);
                theme::badge(ui, &p, &tr("ui.web.port_badge").replace("{}", &port.to_string()), p.faint);
                theme::badge(ui, &p, if https { tr("ui.web.badge_https") } else { tr("ui.web.badge_http") }, p.warn);
            });
        });
        ui.add_space(12.0);

        ui.columns(2, |cols| {
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.web.works_title"), None);
                for line in [
                    tr("ui.web.works_1"), tr("ui.web.works_2"), tr("ui.web.works_3"), tr("ui.web.works_4"), tr("ui.web.works_5"),
                    tr("ui.web.works_6"), tr("ui.web.works_7"), tr("ui.web.works_8"), tr("ui.web.works_9"), tr("ui.web.works_10"),
                    tr("ui.web.works_11"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("✓").size(12.0).color(p.good).strong());
                        ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.text)).wrap());
                    });
                }
            });
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.web.not_ported_title"), None);
                for line in [
                    tr("ui.web.not_ported_1"), tr("ui.web.not_ported_2"), tr("ui.web.not_ported_3"),
                    tr("ui.web.not_ported_4"), tr("ui.web.not_ported_5"), tr("ui.web.not_ported_6"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("○").size(12.0).color(p.faint));
                        ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.muted)).wrap());
                    });
                }
            });
        });
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(tr("ui.web.try_it")).size(11.5).color(p.faint)).wrap());

        if add_client {
            let name = self.web_client_name.trim().to_string();
            let name = if name.is_empty() { tr("ui.web.browser_default_name").replace("{}", &(self.data.settings.web_clients.len() + 1).to_string()) } else { name };
            let token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
            self.data.settings.web_clients.push(WebClient { name: name.clone(), token, created_at: now_ms(), read_only: false });
            self.web_client_name.clear();
            self.sync_web_tokens();
            self.data.push_activity_key("web", "ui.act.web_token_added", &[&name]);
            self.save();
            self.toast(tr("ui.toast.web_browser_added").replacen("{}", &name, 1));
        }
        if revoke_all_clients {
            let n = self.data.settings.web_clients.len();
            self.data.settings.web_clients.clear();
            self.sync_web_tokens();
            self.data.push_activity_key("web", "ui.act.web_tokens_revoked", &[&n.to_string()]);
            self.save();
            self.toast(tr("ui.toast.web_tokens_revoked").replacen("{}", &n.to_string(), 1));
        }
        if let Some(i) = revoke_client {
            if i < self.data.settings.web_clients.len() {
                let c = self.data.settings.web_clients.remove(i);
                self.sync_web_tokens();
                self.data.push_activity_key("web", "ui.act.web_token_revoked", &[&c.name]);
                self.save();
                self.toast(tr("ui.toast.web_client_revoked").replacen("{}", &c.name, 1));
            }
        }
        if let Some(i) = toggle_readonly {
            if let Some(c) = self.data.settings.web_clients.get_mut(i) {
                c.read_only = !c.read_only;
                let key = if c.read_only { "ui.act.web_ro" } else { "ui.act.web_rw" };
                let cname = c.name.clone();
                let msg = tr(key).replacen("{}", &cname, 1);
                self.sync_web_tokens();
                self.data.push_activity_key("web", key, &[&cname]);
                self.save();
                self.toast(msg);
            }
        }
        if let Some(u) = copy_client_url {
            self.copy_text(&u, false);
            self.toast(tr("ui.toast.web_url_copied").to_string());
        }
        if pair_new {
            if let Some(w) = &self.web {
                let code = crate::net::random_pairing_code();
                w.set_pair_code(&code, 120_000);
            }
        }
        if pair_cancel {
            if let Some(w) = &self.web { w.clear_pair_code(); }
        }
        if rotate_token {
            let token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
            self.data.settings.web_token = token.clone();
            if let Some(w) = &self.web { w.set_token(&token); }
            self.data.push_activity_key("web", "ui.act.web_token_regen", &[]);
            self.save();
            self.toast(tr("ui.toast.web_token_new").to_string());
        }
        if copy_url {
            self.copy_text(&url, false);
            self.toast(tr("ui.toast.web_address_copied").to_string());
        }
        if open_browser {
            if let Err(e) = platform::open_external(&url) {
                self.toast(tr("ui.toast.browser_failed").replacen("{}", &e.to_string(), 1));
            }
        }
    }
}
