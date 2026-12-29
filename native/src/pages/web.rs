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

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, "TwinDesk Web (basic)", Some("Open a page from any phone, tablet or computer on this network — no app to install. v0.4 ships a live status page, a Drop form and clipboard text sending; the full upstream web client is not ported yet."));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.web_enabled;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.web_enabled = on;
                        if let Some(w) = &self.web { w.set_enabled(on); }
                        self.data.push_activity("web", if on { "TwinDesk Web on" } else { "TwinDesk Web off" });
                        self.save();
                    }
                    ui.label(RichText::new("Web access").size(12.5).color(p.text));
                });
            });
            ui.add_space(4.0);
            if self.web.is_none() {
                ui.label(RichText::new("The web server could not start on this system. Check that the port is free and restart TwinDesk Native.").size(13.0).color(p.bad));
            } else if !self.data.settings.web_enabled {
                ui.label(RichText::new("Web access is off. Browsers that open the address get a 503 page until you turn it on.").size(13.0).color(p.muted));
            } else {
                ui.label(RichText::new(if active.is_some() { "Web access is on. Drop messages from the page go to the connected computer; with no peer they land in this computer's Drop inbox as “Web”." } else { "Web access is on. With no computer connected, Drop messages land in this computer's Drop inbox as “Web”." }).size(13.0).color(p.text));
            }
            ui.add_space(8.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("ADDRESS ON THIS NETWORK").size(10.5).color(p.faint).strong());
                        ui.label(RichText::new(url.clone()).size(20.0).color(p.text).strong().monospace());
                        ui.label(RichText::new(format!("Primary token {}", last_used.get(&token).map(|t| format!("last used {}", crate::services::i18n_time::fmt_ago(&self.data.settings.language, *t))).unwrap_or_else(|| "never used".to_string()))).size(11.0).color(p.faint));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, "Open in browser", true, false).clicked() { open_browser = true; }
                        if theme::button(ui, &p, "Copy URL", false, false).clicked() { copy_url = true; }
                        if theme::button(ui, &p, "Copy health URL", false, false).clicked() {
                            let h = format!("{scheme}://{}:{}/api/health?k={}", self.last_ip, port, self.data.settings.web_token);
                            self.copy_text(&h, false);
                            self.toast("Health URL copied");
                        }
                        if theme::button(ui, &p, "New token", false, false).on_hover_text("Regenerate the access token; old links and QR codes stop working immediately").clicked() { rotate_token = true; }
                    });
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Web port").size(12.5).color(p.muted));
                let mut port_edit = self.data.settings.web_port as u32;
                if ui.add(egui::DragValue::new(&mut port_edit).range(1024..=65535).speed(1)).changed() {
                    self.data.settings.web_port = port_edit as u16;
                    self.save();
                }
                ui.label(RichText::new(format!("(running on {port}; restart to apply a change)")).size(11.5).color(p.faint));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let mut tls = self.data.settings.web_https;
                if theme::toggle(ui, &p, &mut tls, true) {
                    self.data.settings.web_https = tls;
                    self.save();
                    self.toast("HTTPS setting saved — restart TwinDesk Native to apply");
                }
                ui.label(RichText::new("HTTPS (self-signed certificate)").size(12.5).color(p.text));
                ui.label(RichText::new(if https { "Active: browsers will show a certificate warning — choose Advanced → Continue." } else { "Currently serving plain HTTP. Toggle and restart to encrypt." }).size(11.5).color(if https { p.good } else { p.warn }));
            });
            ui.add_space(4.0);
            ui.add_space(6.0);
            ui.label(RichText::new("Named browser tokens").size(12.5).color(p.text).strong());
            ui.label(RichText::new("Give each browser/device its own token so you can revoke one without breaking the others. Open its URL with ?k=<token>.").size(11.5).color(p.muted));
            let clients = self.data.settings.web_clients.clone();
            for (i, c) in clients.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◍").size(13.0).color(p.accent));
                    ui.label(theme::strong(c.name.clone(), 12.5, p.text));
                    ui.label(RichText::new(format!("{}… · added {} · {}", &c.token.chars().take(4).collect::<String>(), crate::services::i18n_time::fmt_ago(&self.data.settings.language, c.created_at), last_used.get(&c.token).map(|t| format!("last used {}", crate::services::i18n_time::fmt_ago(&self.data.settings.language, *t))).unwrap_or_else(|| "never used".to_string()))).size(11.0).color(p.faint).monospace());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::small_button(ui, &p, "Revoke").clicked() { revoke_client = Some(i); }
                        if theme::small_button(ui, &p, if c.read_only { "Allow writes" } else { "Make read-only" }).on_hover_text("Read-only browsers can view the status page, screen snapshot and files but cannot Drop, set the clipboard or upload").clicked() { toggle_readonly = Some(i); }
                        if theme::small_button(ui, &p, "Copy URL").clicked() {
                            copy_client_url = Some(format!("{scheme}://{}:{}?k={}", self.last_ip, port, c.token));
                        }
                        theme::badge(ui, &p, if c.read_only { "READ-ONLY" } else { "FULL" }, if c.read_only { p.warn } else { p.good });
                    });
                });
            }
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.web_client_name).hint_text("Browser name (e.g. iPhone Safari)").desired_width(260.0).margin(Margin::symmetric(10, 6)));
                if theme::button(ui, &p, "Add browser", false, false).clicked() { add_client = true; }
                if !clients.is_empty() && theme::button(ui, &p, "Revoke all", false, true).clicked() { revoke_all_clients = true; }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, if self.data.settings.web_enabled { "WEB ON" } else { "WEB OFF" }, if self.data.settings.web_enabled { p.good } else { p.faint });
                theme::badge(ui, &p, &format!("{requests} REQUESTS"), p.accent);
                theme::badge(ui, &p, &format!("PORT {port}"), p.faint);
                theme::badge(ui, &p, if https { "HTTPS · SELF-SIGNED · LAN ONLY · NO LOGIN" } else { "HTTP · LAN ONLY · NO LOGIN" }, p.warn);
            });
        });
        ui.add_space(12.0);

        ui.columns(2, |cols| {
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, "Works today", None);
                for line in [
                    "GET / — live status page (computer, connected peer, clipboard count, transfers, recent activity, remote-control card), auto-refresh every 4 s.",
                    "POST /drop — a text area + Send Drop button. Text goes to the connected computer over TLS, or into this computer's Drop inbox as “Web”.",
                    "POST /clipboard — Send clipboard text: puts text on this computer's clipboard and syncs it to the connected peer (recent text with copy-to-device buttons shown on the page).",
                    "POST /upload (multipart) — send a file from the browser into this computer's Received folder.",
                    "GET /files + /file/<name> — lists files in the Received folder on the page and downloads them as attachments (path traversal rejected).",
                    "GET /screen.png — snapshot of this computer's primary screen, with a ~1 fps live refresh while the Live box is ticked.",
                    "POST /api/input — remote control from the page: click the snapshot, use the touchpad (drag to move, tap to click, right-click), send keys (Enter, Esc, Tab, Ctrl+A/C/V…) and typed text to the routed input computer (that computer must allow remote control).",
                    "POST /api/notify — show a notification ({\"title\", \"body\", optional \"kind\": info/success/warn/error}) in this computer's notification inbox, with a Windows toast unless quiet hours or toasts are off.",
                    "JSON APIs: /api/status, /api/health, /api/files, /api/activity, /api/clipboard, /api/peers, /api/routes.",
                    "Named browser tokens: one token per browser/device, full or read-only (read-only tokens get 403 on POST), last-used time shown above; the primary token can be rotated.",
                    "Off by default; returns 503 while Web access is off. HTTPS uses the app's self-signed certificate (restart after toggling). Every request needs the access token embedded in the QR/URL (401 otherwise); no cookies or accounts.",
                ] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("✓").size(12.0).color(p.good).strong());
                        ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.text)).wrap());
                    });
                }
            });
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, "Not yet ported from upstream Web", None);
                for line in [
                    "Browser pairing with QR code / 6-digit code (the access-token URL and named tokens work today)",
                    "Live H.264 screen streaming (a ~1 fps snapshot refresh plus touchpad, key buttons and text input work via /api/input today)",
                    "Flick shelf and shared-folder browsing from the browser (Received download and upload work)",
                    "Notifications pushed from the computer into the browser, Media and audio from the browser",
                    "Deck tiles, plugins, PWA/service worker and 18 languages",
                    "Full login with accounts (access tokens, full or read-only, protect the page today)",
                ] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("○").size(12.0).color(p.faint));
                        ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.muted)).wrap());
                    });
                }
            });
        });
        ui.add_space(8.0);
        ui.label(RichText::new("Try it: turn Web access on, open the address on another device on the same Wi-Fi, type a message and press Send Drop. Plain HTTP means anyone on that network who knows the address can read the status page and post to Drop — use it on trusted networks only.").size(11.5).color(p.faint));

        if add_client {
            let name = self.web_client_name.trim().to_string();
            let name = if name.is_empty() { format!("Browser {}", self.data.settings.web_clients.len() + 1) } else { name };
            let token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
            self.data.settings.web_clients.push(WebClient { name: name.clone(), token, created_at: now_ms(), read_only: false });
            self.web_client_name.clear();
            self.sync_web_tokens();
            self.data.push_activity("web", format!("Web browser token added: {name}"));
            self.save();
            self.toast(format!("Browser '{name}' added — use its Copy URL"));
        }
        if revoke_all_clients {
            let n = self.data.settings.web_clients.len();
            self.data.settings.web_clients.clear();
            self.sync_web_tokens();
            self.data.push_activity("web", format!("Revoked all {n} named Web browser token(s)"));
            self.save();
            self.toast(format!("Revoked {n} named browser token(s) — primary QR still works"));
        }
        if let Some(i) = revoke_client {
            if i < self.data.settings.web_clients.len() {
                let c = self.data.settings.web_clients.remove(i);
                self.sync_web_tokens();
                self.data.push_activity("web", format!("Web browser token revoked: {}", c.name));
                self.save();
                self.toast(format!("Revoked '{}' — its URL stops working now", c.name));
            }
        }
        if let Some(i) = toggle_readonly {
            if let Some(c) = self.data.settings.web_clients.get_mut(i) {
                c.read_only = !c.read_only;
                let msg = if c.read_only { format!("'{}' is now read-only", c.name) } else { format!("'{}' can write again", c.name) };
                self.sync_web_tokens();
                self.data.push_activity("web", msg.clone());
                self.save();
                self.toast(msg);
            }
        }
        if let Some(u) = copy_client_url {
            self.copy_text(&u, false);
            self.toast("Browser URL copied");
        }
        if rotate_token {
            let token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
            self.data.settings.web_token = token.clone();
            if let Some(w) = &self.web { w.set_token(&token); }
            self.data.push_activity("web", "Web access token regenerated");
            self.save();
            self.toast("New Web token generated — rescan the QR or copy the new URL");
        }
        if copy_url {
            self.copy_text(&url, false);
            self.toast("Web address copied");
        }
        if open_browser {
            if let Err(e) = platform::open_external(&url) {
                self.toast(format!("Could not open browser: {e}"));
            }
        }
    }
}
