// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

const PHASES: &[(&str, u32, f32, &str, &str)] = &[
    ("Phase 0 — Inventory & baseline", 10, 100.0, "done", "Repo cloned, 46 pages / 3,319 UI strings extracted, Electron baseline measured (895.6 MB WS / 452.3 MB private, 8 processes)."),
    ("Phase 1 — Vault & native core", 25, 100.0, "done", "Vault complete (85 notes + canvas + Progress card). Native Rust/egui core v0.73.0 built, tested (108 tests), zero warnings, benchmarked at 74.4 MB WS / 84.2 MB private, 1 process."),
    ("Phase 2 — Desktop polish & background service", 10, 96.0, "in progress", "Theme, accent, UI scale (90–150%), tray, close-to-tray, autostart, clipboard filters/limits, Home deck customization, OS toast toggle, settings persistence, app lock (PIN lock screen, idle auto-lock, Ctrl+L, --set-pin), Settings → Maintenance (clear logs/history, reset Home/routing, copy profile summary, backup & restore profile, restart as administrator), navigation, page titles, page subtitles, Settings section titles, Home card headings and Keyboard, Cursor & Input Deck, Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Files and Phone page labels in all 18 upstream languages (813 in-page keys per language) plus localised relative timestamps, update-check + download + Ed25519 signing + auto-install, release packager and per-user installer script work. Translating the remaining in-page labels on the other pages remains."),
    ("Phase 3 — Desktop feature parity", 20, 98.0, "in progress", "Clipboard text + live images with replayable history, filters, DPAPI encryption at rest, chunked files, Send folder, two-way Drive sync with auto-sync + conflict copies + .trash tombstones, Shared folders, Flick quick-send + animation, Windows toasts, quiet hours, OTP code copy, experimental phone notification mirroring over ADB (dumpsys parser), SMB share helper UI (custom share name, create/remove/firewall commands, UNC path, Open in Explorer), Drop, Home deck, expanded Device Overview and Diagnostics. OS edge-throw Flick remains."),
    ("Phase 4 — Screen, input & ReZume", 15, 99.0, "in progress", "TLS, remote screen preview (~1 fps PNG over TLS), remote mouse control (click, drag, hover move, wheel) and keyboard (typed text, keys, combos), Cursor & Input and Keyboard pages, the opt-in tdv2 UDP input lane (token-authenticated JSON datagrams, --udp-input CLI, Local API status), ReZume handoff + auto-offer for links and files + active browser-tab capture, peer remote commands and SSH via OpenSSH with an SSH setup helper work. H.264/H.265, virtual display, general UI Automation tab detection and phone mirroring remain."),
    ("Phase 5 — Phones, web, audio & camera", 12, 99.0, "in progress", "Basic TwinDesk Web (HTTPS, primary + named browser tokens with full/read-only permissions and per-token last-used tracking, status/Drop/clipboard/files/upload/screen snapshot with live ~1 fps refresh, copy-to-device buttons for recent text, JSON APIs incl. /api/peers, /api/routes and POST /api/notify, remote control via /api/input: click, touchpad drag/tap/right-click, keys, typed text), ADB discovery/info/snapshots + live ~1 fps preview/files/APK/input/pairing/unlock/app list & launch/experimental notification mirroring + scrcpy launcher, Mesh with simultaneous sessions + per-channel routing, an iPhone QR/join page and a Quick Deck page work. Android app bridge and in-app H.264 mirroring, ANCS, iOS app/signing, H.264 Web streaming, audio/camera, gamepad and upstream Deck tiles remain."),
    ("Phase 6 — Advanced & ecosystem", 8, 90.0, "in progress", "Simultaneous multi-peer sessions with per-channel routing, one shared notification pool, shared pointer map with experimental edge handoff, loopback Local API (incl. /v1/input remote input), --api CLI client (incl. input/notify commands), MCP stdio server (10 tools incl. twindesk_input), declarative sandboxed plugin actions with a plugin store index, lite/full edition packaging, CHANGELOG, ADB swipe-unlock helper, restart-as-administrator (UAC) and an SMB share command helper started. Script plugins, AirPlay, built-in SMB UI and real Login & UAC remain."),
];

impl TwinDeskApp {
    pub(crate) fn page_roadmap(&mut self, ui: &mut Ui) {
        let p = self.p;
        let total_w: f32 = PHASES.iter().map(|x| x.1 as f32).sum();
        let overall = PHASES.iter().map(|x| x.1 as f32 * x.2 / 100.0).sum::<f32>() / total_w * 100.0;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("MIGRATION PROGRESS").size(10.5).color(p.faint).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::badge(ui, &p, "v0.73.0 · NATIVE CORE", p.accent);
                });
            });
            ui.label(theme::strong(format!("{overall:.0}% migrated"), 28.0, p.text));
            ui.add(egui::Label::new(RichText::new("Same weighted score as TwinDesk-Vault/Progress.md. Honest: the vault catalogues 100% of upstream, while the native binary currently implements a working core.").size(12.5).color(p.muted)).wrap());
            ui.add_space(6.0);
            theme::progress_bar(ui, &p, overall / 100.0, ui.available_width(), p.accent);
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Stages", Some("Weights sum to 100. Refresh the vault card with: python tools/update_progress.py"));
            for (name, weight, pct, status, note) in PHASES {
                let col = match *status { "done" => p.good, "in progress" => p.warn, _ => p.faint };
                ui.horizontal(|ui| {
                    ui.label(theme::strong(*name, 13.5, p.text));
                    theme::badge(ui, &p, &format!("{}% WEIGHT", weight), p.faint);
                    theme::badge(ui, &p, if *status == "done" { "DONE" } else if *status == "in progress" { "IN PROGRESS" } else { "PLANNED" }, col);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(theme::strong(format!("{pct:.0}%"), 15.0, col));
                    });
                });
                theme::progress_bar(ui, &p, *pct / 100.0, ui.available_width(), col);
                ui.add_space(2.0);
                ui.label(RichText::new(*note).size(12.0).color(p.muted));
                ui.add_space(8.0);
            }
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, "Not in the native app yet", Some("Catalogued in full, waiting for their phase."));
            for (title, body) in [
                ("Phones: Android & iPhone", "Calls, texts, notifications, photos, apps in windows, mirroring, phone files, mount, camera, remote, Deck, phone unlock. Android is a full peer; iPhone works over ANCS Bluetooth, the app, or Web."),
                ("TwinDesk Web & Mesh", "twindesk.local browser client, multi-device mesh map, one clipboard/notification pool, mesh managers, jump shortcuts."),
                ("Screen & input transport", "H.264/H.265 streaming, virtual display, full multi-device pointer sharing, remote terminal over SSH, ReZume handoff."),
                ("Audio, camera, gamepad", "Sound both ways, microphone, virtual webcam, controllers, calls' audio."),
                ("AirPlay & advanced login", "AirPlay receiver, secure-desktop service, Windows Hello / biometric unlock (Professional edition). The SMB share helper lives on the Files page."),
                ("Plugins & ecosystem", "Notchie, AI agents, command palette, crossing animations, key mapping, automations, LocalSend, themes; Local API, MCP, CLI."),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("◇").size(13.0).color(p.faint));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(theme::strong(title, 13.0, p.text));
                        ui.label(RichText::new(body).size(12.0).color(p.muted));
                    });
                });
                ui.add_space(2.0);
            }
        });
        let _ = (CornerRadius::same(0), Margin::same(0), Stroke::NONE);
    }
}
