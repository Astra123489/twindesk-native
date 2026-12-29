// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};

const PHASES: &[(&str, u32, f32, &str, &str)] = &[
    ("Phase 0 — Inventory & baseline", 10, 100.0, "done", "Repo cloned, 46 pages / 3,319 UI strings extracted, Electron baseline measured (895.6 MB WS / 452.3 MB private, 8 processes)."),
    ("Phase 1 — Vault & native core", 25, 100.0, "done", "Vault complete (85 notes + canvas + Progress card). Native Rust/egui core v0.95.2 built, tested (168 tests + 7 live-device tests), zero warnings, benchmarked at 74.4 MB WS / 84.2 MB private, 1 process."),
    ("Phase 2 — Desktop polish & background service", 10, 99.8, "in progress", "Theme, accent, UI scale (90–150%), tray, close-to-tray, autostart, clipboard filters/limits, Home deck customization, OS toast toggle, settings persistence, app lock (PIN lock screen, idle auto-lock, Ctrl+L, --set-pin), Settings → Maintenance (clear logs/history, reset Home/routing, copy profile summary, backup & restore profile, restart as administrator), navigation, page titles, page subtitles, Settings section titles, Home card headings and Keyboard, Cursor & Input Deck, Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Mesh manager, Files, Phone, Phone Files, Photos, Phone Apps, Mirroring, Mount, Messages, Start Apps, Audio, Calls, Camera & Controller, Login & UAC, Phone unlock, iPhone home, Share apps, iPhone calls, iPhone overview, Android overview, TV overview, iPhone mirroring, iPhone messages, Remote, About, Roadmap, Activity and Overview page labels in all 18 upstream languages (1339 in-page keys per language) plus localised relative timestamps, update-check + download + Ed25519 signing + auto-install, release packager, per-user installer script, Explorer “Send with TwinDesk” context menu, --send/--flick CLI and --firewall-cmd firewall helper work. Accessibility: keyboard focus ring on custom buttons and toggles, Space/Enter activation and a larger-buttons-and-hit-targets option in Settings; status lines of the newest pages (Calls, Messages, Mount, Start Apps, companion pages, SMB share manager, plugin scripts) are localised. Older inline status messages, toasts and the roadmap notes remain English."),
    ("Phase 3 — Desktop feature parity", 20, 99.5, "in progress", "Clipboard text + live images with replayable history, filters, DPAPI encryption at rest, chunked files, Send folder, two-way Drive sync with auto-sync + conflict copies + .trash tombstones, Shared folders, Flick quick-send + animation, Windows toasts, quiet hours, OTP code copy, experimental phone notification mirroring over ADB (dumpsys parser), SMB share helper UI (custom share name, create/remove/firewall commands, UNC path, Open in Explorer), Drop, Home deck, expanded Device Overview and Diagnostics. Phone files: new folder, rename and send-folder over ADB. Native Activity page (filters, live search, CSV export, guarded clear) and Overview page (desk counters, connected computers with route badges, quick jumps, recent events). An SMB share manager on the Files page (list/create/remove folder shares) and pointer handoff over the tdv2 UDP lane with TLS fallback are in. Draggable shelf reordering, per-device shared folders, QR share and resume remain."),
    ("Phase 4 — Screen, input & ReZume", 15, 99.8, "in progress", "TLS, remote screen preview (~1 fps PNG over TLS), remote mouse control (click, drag, hover move, wheel) and keyboard (typed text, keys, combos), Cursor & Input and Keyboard pages, the opt-in tdv2 UDP input lane (token-authenticated JSON datagrams, --udp-input CLI, Local API status), ReZume handoff + auto-offer for links and files + active browser-tab capture, peer remote commands and SSH via OpenSSH with an SSH setup helper work. H.264 screen streaming (OpenH264, opt-in 10 fps stream over TLS decoded into the remote viewer) is in. H.265 phone mirroring, the phone camera source and a virtual display are in too (scrcpy 5.2 + rusty_h265, live-verified). General UI Automation tab detection remains; apps can be launched on the virtual display with the scrcpy start-app message from the Mirroring page."),
    ("Phase 5 — Phones, web, audio & camera", 12, 100.0, "done", "Basic TwinDesk Web (HTTPS, primary + named browser tokens with full/read-only permissions and per-token last-used tracking, status/Drop/clipboard/files/upload/screen snapshot with live ~1 fps refresh, copy-to-device buttons for recent text, JSON APIs incl. /api/peers, /api/routes and POST /api/notify, remote control via /api/input: click, touchpad drag/tap/right-click, keys, typed text), ADB discovery/info/snapshots + live ~1 fps preview/files/APK/input/pairing/unlock/app list & launch/experimental notification mirroring + scrcpy launcher, Mesh with simultaneous sessions + per-channel routing, an iPhone QR/join page, a Quick Deck page and a two-pane Phone Files page (phone storage over ADB ↔ PC folder, copy either way) a Remote page (QR to the TwinDesk Web touchpad/keyboard on a phone), Photos, Phone Apps and Mirroring pages (ADB media browse/copy, app launch/stop/uninstall + scrcpy window, live preview with tap/swipe/keys/text), a Mount page (ADB mirror folder + subst drive letter + 15 s auto-sync while mapped), a Messages page (open the phone's SMS app prefilled, read the inbox when Android allows) and a Start Apps page (Start menu shortcuts), a Calls page (call log over ADB, dialer shortcut), a Phone unlock page (wake + swipe, PIN over ADB), a Camera & Controller page (camera list, Camera app) an Audio page (test tone), in-app SMS conversations on the Messages page (thread list, reading, reply), gamepad forwarding over the tdv2 UDP lane (XInput), an Android overview page (phone info, auto-rotate, brightness, lock, settings shortcuts over ADB) and companion pages for iPhone and TV (TwinDesk Web QR/URL + honest status) work. Every catalogued page now has a native page. In-app H.264 phone mirroring is in (ADB screenrecord → OpenH264 decoder → live texture on the Mirroring page, auto-restart, tap-to-tap). The scrcpy server protocol (v2.7, bundled jar) adds hardware-encoded H.264, real touch drag, two-finger pinch and wheel scroll via scrcpy control messages; verified live on a Xiaomi Pad 6 (Android 14): session in 0.8 s, first frame 0.9 s, 800×504 stream, pinch/scroll/text/HOME accepted, screenrecord stream also live. Phone audio is in too: the scrcpy audio socket streams Opus packets decoded here with libopus (audiopus) and played on this computer's default output device through cpal (toggle on the Mirroring page; live on the Xiaomi Pad 6: 13 Opus packets in under 2 s). The ADB surface is live-verified on the same tablet too (device info, screencap, /sdcard listing, file round-trips, folder send, apps, notifications, SMS and call-log queries), which fixed the symlinked /sdcard listing, the --limit option Android 14 rejects on content query and the empty-inbox wording. Sound sharing between computers is in as well (WASAPI loopback capture, Opus 96 kb/s over the encrypted peer session, cpal playback, toggles and packet counters on the Audio page). The web companion now streams H.264 live video to the browser (WebCodecs on /screen.h264), and shared sound has a mute toggle and volume slider. Sound sharing can also send the default microphone, and the mapped mount drive auto-syncs every 15 s. Android app bridge, ANCS, iOS app/signing, camera-as-webcam and upstream Deck tiles remain."),
    ("Phase 6 — Advanced & ecosystem", 8, 96.5, "in progress", "Simultaneous multi-peer sessions with per-channel routing, one shared notification pool, shared pointer map with experimental edge handoff, loopback Local API (incl. /v1/input remote input), --api CLI client (incl. send/input/notify commands and activity filters), MCP stdio server (11 tools incl. twindesk_input and twindesk_send_files), declarative sandboxed plugin actions with a plugin store index, lite/full edition packaging, CHANGELOG, ADB swipe-unlock helper, restart-as-administrator (UAC) and an SMB share command helper started. Mesh manager page (opt-in lock/sleep/restart/shutdown of paired computers over the peer session) and a Login & UAC page (integrity readout, lock, restart as administrator) added. Script plugins (a .ps1 next to a manifest, run only after a two-step confirm) and a built-in SMB share manager are in. Script plugins can now be sandboxed JavaScript (.js) actions run in the pure-Rust Boa engine (only log() and notify(), loop/recursion limits), and the Mesh manager gained a Restart as admin action (UAC on the remote computer). Plugin store indexes can now be Ed25519-signed (verified when a store public key is set; --sign-store signs an index), and shared sound has per-computer volume sliders. AirPlay remains."),
];

impl TwinDeskApp {
    pub(crate) fn page_roadmap(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let total_w: f32 = PHASES.iter().map(|x| x.1 as f32).sum();
        let overall = PHASES.iter().map(|x| x.1 as f32 * x.2 / 100.0).sum::<f32>() / total_w * 100.0;

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("ui.roadmap.header")).size(10.5).color(p.faint).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    theme::badge(ui, &p, &tr("ui.roadmap.badge").replace("{}", crate::app::VERSION), p.accent);
                });
            });
            ui.label(theme::strong(tr("ui.roadmap.migrated").replace("{}", &format!("{overall:.0}")), 28.0, p.text));
            ui.add(egui::Label::new(RichText::new(tr("ui.roadmap.sub")).size(12.5).color(p.muted)).wrap());
            ui.add_space(6.0);
            theme::progress_bar(ui, &p, overall / 100.0, ui.available_width(), p.accent);
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.roadmap.stages_title"), Some(tr("ui.roadmap.stages_sub")));
            for (idx, (_name, weight, pct, status, note)) in PHASES.iter().enumerate() {
                let col = match *status { "done" => p.good, "in progress" => p.warn, _ => p.faint };
                ui.horizontal(|ui| {
                    ui.label(theme::strong(tr(&format!("ui.roadmap.p{idx}")), 13.5, p.text));
                    theme::badge(ui, &p, &tr("ui.roadmap.weight").replace("{}", &weight.to_string()), p.faint);
                    theme::badge(ui, &p, if *status == "done" { tr("ui.roadmap.status_done") } else if *status == "in progress" { tr("ui.roadmap.status_progress") } else { tr("ui.roadmap.status_planned") }, col);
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
            theme::section_title(ui, &p, tr("ui.roadmap.notyet_title"), Some(tr("ui.roadmap.notyet_sub")));
            for (title, body) in [
                (tr("ui.roadmap.ny1_title"), tr("ui.roadmap.ny1_body")),
                (tr("ui.roadmap.ny2_title"), tr("ui.roadmap.ny2_body")),
                (tr("ui.roadmap.ny3_title"), tr("ui.roadmap.ny3_body")),
                (tr("ui.roadmap.ny4_title"), tr("ui.roadmap.ny4_body")),
                (tr("ui.roadmap.ny5_title"), tr("ui.roadmap.ny5_body")),
                (tr("ui.roadmap.ny6_title"), tr("ui.roadmap.ny6_body")),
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
