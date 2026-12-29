// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Local API page: loopback automation API, CLI usage and plugin manifests groundwork.
use crate::app::TwinDeskApp;
use crate::model::*;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

impl TwinDeskApp {
    pub(crate) fn page_api(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let port = self.api.as_ref().map(|a| a.port).unwrap_or(self.data.settings.local_api_port);
        let token = self.data.settings.local_api_token.clone();
        let base = format!("http://127.0.0.1:{port}");
        let requests = self.api.as_ref().map(|a| a.requests()).unwrap_or(0);
        let enabled = self.data.settings.local_api_enabled;
        let mut copy_endpoint = false;
        let mut copy_token = false;
        let mut copy_curl = false;
        let mut rotate_token = false;
        let mut add_example = false;
        let mut reload_plugins = false;
        let mut open_plugins = false;
        let mut copy_mcp_config = false;
        let mut copy_mcp_command = false;
        let mut copy_plugins = false;
        let mut load_store = false;
        let mut install_store: Option<usize> = None;
        let mut toggle_plugin: Option<(String, bool)> = None;
        let mut delete_plugin: Option<String> = None;
        let mut run_action: Option<(String, crate::services::plugins::PluginAction)> = None;
        let mut ask_script: Option<(String, String)> = None;
        let mut cancel_script = false;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.api.title"), Some(tr("ui.api.subtitle")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let mut on = self.data.settings.local_api_enabled;
                    if theme::toggle(ui, &p, &mut on, true) {
                        self.data.settings.local_api_enabled = on;
                        if let Some(a) = &self.api { a.set_enabled(on); }
                        self.data.push_activity("api", if on { "Local API on (127.0.0.1)" } else { "Local API off" });
                        self.save();
                    }
                    ui.label(RichText::new(tr("ui.api.toggle")).size(12.5).color(p.text));
                });
            });
            ui.add_space(4.0);
            if self.api.is_none() {
                ui.add(egui::Label::new(RichText::new(tr("ui.api.server_failed")).size(13.0).color(p.bad)).wrap());
            } else if !enabled {
                ui.add(egui::Label::new(RichText::new(tr("ui.api.off_hint")).size(13.0).color(p.muted)).wrap());
            } else {
                ui.add(egui::Label::new(RichText::new(tr("ui.api.on_hint")).size(13.0).color(p.text)).wrap());
            }
            ui.add_space(8.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr("ui.api.base_url")).size(10.5).color(p.faint).strong());
                        ui.label(RichText::new(base.clone()).size(20.0).color(p.text).strong().monospace());
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::button(ui, &p, tr("ui.api.copy_curl"), false, false).on_hover_text(tr("ui.api.copy_curl_hint")).clicked() { copy_curl = true; }
                        if theme::button(ui, &p, tr("ui.api.copy_token"), false, false).clicked() { copy_token = true; }
                        if theme::button(ui, &p, tr("ui.api.copy_endpoint"), true, false).clicked() { copy_endpoint = true; }
                        if theme::button(ui, &p, tr("ui.api.new_token"), false, false).on_hover_text(tr("ui.api.new_token_hint")).clicked() { rotate_token = true; }
                    });
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.api.token_label")).size(12.5).color(p.muted));
                ui.label(RichText::new(format!("{}…{}", &token.chars().take(4).collect::<String>(), &token.chars().rev().take(4).collect::<String>().chars().rev().collect::<String>())).size(12.5).color(p.text).monospace());
                ui.label(RichText::new(tr("ui.api.token_note")).size(11.5).color(p.faint));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.api.port_label")).size(12.5).color(p.muted));
                let mut port_edit = self.data.settings.local_api_port as u32;
                if ui.add(egui::DragValue::new(&mut port_edit).range(1024..=65535).speed(1)).changed() {
                    self.data.settings.local_api_port = port_edit as u16;
                    self.save();
                }
                ui.label(RichText::new(tr("ui.api.running_on").replace("{}", &port.to_string())).size(11.5).color(p.faint));
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &p, if enabled { tr("ui.api.on") } else { tr("ui.api.off") }, if enabled { p.good } else { p.faint });
                theme::badge(ui, &p, &tr("ui.api.requests").replace("{}", &requests.to_string()), p.accent);
                theme::badge(ui, &p, &tr("ui.api.port_badge").replace("{}", &port.to_string()), p.faint);
                theme::badge(ui, &p, tr("ui.api.badge_loopback"), p.good);
            });
        });
        ui.add_space(12.0);

        ui.columns(2, |cols| {
            theme::card_frame(&p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.api.endpoints"), None);
                for (m, path, what) in [
                    ("GET", "/v1/status", "app version, computer name, connected peer, counts, request/drop/clipboard counters"),
                    ("GET", "/v1/peers", "active peer links (id, name, address, primary)"),
                    ("GET", "/v1/files", "files in the Received folder with sizes"),
                    ("GET", "/v1/activity", "the most recent activity entries"),
                    ("POST", "/v1/drop", "{\"text\":\"...\"} — send a Drop to the connected peer (or the local inbox)"),
                    ("POST", "/v1/clipboard", "{\"text\":\"...\"} — put text on the clipboard and sync it"),
                ] {
                    ui.horizontal(|ui| {
                        theme::badge(ui, &p, m, if m == "GET" { p.accent } else { p.good });
                        ui.label(RichText::new(path).size(12.5).color(p.text).strong().monospace());
                    });
                    ui.add(egui::Label::new(RichText::new(what).size(11.5).color(p.muted)).wrap());
                    ui.add_space(4.0);
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.api.endpoints_note")).size(11.5).color(p.faint)).wrap());
            });
            theme::card_frame(&p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                theme::section_title(ui, &p, tr("ui.api.cli_title"), None);
                for line in [
                    "twindesk-native.exe --api status",
                    "twindesk-native.exe --api peers",
                    "twindesk-native.exe --api files",
                    "twindesk-native.exe --api activity",
                    "twindesk-native.exe --api drop \"hello from the CLI\"",
                    "twindesk-native.exe --api clipboard \"pasted from the CLI\"",
                ] {
                    ui.label(RichText::new(line).size(11.5).color(p.text).monospace());
                }
                ui.add_space(6.0);
                ui.label(RichText::new("curl").size(12.5).color(p.text).strong());
                for line in [
                    format!("curl -H \"Authorization: Bearer {token}\" {base}/v1/status"),
                    format!("curl -X POST -H \"Authorization: Bearer {token}\" -H \"Content-Type: application/json\" -d '{{\"text\":\"hi\"}}' {base}/v1/drop"),
                ] {
                    ui.add(egui::Label::new(RichText::new(line).size(10.5).color(p.muted).monospace()).wrap());
                    ui.add_space(3.0);
                }
                ui.add(egui::Label::new(RichText::new(tr("ui.api.cli_note")).size(11.5).color(p.faint)).wrap());
            });
        });
        ui.add_space(12.0);

        // MCP server
        let exe = std::env::current_exe().map(|e| e.to_string_lossy().to_string()).unwrap_or_else(|_| "twindesk-native.exe".into());
        let mcp_cmd = format!("\"{exe}\" --mcp --profile {}", self.paths.profile);
        let mcp_cfg = serde_json::json!({
            "mcpServers": {
                "twindesk-native": { "command": exe, "args": ["--mcp", "--profile", self.paths.profile] }
            }
        }).to_string();
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.api.mcp_title"), Some(tr("ui.api.mcp_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, tr("ui.api.copy_mcp_config"), true, false).on_hover_text(tr("ui.api.copy_mcp_config_hint")).clicked() { copy_mcp_config = true; }
                    if theme::button(ui, &p, tr("ui.api.copy_command"), false, false).clicked() { copy_mcp_command = true; }
                });
            });
            ui.add_space(4.0);
            ui.label(RichText::new("Tools: twindesk_status · twindesk_peers · twindesk_files · twindesk_activity · twindesk_drop · twindesk_clipboard").size(12.0).color(p.text).monospace());
            ui.add_space(4.0);
            egui::Frame::new().fill(p.inset).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::same(10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(mcp_cfg.clone()).size(10.5).color(p.muted).monospace()).wrap());
            });
            ui.add(egui::Label::new(RichText::new(tr("ui.api.mcp_protocol")).size(11.5).color(p.faint)).wrap());
        });
        ui.add_space(12.0);

        // Plugins groundwork
        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    theme::section_title(ui, &p, tr("ui.api.plugins_title"), Some(tr("ui.api.plugins_sub")));
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    if theme::button(ui, &p, tr("ui.api.open_folder"), false, false).clicked() { open_plugins = true; }
                    if theme::button(ui, &p, tr("ui.api.reload"), false, false).clicked() { reload_plugins = true; }
                    if theme::button(ui, &p, tr("ui.api.add_example"), false, false).clicked() { add_example = true; }
                    if !self.plugins.is_empty() && theme::button(ui, &p, tr("ui.api.copy_plugins"), false, false).clicked() { copy_plugins = true; }
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.api.store_index")).size(12.5).color(p.muted));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.data.settings.plugin_store_url).hint_text("http://192.168.1.10:8000/index.json  or  local path").desired_width(380.0).margin(Margin::symmetric(10, 6)));
                if resp.changed() { self.save(); }
                if theme::button(ui, &p, tr("ui.api.load_store"), false, false).on_hover_text(tr("ui.api.load_store_hint")).clicked() { load_store = true; }
                if let Some((ok, msg)) = &self.plugin_store_msg {
                    ui.label(RichText::new(msg.clone()).size(11.5).color(if *ok { p.good } else { p.bad }));
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.api.store_pubkey")).size(12.5).color(p.muted));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.data.settings.plugin_store_pubkey).hint_text("64 hex chars (Ed25519 public key)").desired_width(380.0).margin(Margin::symmetric(10, 6)));
                if resp.changed() { self.save(); }
            });
            if !self.plugin_store.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(tr("ui.api.store_entries").replace("{}", &self.plugin_store.len().to_string())).size(12.0).color(p.text).strong());
                for (i, e) in self.plugin_store.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("⇩").size(12.5).color(p.accent));
                        ui.label(theme::strong(e.name.clone(), 12.5, p.text));
                        if !e.version.is_empty() { ui.label(RichText::new(format!("v{}", e.version)).size(11.0).color(p.faint).monospace()); }
                        if !e.author.is_empty() { ui.label(RichText::new(format!("· {}", e.author)).size(11.0).color(p.faint)); }
                        ui.label(RichText::new(tr("ui.api.actions_count").replace("{}", &e.actions.len().to_string())).size(11.0).color(p.faint));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::small_button(ui, &p, tr("ui.api.install")).clicked() { install_store = Some(i); }
                        });
                    });
                    if !e.description.is_empty() {
                        ui.add(egui::Label::new(RichText::new(e.description.clone()).size(11.5).color(p.muted)).wrap());
                    }
                }
                ui.add_space(4.0);
            }
            if self.plugins.is_empty() {
                ui.add(egui::Label::new(RichText::new(tr("ui.api.no_plugins")).size(13.0).color(p.muted)).wrap());
            } else {
                for m in &self.plugins {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("◇").size(13.0).color(p.accent));
                        ui.label(theme::strong(m.name.clone(), 12.5, p.text));
                        if !m.version.is_empty() {
                            ui.label(RichText::new(format!("v{}", m.version)).size(11.0).color(p.faint).monospace());
                        }
                        if !m.author.is_empty() {
                            ui.label(RichText::new(format!("· {}", m.author)).size(11.0).color(p.faint));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::small_button(ui, &p, tr("ui.api.delete")).clicked() { delete_plugin = Some(m.name.clone()); }
                            if theme::small_button(ui, &p, if m.enabled { tr("ui.api.disable") } else { tr("ui.api.enable") }).clicked() { toggle_plugin = Some((m.name.clone(), !m.enabled)); }
                            theme::badge(ui, &p, if m.enabled { tr("ui.api.enabled") } else { tr("ui.api.disabled") }, if m.enabled { p.good } else { p.faint });
                        });
                    });
                    if !m.description.is_empty() {
                        ui.add(egui::Label::new(RichText::new(m.description.clone()).size(11.5).color(p.muted)).wrap());
                    }
                    if !m.actions.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(tr("ui.api.actions_label")).size(11.5).color(p.faint));
                            for a in &m.actions {
                                let label = format!("▶ {}", crate::services::plugins::action_label(a));
                                let is_script = matches!(a.kind.trim(), "powershell" | "javascript");
                                let confirming = is_script && self.plugin_script_confirm.as_ref().map(|(pn, aid)| pn == &m.name && aid == &a.id).unwrap_or(false);
                                if m.enabled {
                                    if confirming {
                                        let confirm = tr("ui.mm.confirm").replace("{}", &crate::services::plugins::action_label(a));
                                        let runner = if a.kind.trim() == "javascript" { "JavaScript sandbox" } else { "PowerShell" };
                                        if theme::small_button(ui, &p, &confirm).on_hover_text(format!("Run {} with {runner}", a.value)).clicked() {
                                            run_action = Some((m.name.clone(), a.clone()));
                                        }
                                        if theme::small_button(ui, &p, tr("ui.files.cancel")).clicked() {
                                            cancel_script = true;
                                        }
                                    } else if theme::small_button(ui, &p, &label).on_hover_text(format!("{}: {}", a.kind, a.value)).clicked() {
                                        if is_script {
                                            ask_script = Some((m.name.clone(), a.id.clone()));
                                        } else {
                                            run_action = Some((m.name.clone(), a.clone()));
                                        }
                                    }
                                } else {
                                    ui.add_enabled(false, egui::Button::new(RichText::new(label).size(11.5)).small()).on_disabled_hover_text("Enable the plugin to run its actions");
                                }
                            }
                        });
                    }
                    ui.add_space(4.0);
                }
            }
        });

        if rotate_token {
            let token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
            self.data.settings.local_api_token = token.clone();
            if let Some(a) = &self.api { a.set_token(&token); }
            self.data.push_activity("api", "Local API token regenerated");
            self.save();
            self.toast("New API token generated — update your scripts");
        }
        if copy_endpoint {
            self.copy_text(&base, false);
            self.toast("API endpoint copied");
        }
        if copy_token {
            self.copy_text(&token, false);
            self.toast("API token copied");
        }
        if copy_curl {
            let cmd = format!("curl -H \"Authorization: Bearer {token}\" {base}/v1/status");
            self.copy_text(&cmd, false);
            self.toast("curl command copied");
        }
        if add_example {
            match crate::services::plugins::ensure_example(&self.paths.dir) {
                Ok(_) => {
                    self.plugins = crate::services::plugins::scan(&self.paths.dir);
                    self.data.push_activity("api", "Example plugin manifest written");
                    self.save();
                    self.toast("Example plugin manifest added");
                }
                Err(e) => self.toast(e),
            }
        }
        if reload_plugins {
            self.plugins = crate::services::plugins::scan(&self.paths.dir);
            self.toast(tr("ui.st.t.manifests").replacen("{}", &self.plugins.len().to_string(), 1));
        }
        if open_plugins {
            crate::store::open_folder(&crate::services::plugins::plugins_dir(&self.paths.dir));
        }
        if load_store {
            let url = self.data.settings.plugin_store_url.trim().to_string();
            if url.is_empty() {
                self.plugin_store_msg = Some((false, tr("ui.st.store_need_url").to_string()));
            } else {
                let pubkey = self.data.settings.plugin_store_pubkey.trim().to_string();
                match crate::services::plugin_store::fetch_index_verified(&url, &pubkey) {
                    Ok((list, verified)) => {
                        let n = list.len();
                        self.plugin_store = list;
                        let msg = if verified {
                            tr("ui.api.store_verified").replacen("{}", &n.to_string(), 1)
                        } else {
                            tr("ui.st.store_count").replacen("{}", &n.to_string(), 1)
                        };
                        self.plugin_store_msg = Some((true, msg));
                    }
                    Err(e) => {
                        self.plugin_store.clear();
                        self.plugin_store_msg = Some((false, e));
                    }
                }
            }
        }
        if let Some(i) = install_store {
            if let Some(e) = self.plugin_store.get(i).cloned() {
                match crate::services::plugin_store::install_entry(&self.paths.dir, &e) {
                    Ok(_) => {
                        self.plugins = crate::services::plugins::scan(&self.paths.dir);
                        self.data.push_activity("api", format!("Plugin installed from store: {} (disabled)", e.name));
                        self.save();
                        self.toast(format!("{} installed — enable it below to run its actions", e.name));
                    }
                    Err(err) => self.plugin_store_msg = Some((false, err)),
                }
            }
        }
        if copy_plugins {
            let txt = self.plugins.iter().map(|m| {
                let acts: Vec<String> = m.actions.iter().map(|a| format!("{}:{}", a.kind, crate::services::plugins::action_label(a))).collect();
                format!("{} v{} [{}]{}", m.name, if m.version.is_empty() { "?" } else { &m.version }, if m.enabled { "enabled" } else { "disabled" }, if acts.is_empty() { String::new() } else { format!(" actions: {}", acts.join(", ")) })
            }).collect::<Vec<_>>().join("\n");
            self.copy_text(&txt, false);
            self.toast("Plugin list copied");
        }
        if copy_mcp_config {
            self.copy_text(&mcp_cfg, false);
            self.toast("MCP config copied");
        }
        if copy_mcp_command {
            self.copy_text(&mcp_cmd, false);
            self.toast("MCP command copied");
        }
        if let Some((name, enabled)) = toggle_plugin {
            match crate::services::plugins::set_enabled(&self.paths.dir, &name, enabled) {
                Ok(_) => {
                    self.plugins = crate::services::plugins::scan(&self.paths.dir);
                    self.data.push_activity("api", format!("Plugin {} {name}", if enabled { "enabled" } else { "disabled" }));
                    self.save();
                    self.toast(format!("{name} {}", if enabled { "enabled" } else { "disabled" }));
                }
                Err(e) => self.toast(e),
            }
        }
        if let Some(name) = delete_plugin {
            match crate::services::plugins::delete(&self.paths.dir, &name) {
                Ok(_) => {
                    self.plugins = crate::services::plugins::scan(&self.paths.dir);
                    self.data.push_activity("api", format!("Plugin manifest deleted: {name}"));
                    self.save();
                    self.toast(format!("{name} manifest deleted"));
                }
                Err(e) => self.toast(e),
            }
        }
        if let Some(x) = ask_script {
            self.plugin_script_confirm = Some(x);
            self.toast(tr("ui.api.script_confirm").to_string());
        }
        if cancel_script {
            self.plugin_script_confirm = None;
        }
        if let Some((plugin, action)) = run_action {
            use crate::services::plugins::PluginEffect;
            let manifest = self.plugins.iter().find(|m| m.name == plugin).cloned();
            let planned = match manifest {
                Some(m) => crate::services::plugins::plan_action_in(&m, &action),
                None => crate::services::plugins::plan_action(&action),
            };
            match planned {
                Ok(effect) => {
                    match effect {
                        PluginEffect::OpenUrl(url) => {
                            if let Err(e) = crate::platform::open_external(&url) {
                                self.toast(format!("Could not open link: {e}"));
                            }
                            self.data.push_activity("api", format!("Plugin {plugin}: opened {url}"));
                        }
                        PluginEffect::CopyText(text) => {
                            self.copy_text(&text, true);
                            self.data.push_activity("api", format!("Plugin {plugin}: copied text to the clipboard"));
                            self.toast("Plugin action copied text");
                        }
                        PluginEffect::DropText(text) => {
                            if self.connected() && self.net.send_drop(&text) {
                                let peer = self.net.active().map(|a| a.name).unwrap_or_default();
                                self.data.drop_messages.push(DropMessage { id: new_id("d"), text: text.clone(), ts: now_ms(), outgoing: true, peer: peer.clone() });
                                self.data.push_activity("drop", format!("Drop sent by plugin {plugin} to {peer}"));
                                self.toast("Drop sent by plugin");
                            } else {
                                self.data.drop_messages.push(DropMessage { id: new_id("d"), text: text.clone(), ts: now_ms(), outgoing: false, peer: "Plugin".into() });
                                self.data.push_activity("drop", format!("Drop from plugin {plugin} landed in this computer's inbox"));
                                self.toast("No computer connected — Drop saved in the inbox");
                            }
                            self.data.drop_messages.truncate(200);
                        }
                        PluginEffect::Notify { title, body } => {
                            self.data.notify("info", title.clone(), body.clone());
                            self.notify_os(&title, &body);
                            self.toast(format!("Plugin {plugin}: {title}"));
                        }
                        PluginEffect::RunJs { name, script } => {
                            self.plugin_script_confirm = None;
                            let file = script.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                            match crate::services::plugins::run_js(&script) {
                                Ok(out) => {
                                    let first = out.output.lines().next().unwrap_or("").trim().to_string();
                                    let done = tr("ui.api.script_done").replace("{}", &name);
                                    let empty_body = tr("ui.api.script_no_output").replace("{}", &name);
                                    self.toast(if first.is_empty() { done } else { format!("{name}: {first}") });
                                    let body = if out.output.is_empty() { empty_body } else { out.output.clone() };
                                    self.data.notify("info", format!("Plugin {plugin}: {name}"), body.clone());
                                    self.notify_os(&format!("Plugin {plugin}: {name}"), &body);
                                    for (title, text) in &out.notes {
                                        self.data.notify("info", title.clone(), text.clone());
                                        self.notify_os(title, text);
                                    }
                                    self.data.push_activity("api", format!("Plugin {plugin} ran JavaScript {file} ({} line(s), {} notification(s))", out.output.lines().count(), out.notes.len()));
                                }
                                Err(e) => {
                                    self.toast(format!("{name}: {e}"));
                                    self.data.push_activity("api", format!("Plugin {plugin} JavaScript {file} failed"));
                                }
                            }
                        }
                        PluginEffect::RunScript { name, script } => {
                            self.plugin_script_confirm = None;
                            let file = script.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                            match crate::services::plugins::run_script(&script) {
                                Ok(out) => {
                                    let first = out.lines().next().unwrap_or("").trim().to_string();
                                    let done = tr("ui.api.script_done").replace("{}", &name);
                                    let empty_body = tr("ui.api.script_no_output").replace("{}", &name);
                                    self.toast(if first.is_empty() { done } else { format!("{name}: {first}") });
                                    let body = if out.is_empty() { empty_body } else { out.clone() };
                                    self.data.notify("info", format!("Plugin {plugin}: {name}"), body.clone());
                                    self.notify_os(&format!("Plugin {plugin}: {name}"), &body);
                                    self.data.push_activity("api", format!("Plugin {plugin} ran script {file}"));
                                }
                                Err(e) => {
                                    self.toast(format!("{name}: {e}"));
                                    self.data.push_activity("api", format!("Plugin {plugin} script {file} failed"));
                                }
                            }
                        }
                    }
                    self.save();
                }
                Err(e) => self.toast(e),
            }
        }
    }
}
