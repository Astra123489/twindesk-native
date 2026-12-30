// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
use crate::app::TwinDeskApp;
use crate::theme;
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};
use std::sync::OnceLock;

/// Mirrors `tools/progress_data.json` (id, weight, percent, status, note). The test at the
/// bottom of this file fails if the two drift apart.
const PHASES: &[(&str, u32, f32, &str, &str)] = &[
    ("Phase 0 — Inventory & baseline", 10, 100.0, "done", "Repo cloned, 46 pages / 3,319 UI strings extracted, Electron baseline measured (895.6 MB WS / 452.3 MB private, 8 processes)."),
    ("Phase 1 — Vault & native core", 25, 100.0, "done", "Vault complete (85 notes + canvas + Progress card). Native Rust/egui core v0.104.0 built, tested (187 tests + 13 live-device tests), zero warnings, benchmarked at 74.4 MB WS / 84.2 MB private, 1 process."),
    ("Phase 2 — Desktop polish & background service", 10, 91.9, "in progress", "UI parity with Electron (Aether look, picked by the owner): design tokens, shell, core controls, Home, sectioned Settings, core pages and device pages (Audio two-card layout, Camera/Controller tabs, Phone hero, Mirroring stage, centred empty states on Photos/Calls/Android overview/Messages) shipped; remaining pages and screenshot verification are still open. Theme, accent, UI scale (90–150%), tray, close-to-tray, autostart, clipboard filters/limits, Home deck customization, OS toast toggle, settings persistence, app lock (PIN lock screen, idle auto-lock, Ctrl+L, --set-pin), Settings → Maintenance (clear logs/history, reset Home/routing, copy profile summary, backup & restore profile, restart as administrator), navigation, page titles, page subtitles, Settings section titles, Home card headings and Keyboard, Cursor & Input Deck, Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Mesh manager, Files, Phone, Phone Files, Photos, Phone Apps, Mirroring, Mount, Messages, Start Apps, Audio, Calls, Camera & Controller, Login & UAC, Phone unlock, iPhone home, Share apps, iPhone calls, iPhone overview, Android overview, TV overview, iPhone mirroring, iPhone messages, Remote, About, Roadmap, Activity and Overview page labels in all 18 upstream languages (1796 in-page keys per language) plus localised relative timestamps, update-check + download + Ed25519 signing + auto-install, release packager, per-user installer script, Explorer “Send with TwinDesk” context menu, --send/--flick CLI and --firewall-cmd firewall helper work. Accessibility: keyboard focus ring on custom buttons and toggles, Space/Enter activation and a larger-buttons-and-hit-targets option in Settings; status lines of the newest pages (Calls, Messages, Mount, Start Apps, companion pages, SMB share manager, plugin scripts) and the toasts of Connection, Drop, Clipboard, Terminal, ReZume, Quick Deck, Keyboard, Home, Cursor & Input, Mesh, Devices, TwinDesk Web, Notifications and Diagnostics are localised. The Files and Settings page toasts are localised too, so every page's toasts follow the language picker. The two-instance check ran two live app processes through the Local API (new POST /v1/connect, POST /v1/pairing, pairing_code in /v1/status): pairing by code, clipboard, Drop, a file via Flick, remote input and screen sharing all crossed between them. Home and Quick Deck inline hints are localised too (16 keys). Cursor & Input, Keyboard and Screen inline hints are localised too (21 keys). Settings Maintenance, App lock (PIN) and Updates blocks plus the clear/reset/copy buttons and PIN form labels are localised too (39 keys). The rest of the Settings page (Appearance, Behaviour, Folders, update badges, file dialogs, language subtitle, catalogue notes) and the Local API store hints and the PIN SET / NO PIN badges are localised too (61 keys). Activity lines carry an i18n key: all 54 literal activity call sites in app.rs and all 92 literal page activity sites across 25 pages are converted (pairing, clipboard, Drop, files, remote screen, lock, web/API, phone streams, updates, ReZume, pointer, remote input, Drive, mirroring, Phone Apps, Local API plugins, Settings, Files, Cursor & Input, Web, Deck, Screen, Mesh, Terminal, Keyboard, Devices, Clipboard, Connection), 113 new ui.act.* keys in 18 languages (1796 in-page keys per language). Every item of this phase is closed; only the developer roadmap notes stay English by design."),
    ("Phase 3 — Desktop feature parity", 20, 100.0, "done", "Clipboard text + live images with replayable history, filters, DPAPI encryption at rest, chunked files, Send folder, two-way Drive sync with auto-sync + conflict copies + .trash tombstones, Shared folders, Flick quick-send + animation, Windows toasts, quiet hours, OTP code copy, experimental phone notification mirroring over ADB (dumpsys parser), SMB share helper UI (custom share name, create/remove/firewall commands, UNC path, Open in Explorer), Drop, Home deck, expanded Device Overview and Diagnostics. Phone files: new folder, rename and send-folder over ADB. Native Activity page (filters, live search, CSV export, guarded clear) and Overview page (desk counters, connected computers with route badges, quick jumps, recent events). An SMB share manager on the Files page (list/create/remove folder shares) and pointer handoff over the tdv2 UDP lane with TLS fallback are in. The File Shelf is draggable (⠿ handle, order persisted) and shared folders are per device (a folder added while connected belongs to that computer; global ones read 'Any computer'). The two-instance check ran two live app processes through the Local API (new POST /v1/connect, POST /v1/pairing, pairing_code in /v1/status): pairing by code, clipboard, Drop, a file via Flick, remote input and screen sharing all crossed between them. The File Shelf can be reordered by dragging, shared folders are per device, the Files page shows a QR code of the TwinDesk Web URL for phones, and transfers are resumable (the receiver answers FileStart with a FileResume offset equal to its .part size, the sender seeks there and continues, and the .part is renamed when complete). Every item of this phase is closed."),
    ("Phase 4 — Screen, input & ReZume", 15, 92.9, "in progress", "TLS, remote screen preview (~1 fps PNG over TLS), remote mouse control (click, drag, hover move, wheel) and keyboard (typed text, keys, combos), Cursor & Input and Keyboard pages, the opt-in tdv2 UDP input lane (token-authenticated JSON datagrams, --udp-input CLI, Local API status), ReZume handoff + auto-offer for links and files + active browser-tab capture, peer remote commands and SSH via OpenSSH with an SSH setup helper work. H.264 screen streaming (OpenH264, opt-in 10 fps stream over TLS decoded into the remote viewer) is in. H.265 phone mirroring, the phone camera source and a virtual display are in too (scrcpy 5.2 + rusty_h265, live-verified). The two-instance check ran two live app processes through the Local API (new POST /v1/connect, POST /v1/pairing, pairing_code in /v1/status): pairing by code, clipboard, Drop, a file via Flick, remote input and screen sharing all crossed between them. Screen capture now goes through DXGI Desktop Duplication on the GPU (one shared D3D11 device, pointer-only frames skipped, the last frame reused when the desktop is unchanged, GDI BitBlt fallback, capture backend shown on the Screen page; verified on an NVIDIA RTX 3050 at 1920×1080 → 1280×720). Hardware H.264 and HEVC encoding through Media Foundation encoder MFTs is in: `services/mf_encode.rs` enumerates hardware encoder MFTs with MFTEnumEx, creates them by CLSID with CoCreateInstance (the IMFActivate objects do not answer QueryInterface for IMFAttributes), unlocks the asynchronous MFT through IMFTransform::GetAttributes + MF_TRANSFORM_ASYNC_UNLOCK, drives it with the NeedInput/HaveOutput event pump, converts RGB→NV12 and normalises output to Annex-B. Verified live on this PC with the NVIDIA H.264 and NVIDIA HEVC Encoder MFTs (320×240 roundtrip decoded by OpenH264 and rusty_h265); the software OpenH264 encoder stays the default and fallback. The PC-to-PC screen stream can now be H.265 too: `Wire::VideoFrame` carries a codec tag, the receiver decodes H.265 with rusty_h265, and the Screen page has Hardware encoder and H.265 toggles plus an active-encoder badge. Still open on the punch list: remote login/UAC screens (full KVM, needs a system service). General UI Automation tab detection remains; apps can be launched on the virtual display with the scrcpy start-app message from the Mirroring page."),
    ("Phase 5 — Phones, web, audio & camera", 12, 77.4, "in progress", "Basic TwinDesk Web (HTTPS, primary + named browser tokens with full/read-only permissions and per-token last-used tracking, status/Drop/clipboard/files/upload/screen snapshot with live ~1 fps refresh, H.264 live video via WebCodecs on /screen.h264, copy-to-device buttons for recent text, JSON APIs incl. /api/peers, /api/routes and POST /api/notify, remote control via /api/input), ADB discovery/info/snapshots + live ~1 fps preview/files/APK/input/pairing/unlock/app list & launch/experimental notification mirroring + scrcpy launcher, Mesh with simultaneous sessions + per-channel routing, an iPhone QR/join page, a Quick Deck page and a two-pane Phone Files page (phone storage over ADB ↔ PC folder, copy either way) a Remote page (QR to the TwinDesk Web touchpad/keyboard on a phone), Photos, Phone Apps and Mirroring pages (ADB media browse/copy, app launch/stop/uninstall + scrcpy window, live preview with tap/swipe/keys/text), a Mount page (ADB mirror folder + subst drive letter + 15 s auto-sync while mapped), a Messages page (open the phone's SMS app prefilled, read the inbox when Android allows), a Start Apps page (Start menu shortcuts), a Calls page (call log over ADB, dialer shortcut), a Phone unlock page (wake + swipe, PIN over ADB), a Camera & Controller page (camera list, Camera app) an Audio page (test tone + shared sound with mute, 0–100 % volume and per-computer volume sliders, microphone sharing), in-app SMS conversations on the Messages page (thread list, reading, reply), gamepad forwarding over the tdv2 UDP lane (XInput), an Android overview page (phone info, auto-rotate, brightness, lock, settings shortcuts over ADB) and companion pages for iPhone and TV (TwinDesk Web QR/URL + honest status) work. Every catalogued page now has a native page. In-app H.264 phone mirroring (ADB screenrecord → OpenH264 decoder → live texture on the Mirroring page, auto-restart, tap-to-tap), the scrcpy server protocol (v5.2, bundled server: hardware-encoded H.264/H.265, real touch drag, two-finger pinch, scroll, keys, text, audio, camera source, virtual display, start-app message) and sound sharing between computers (WASAPI loopback or microphone → Opus → TLS → playback) are in. TwinDesk Web also has a phone-sized Quick Deck page (/deck) and an image clipboard (GET /clipboard.png, POST /api/clipboard-image). Browsers pair with a one-time 6-digit code and receive their own token, and the web home page plays the computer's shared sound (or microphone) from GET /audio.opus with WebCodecs AudioDecoder. The two-instance check ran two live app processes through the Local API (new POST /v1/connect, POST /v1/pairing, pairing_code in /v1/status): pairing by code, clipboard, Drop, a file via Flick, remote input and screen sharing all crossed between them. Still open on the punch list: phone camera as a PC webcam (needs a virtual-camera driver); a true driver-based live mount (WinFsp/Dokan, driver); Android companion app and in-app SMS sending; Bluetooth calling (HFP); iPhone ANCS, iMessage, iOS app/signing and AirPlay. Verified live on a connected Xiaomi Pad 6 (Android 14): the remaining ADB surface (URL open in Chrome, tap + typed text in the browser address bar, swipe scrolling Settings, wake + swipe unlock gesture — the tablet's lock is a pattern, so the swipe stops at the keyguard, and APK install via adb install -r), scrcpy start-app on a virtual display (Settings resumed on Display #12 while the stream kept producing frames) and the mount auto-sync (subst drive letter, new/changed/deleted files pulled, visible through the drive letter). The unlock swipe now scales with the reported screen size, so tablets unlock too. An Android companion app (`companion/android`, built with the SDK command line tools into TwinDeskCompanion.apk) pairs with the new TLS phone hub (`net/phone_hub.rs`, one-time code → token, Android overview hub card): pairing, connection and an SMS request round-trip were verified live on the Xiaomi Pad 6; notification forwarding needs MIUI's autostart permission and is not yet verified on that tablet."),
    ("Phase 6 — Advanced & ecosystem", 8, 80.0, "in progress", "Simultaneous multi-peer sessions with per-channel routing, one shared notification pool, shared pointer map with experimental edge handoff, loopback Local API (incl. /v1/input remote input), --api CLI client (incl. send/input/notify commands and activity filters), MCP stdio server (11 tools incl. twindesk_input and twindesk_send_files), declarative sandboxed plugin actions with a plugin store index, lite/full edition packaging, CHANGELOG, ADB swipe-unlock helper, restart-as-administrator (UAC) and an SMB share command helper started. Mesh manager page (opt-in lock/sleep/restart/shutdown of paired computers over the peer session) and a Login & UAC page (integrity readout, lock, restart as administrator) added. Script plugins (a .ps1 next to a manifest, run only after a two-step confirm) and a built-in SMB share manager are in. Script plugins can now be sandboxed JavaScript (.js) actions run in the pure-Rust Boa engine (only log() and notify(), loop/recursion limits), and the Mesh manager gained a Restart as admin action (UAC on the remote computer). Plugin store indexes can now be Ed25519-signed (verified when a store public key is set; --sign-store signs an index), and shared sound has per-computer volume sliders. The two-instance check ran two live app processes through the Local API (new POST /v1/connect, POST /v1/pairing, pairing_code in /v1/status): pairing by code, clipboard, Drop, a file via Flick, remote input and screen sharing all crossed between them. Still open on the punch list: AirPlay screen mirroring (needs iPhone/AirPlay receiver work)."),
];

/// One open or closed entry of `tools/remaining.json`.
struct PunchItem {
    area: String,
    title: String,
    effort: u32,
    closed: bool,
    blocker: Option<String>,
}

struct PunchList {
    shipped_points: u32,
    items: Vec<PunchItem>,
}

impl PunchList {
    fn total_points(&self) -> u32 {
        self.items.iter().map(|i| i.effort).sum()
    }

    fn closed_points(&self) -> u32 {
        self.items.iter().filter(|i| i.closed).map(|i| i.effort).sum()
    }

    fn open_points(&self) -> u32 {
        self.total_points() - self.closed_points()
    }

    fn closed_count(&self) -> usize {
        self.items.iter().filter(|i| i.closed).count()
    }

    /// Honest overall score: (shipped points + closed points) / (shipped points + all points).
    fn overall(&self) -> f32 {
        let total = self.shipped_points + self.total_points();
        if total == 0 {
            100.0
        } else {
            (self.shipped_points + self.closed_points()) as f32 / total as f32 * 100.0
        }
    }

    /// Open items, grouped by area and heaviest first inside each area.
    fn open_items(&self) -> Vec<&PunchItem> {
        let mut v: Vec<&PunchItem> = self.items.iter().filter(|i| !i.closed).collect();
        v.sort_by(|a, b| a.area.cmp(&b.area).then(b.effort.cmp(&a.effort)).then(a.title.cmp(&b.title)));
        v
    }
}

fn punch_list() -> &'static PunchList {
    static LIST: OnceLock<PunchList> = OnceLock::new();
    LIST.get_or_init(|| {
        let raw: serde_json::Value = serde_json::from_str(include_str!("../../../tools/remaining.json")).unwrap_or(serde_json::Value::Null);
        let shipped_points = raw["shipped_points"].as_u64().unwrap_or(0) as u32;
        let mut items = Vec::new();
        for it in raw["items"].as_array().into_iter().flatten() {
            items.push(PunchItem {
                area: it["area"].as_str().unwrap_or("Other").to_string(),
                title: it["title"].as_str().unwrap_or("(untitled)").to_string(),
                effort: it["effort"].as_u64().unwrap_or(1) as u32,
                closed: it["state"].as_str() == Some("closed"),
                blocker: it["blocker"].as_str().filter(|b| !b.is_empty()).map(|b| b.to_string()),
            });
        }
        PunchList { shipped_points, items }
    })
}

impl TwinDeskApp {
    pub(crate) fn page_roadmap(&mut self, ui: &mut Ui) {
        let p = self.p;
        let ui_lang = self.data.settings.language.clone();
        let tr = |key: &str| crate::services::i18n_ui::tr(&ui_lang, key);
        let list = punch_list();
        let overall = list.overall();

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
            ui.add_space(4.0);
            ui.add(egui::Label::new(
                RichText::new(
                    tr("ui.roadmap.punch_sub")
                        .replacen("{}", &list.closed_count().to_string(), 1)
                        .replacen("{}", &list.items.len().to_string(), 1)
                        .replacen("{}", &list.open_points().to_string(), 1)
                        .replacen("{}", &list.total_points().to_string(), 1),
                )
                .size(12.0)
                .color(p.muted),
            ).wrap());
        });
        ui.add_space(12.0);

        theme::card_frame(&p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::section_title(ui, &p, tr("ui.roadmap.punch_title"), None);
            let open = list.open_items();
            if open.is_empty() {
                ui.label(RichText::new(tr("ui.roadmap.status_done")).size(12.0).color(p.good));
            }
            let mut last_area: Option<&str> = None;
            for it in open {
                ui.horizontal(|ui| {
                    if last_area != Some(it.area.as_str()) {
                        ui.label(RichText::new(&it.area).size(12.0).color(p.faint).strong());
                        last_area = Some(it.area.as_str());
                    } else {
                        ui.label(RichText::new("·").size(12.0).color(p.faint));
                    }
                    ui.label(RichText::new("◇").size(12.0).color(p.warn));
                    ui.add(egui::Label::new(RichText::new(&it.title).size(12.5).color(p.text)).wrap());
                    theme::badge(ui, &p, &tr("ui.roadmap.punch_effort").replacen("{}", &it.effort.to_string(), 1), p.faint);
                    if let Some(b) = &it.blocker {
                        theme::badge(ui, &p, &tr("ui.roadmap.punch_blocked").replacen("{}", b, 1), p.warn);
                    }
                });
                ui.add_space(3.0);
            }
        });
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

        let _ = (CornerRadius::same(0), Margin::same(0), Stroke::NONE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roadmap_phase_table_matches_progress_data() {
        let data: serde_json::Value = serde_json::from_str(include_str!("../../../tools/progress_data.json")).expect("progress_data.json parses");
        let phases = data["phases"].as_array().expect("phases array");
        assert_eq!(phases.len(), PHASES.len(), "phase count drifted from progress_data.json");
        let mut total_w = 0u32;
        for (i, ph) in phases.iter().enumerate() {
            assert_eq!(ph["id"].as_str().unwrap(), i.to_string(), "phase order");
            let (_name, weight, pct, status, _note) = PHASES[i];
            assert_eq!(ph["weight"].as_u64().unwrap() as u32, weight, "weight of phase {i}");
            assert!((ph["percent"].as_f64().unwrap() as f32 - pct).abs() < 0.051, "percent of phase {i} drifted from progress_data.json");
            assert_eq!(ph["status"].as_str().unwrap(), status, "status of phase {i}");
            total_w += weight;
        }
        assert_eq!(total_w, 100, "phase weights must sum to 100");
    }

    #[test]
    fn roadmap_overall_matches_honest_metric_in_progress_data() {
        let data: serde_json::Value = serde_json::from_str(include_str!("../../../tools/progress_data.json")).expect("progress_data.json parses");
        let list = punch_list();
        assert!(!list.items.is_empty(), "punch list is empty");
        assert!(list.items.iter().all(|i| (1..=5).contains(&i.effort)), "effort must be 1..=5");
        let expected = data["overall_percent"].as_u64().expect("overall_percent") as f32;
        assert!((list.overall() - expected).abs() <= 0.51, "roadmap overall {} vs progress_data.json {}", list.overall(), expected);
        if list.open_items().is_empty() {
            assert_eq!(expected as u32, 100);
        } else {
            assert!(list.overall() < 100.0, "overall must stay below 100% while the punch list has open items");
        }
    }
}
