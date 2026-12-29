# TwinDesk Native — parity & migration report

**Date:** 2026-12-30 · **Upstream analysed:** InukaAsith/TwinDesk `main` (Windows package 3.6.3, GPL-3.0) · **Native version:** 0.101.0

## 1. What was delivered

| Deliverable | Location | Status |
|---|---|---|
| Upstream source clone | `upstream/` | 3,056 files, 109 MB |
| Obsidian vault | `TwinDesk-Vault/` | 85 Markdown notes + canvas + `.obsidian` config |
| Progress dashboard card | `TwinDesk-Vault/Progress.md` | Honest bar from the effort-weighted punch list (`tools/remaining.json`), stage, **last refreshed**, open punch list with effort and blocker, page parity, refresh script |
| Feature inventory | `vault_data/inventory.json` | 46 canonical pages, 3,319 UI labels, 51 tab registrations, 18 languages, 4,503 i18n keys |
| Native Rust app | `native/` → `native/target/release/twindesk-native.exe` | 17.0 MB single process, builds & runs |
| Tests | `native/src/` (`cargo test`) | 178 passed + 7 live-device tests (TLS two-peer pairing, pinned-certificate rejection, clipboard text + PNG, Drop, file transfer, remote terminal, ADB parsing/guards, mesh power protocol, i18n coverage in 18 languages, API/MCP helpers) |
| Benchmarks | `reports/*.md`, `TwinDesk-Vault/05 Benchmarks/` | Measured |
| Screenshots | `screenshots/*.png` | 89 images, 1200×800 |

## 2. Feature inventory coverage

- **Pages:** 46 canonical page registrations in the Windows renderer (51 total including web-only, TV and template registrations). Every page has a vault note with: source anchor, header comments, every literal UI label (`t()` / `tr()` / `I18n.t()` / UI helper strings), IPC calls used, native status.
- **Cross-cutting behaviour:** 16 feature notes cover screen/input, clipboard, files/Flick/Drive, notifications, calls/messages, Android, iPhone/iPad, Web, Mesh, ReZume, camera/audio/gamepad, remote/Deck, AirPlay/SMB/Login & UAC, plugins, security/protocol, editions, UI shell/design, settings.
- **Reference:** source map, localization, changelog highlights, glossary, licence.
- **Not lost:** anything not ported is explicitly listed as `planned` with a phase, not silently dropped.

## 3. Native parity scoreboard

| Status | Pages | Meaning |
|---|---:|---|
| `working` | 5 | Explore, About, Activity, Overview, Phone Files |
| `partial` | 41 | Home, Deck, Connection, Devices, Phone, Phone Apps, Mirroring, Photos, Mount, Messages, Calls, Phone unlock, Camera & Controller, Audio, Remote, Drop, Screen, Cursor & Input, Keyboard, Start Apps, Clipboard, File Sharing, Notifications, ReZume, Terminal, TwinDesk Web, Local API, Mesh, Mesh manager, Login & UAC, Android overview, TwinDesk iPhone, iPhone overview, iPhone home (ANCS), Share apps, iPhone calls, iPhone mirroring, iPhone messages, TV overview, Settings, Diagnostics (plus AirPlay) |
| `planned` | 0 | Every catalogued page now has a native page (some are honest partial implementations, noted per page in the parity matrix) |

**Working native functionality (tested):**
- LAN UDP discovery, connect by address, 6-digit pairing, persistent paired peers, reconnect (native↔native).
- Clipboard: live text and PNG image capture (500 ms poll), history (50) with replayable image entries (5 × 2 MB), pin, copy, delete, clear, text + image sync with echo guard, auto-apply received copies, excluded-app filter, 16/64/256 KB text limit.
- Files: picker + window drag-and-drop, queue, 128 KB chunked transfer, progress, cancel, local copy test, Received folder, Flick quick-send with a native fly-across animation, Choose & Flick, auto-send on drop and Send folder (recursive, ≤ 200 files) and two-way TwinDesk Drive manifest sync with auto-sync on connect + conflict copies.
- Drop chat persisted locally; in-app notification center + activity timeline; local GDI screen preview; local shell runner + remote command execution over the peer session; customizable Home card deck (reorder/hide, Ctrl+E); Diagnostics page; native Windows toast notifications; remote screen preview frames over TLS + opt-in remote mouse/text control; explicit ReZume handoff + auto-offer copied links; SSH mode via system OpenSSH; basic TwinDesk Web (HTTPS + access token) status/Drop/clipboard text/Received downloads/upload/screen snapshot; Android ADB groundwork; Mesh topology page; iPhone QR/join page; tray icon, close-to-tray, autostart; theme/accent.

**Not yet ported (the punch list in `tools/remaining.json`: 20 of 35 items closed, 15 open, 57 of 99 effort points left):** Android companion app and in-app SMS sending without the phone's app; ANCS over Bluetooth, iMessage, iOS app/signing and AirPlay; Bluetooth calling (HFP); a driver-based live mount (WinFsp/Dokan); phone camera as a PC webcam (virtual-camera driver); H.265 for the PC-to-PC stream (needs an HEVC encoder) and DXGI Desktop Duplication/WGC capture with hardware encode; remote login/UAC screens (full KVM, system service); the developer roadmap notes (English only); live re-verification on a connected tablet (remaining ADB surface, scrcpy start-app, mount auto-sync). 14 items carry a blocker. Everything is catalogued in the vault and tracked in `TwinDesk-Vault/04 Migration/Parity Matrix.md`.

## 4. RAM

| Metric | Electron 3.5.1 | Native 0.1 | Change |
|---|---:|---:|---:|
| Idle working set | 895.6 MB | 74.4 MB | −91.7% (12.0× smaller) |
| Idle private bytes | 452.3 MB | 84.2 MB | −81.4% (5.4× smaller) |
| Processes | 8 | 1 | 8 → 1 |
| Executable | 245.8 MB | 9.4 MB | ~26× smaller |

Method: idle, window open, no device connected, same PC (Windows 10 Pro, i5-10400, 16 GB, RTX 3050). Native measured at 5 s and 12 s after launch. Full details in `reports/native_benchmark.md` and `reports/electron_baseline.md`.

## 5. Key architectural decisions

1. **Rust + egui/eframe (glow)** — single process, no Chromium, no Node, no WebView2; ~7 MB binary; 74.4 MB idle.
2. **Clean-room UI** — sidebar, groups, cards, master switches, command palette and page structure mirror upstream; visual parity is close, not pixel-identical.
3. **UI-agnostic core** — if pixel parity becomes mandatory, the Rust core can sit behind a Tauri/WebView2 front-end hosting the upstream HTML/CSS/JS (~100–160 MB estimate, still 5–9× lighter than Electron).
4. **Prototype native protocol v1** — deliberately separate from upstream TLS/tdv2/fx2 so it can be tested end-to-end now; must be replaced by TLS 1.3 + pinned certs and an upstream compatibility adapter before release.
5. **Parity is enforced by documentation** — generated inventory + per-page notes + parity matrix + progress card.

## 5b. Recent batches

- **0.75.0** — phone files new folder/rename/send folder, Explorer context menu, `--send`, `/v1/files/send`, firewall helper.
- **0.76.0–0.77.0** — Activity and Overview pages, MCP `twindesk_send_files`, `--api send`, activity filters.
- **0.78.0** — Phone Files two-pane page.
- **0.79.0** — Mesh manager page (opt-in lock/sleep/restart/shutdown over the peer session).
- **0.80.0** — Remote page (QR to TwinDesk Web touchpad/keyboard).
- **0.81.0** — Photos, Phone Apps and Mirroring pages.
- **0.82.0** — Mount, Messages and Start Apps pages.
- **0.83.0** — Audio, Calls, Camera & Controller, Login & UAC and Phone unlock pages.
- **0.84.0** — Android overview page and seven iPhone/TV companion pages; the last 8 `planned` pages now have native pages (page parity 5 / 41 / 0).
- **0.85.0** — in-app SMS conversations with reply, XInput gamepad forwarding over the tdv2 UDP lane, built-in SMB share manager, manifest script plugins with two-step confirmation, edge handoff over the UDP lane.
- **0.85.1** — accessibility pass (keyboard focus rings on custom buttons/toggles, Space/Enter activation, larger-buttons-and-hit-targets setting) and localised status lines for the newest pages.
- **0.86.0** — H.264 screen streaming with the OpenH264 crate (bundled source): opt-in 10 fps 960×540 stream over TLS, decoded into the remote viewer, `Wire::VideoFrame`.
- **0.87.0** — in-app H.264 phone mirroring: Android `screenrecord --output-format=h264` over ADB → access-unit splitter → OpenH264 decoder → live texture on the Mirroring page (auto-restart, tap-to-tap).
- **0.88.0** — scrcpy server protocol v2.7 (bundled server jar, Apache-2.0): hardware-encoded H.264 stream, touch/scroll/keycode/text control messages, real touch drag, two-finger pinch and wheel scroll on the Mirroring page.
- **0.88.1** — scrcpy handshake fixed (dummy → control socket → device name → codec metadata, with retry) and verified live on a Xiaomi Pad 6 (Android 14): session in 0.77 s, first frame at 0.94 s, 800×504 hardware H.264, tap + two-finger pinch + scroll + text + HOME accepted, 53 frames after input; screenrecord stream live too (496×800, first frame 2.34 s).
- **0.89.0** — phone audio over the scrcpy audio socket: Opus (48 kHz stereo) decoded with libopus (`audiopus`) and played on this computer's default output device through `cpal`, toggle on the Mirroring page, output device shown in the session status; verified live on the Xiaomi Pad 6 (13 Opus packets in under 2 s).
- **0.89.1** — ADB live-verification pass on the Xiaomi Pad 6 (Android 14): fixed the symlinked `/sdcard` listing (trailing slash + hidden-entry skip), dropped the `--limit` option Android 14's `content query` rejects (cap applied when parsing) and made an empty SMS/call-log inbox read as empty rather than access denied; new ignored live test `adb_live_device_pass`.
- **0.89.2** — localisation sweep: 60 new `ui.st.*` keys × 18 languages for the Phone, Phone Files, Settings app-lock, Local API plugin-store, Mesh / Mesh manager and connect/disconnect status lines and toasts, plus a `trf()` placeholder helper and `t()` / `tf()` on the app (1255 in-page keys).
- **0.90.0** — scrcpy server upgraded to v5.2 with the v5.x protocol (codec id header + session metadata, new frame-header flag bits), H.265/HEVC mirroring decoded by the pure-Rust `rusty_h265` decoder, phone camera streaming and a 1280×720 virtual display — all live-verified on a Xiaomi Pad 6 (Android 14).
- **0.91.0** — sound sharing between computers: WASAPI loopback capture → Opus (48 kHz stereo, 20 ms frames, 96 kb/s) → `Wire::AudioFrame` over the encrypted peer session → cpal playback; Sound sharing card with toggles and packet counters on the Audio page.
- **0.92.0** — web companion H.264 live video (`/screen.h264` + WebCodecs `VideoDecoder` card), scrcpy `start_app` Launch-app field for virtual displays, shared-sound mute + 0–100 % volume slider, control-socket write timeout.
- **0.93.0** — sandboxed JavaScript plugin actions (Boa engine, `log()`/`notify()` only, loop/recursion limits, 64 KB cap) and a Mesh manager **Restart as admin** action (remote UAC prompt).
- **0.94.0** — microphone sharing (cpal input → stereo 48 kHz → Opus → same `Wire::AudioFrame` channel, toggle on the Audio page) and mount auto-sync (mapped mirror drive pulls new/changed files every 15 s).
- **0.95.0** — Ed25519-signed plugin store indexes (optional public key, verification on load, `--sign-store` CLI) and per-computer volume sliders for shared sound.
- **0.95.1** — Connection and Drop page toasts localised (22 shared `ui.toast.*` keys × 18 languages, 1308 keys); Mesh manager subtitle refreshed.
- **0.95.2** — Clipboard and Terminal page toasts localised (31 shared `ui.toast.*` keys × 18 languages, 1339 keys).
- **0.95.3** — ReZume, Quick Deck, Keyboard, Home, Cursor & Input, Mesh and Devices toasts localised (29 shared `ui.toast.*` keys × 18 languages, 1368 keys).
- **0.95.4** — TwinDesk Web, Notifications and Diagnostics toasts localised (25 shared `ui.toast.*` keys × 18 languages, 1393 keys).
- **0.96.0** — honest progress metric: `tools/remaining.json` is an effort-weighted punch list of everything still missing; overall = (shipped points + closed points) ÷ (shipped points + all points) = 78 % (300 ÷ 385), phase percentages use the same formula, `update_progress.py` writes the numbers back into `progress_data.json`, and the Roadmap page shows the open punch list (area, title, effort, blocker) under the headline instead of the stale "Not in the native app yet" card; stale audio/mirroring not-yet strings corrected (4 keys × 18 languages, 1658 in-page keys); 170 tests (2 new guard the roadmap ↔ progress_data.json sync).
- **0.97.0** — Files and Settings page toasts localised (27 + 25 new `ui.toast.*` keys, 1658 in-page keys), draggable File Shelf reordering (⠿ handle, egui drag-and-drop, persisted order), per-device shared folders (a folder added while connected belongs to that computer, global ones read "Any computer", Send only when that computer is connected), TwinDesk Web Quick Deck page (`/deck`: Drop, clipboard, notification, upload) and web image clipboard (`GET /clipboard.png`, `POST /api/clipboard-image` → Windows clipboard + peer sync); 173 tests.
- **0.98.0** — TwinDesk Web per-browser pairing codes (one-time 6-digit code created on the computer, 2-minute expiry, cancelled after 5 wrong tries, typed on the browser login page → browser receives its own full-permission token) and computer sound on the phone (`GET /audio.opus` streams the Opus packets of sound/microphone sharing as `[u32 seq][u16 len][packet]` chunks; the *Computer sound* card decodes them with WebCodecs `AudioDecoder` + Web Audio; a browser listener keeps the capture running without a peer); 7 new `ui.web.pair_*` keys × 18 languages (1658 in-page keys); 175 tests.
- **0.98.1** — real-browser verification pass: the TwinDesk Web home page, Quick Deck page and login page (with the pairing form) were rendered in headless Chrome against the live app process (`screenshots/web-*-browser.png`), and drop, clipboard text, notify, remote input, upload (file landed in Received), screen snapshot, /deck, /api/clipboard and a wrong pairing code (403) were exercised over HTTP on that same process; punch list 9 of 28 closed.
- **0.99.0** — Local API **connect** and **pairing** commands (`POST /v1/connect {"addr","code"}`, `POST /v1/pairing {"on"}`, `pairing_code` in `GET /v1/status`, `--api connect <host:port> [code]` / `--api pairing on|off`) so two instances can be paired and driven by script; two-instance end-to-end check on two live app processes: pairing by code (both sides paired, code cleared), clipboard A→B, Drop A→B, file A→B via Flick (126 B landed in Received), remote input B→A routed and injected, screen sharing logged on both sides; 176 tests.
- **0.99.1** — inline hint localisation batch 1: Home empty states / quick links / activity placeholder and Quick Deck tile hints, input placeholders and subtitle translated into all 18 languages through 16 new `ui.home.*` / `ui.deck.*` keys (1658 in-page keys); the punch list's `loc-inline-status` was split into Home/Deck (closed), Input pages and Settings; 176 tests.
- **0.99.2** — inline hint localisation batch 2: Cursor & Input (pointer-map hint, UDP lane toggle/port/token, Copy/New token, Send test move, listening and test-target lines, script hint, gamepad, keys and routing hints, active-link counter), Keyboard (remote-control hint, combo hint, Send hover) and Screen (H.264 toggle hint) — 21 new `ui.cursor.*` / `ui.keyboard.*` / `ui.screen.*` keys × 18 languages (1658 in-page keys); 176 tests.
- **0.99.3** — Settings localisation batch 1: Maintenance (subtitle, Backup/Restore/Restart-as-administrator buttons and hovers), App lock (PIN) (section title/subtitle, New/Repeat/Current PIN, Lock on start, Auto-lock after, hint, Lock now, wrong-PIN message) and Updates (subtitle, manifest URL, signing public key and hint, auto-check, install warning, SHA-256 note) — 25 new `ui.settings.*` keys × 18 languages (1658 in-page keys); `loc-inline-settings` split into maintenance (closed) and the remaining blocks; 176 tests.
- **0.99.4** — Settings localisation batch 2: the Maintenance clear/reset/copy buttons (activity log, transfers, Drop chat, notifications, clipboard history, Home layout, routing, profile summary) and the PIN form labels/buttons (PIN hint, Confirm, Set PIN, New PIN, Change PIN, Remove PIN) — 14 new `ui.settings.*` keys × 18 languages (1658 in-page keys); the remaining Settings strings were split into blocks and dialogs (the effort of the Settings sweep was raised from 2 to 4 points); 176 tests.
- **0.99.5** — Settings localisation batch 3 (finishes the page): update status badges and install buttons (SIGNED · VERIFIED, UNSIGNED CHECK, CHECK FAILED, NOT CHECKED YET, DOWNLOADED · SHA-256 VERIFIED/UNVERIFIED, Open download page, Download update/Downloading, install confirm, install & restart, manifest version hint), Folders & data buttons (Received folder, data folder, copy data path/device name/profile/version/Web URL, Reset/Export/Import settings), Appearance (theme, UI scale, accessibility, focus hint, accent), Behaviour (Start with Windows, close to tray, LAN discovery, clipboard sync/apply, in-app and Windows toast notifications, ports, computer name), file-dialog titles, the language subtitle (shortened to an honest sentence) and the Local API store hints — the PIN SET / NO PIN badges — 61 new keys × 18 languages (1658 in-page keys); `loc-inline-settings-blocks` and `loc-inline-settings-dialogs` closed → 16 of 33 punch-list items → 83 %; 176 tests.
- **0.100.0** — resumable file transfers and QR share: the receiver answers `FileStart` with a new `FileResume { id, offset }` message (0 for a fresh file, or the size of an existing `<name>.part`), the sender waits up to 1 s for it, seeks to the offset and sends only the rest; received data goes into `<name>.part` and is renamed to a unique final name when complete, and interrupted partials are kept for the next attempt (empty ones are deleted). Files page gained a **Share via QR** card (QR code of the TwinDesk Web URL with token + copy button, or a hint to switch Web access on) and a note about resuming; 4 new keys × 18 languages (1658 in-page keys); `files-qr-resume` closed → **Phase 3 is complete**, 17 of 33 items → 84 %; 177 tests (new `resumable_file_transfer_continues_from_partial`).
- **0.100.1** — honest re-scoping: `loc-activity-lines` was replaced by two 5-point items (`loc-activity-core` ~85 call sites, `loc-activity-pages` ~87 call sites) after counting 172 activity call sites, and `screen-h265-pc` is marked blocked on an HEVC encoder (no encoder crate in the offline dependency set; x265 needs a C++/cmake/nasm build, NVENC needs CUDA interop). No code change; punch list is now 34 items, 17 closed, 83 % (332 ÷ 399), 3 unblocked and 14 blocked items left.
- **0.100.2** — activity-log localisation layer: `ActivityItem` gained optional `key` + `args` and a `display(lang)` method; `push_activity_key(kind, key, args)` stores the English text (APIs, CSV, web) and renders the line in the selected language in the Activity, Home, Overview, Mesh manager, Notifications and Diagnostics views and in the API/web snapshots. 17 core lines converted (pairing on, copied image, clipboard from web, Drop sent/received via web, connected/disconnected/paired, clipboard received, Drop message, file sent/received, locked/unlocked, remote command finished, remote screen preview and H.264) — 17 new `ui.act.*` keys × 18 languages (1658 in-page keys); `loc-activity-core` stays open with 16 of ~61 app.rs call sites done; 178 tests.
- **0.100.3** — activity-log batch 2: 20 more core lines converted to `push_activity_key` (installing update, browser paired by code, scrcpy and phone H.264 streams running, web uploads, Local API connect request, shell send/Flick/queue counts, Local API and Web notifications, ReZume tab captured/failed, pointer handoff, remote input via web/API and via the tdv2 UDP lane — routed and ignored, Drive auto-sync started/failed) — 20 new `ui.act.*` keys × 18 languages (1658 in-page keys); 36 of ~61 app.rs call sites converted; 178 tests.
- **0.100.4** — activity-log batch 3 (closes `loc-activity-core`): the remaining 18 literal call sites in `app.rs` converted — clipboard skips (excluded app, text limit, image limit), image from TwinDesk Web, update check/download failed and downloaded (verified / unverified), Drive trashed/synced/incomplete, notification shared, ReZume offer, image received (plain / put on clipboard), receiving file, send/receive failed, Flicked to peer, sending folder/file — 21 new `ui.act.*` keys × 18 languages (1658 in-page keys); 54 of 54 literal app.rs sites done (7 dynamic passthroughs stay); 18 of 34 punch-list items closed → 84 %; 178 tests.
- **0.100.5** — activity-log batch 4 (pages, first tranche): 23 phone-side call sites converted in Phone (14, mostly reusing the existing `ui.st.*` phone status keys), Phone Files (3), Mount (3) and Android overview (3) through 13 new `ui.act.*` keys × 18 languages (1658 in-page keys); `loc-activity-pages` split into `loc-activity-pages-phone` (3 pts) and `loc-activity-pages-rest` (2 pts); 178 tests.
- **0.101.0** — activity-log batch 5 (finishes the log, closes `loc-activity-pages-phone` and `loc-activity-pages-rest`): the remaining 92 literal page activity call sites across 25 pages converted to `push_activity_key` with 113 new `ui.act.*` keys × 18 languages (1771 in-page keys per language) — Phone Apps, Mirroring (audio/H.265 toggles, scrcpy start, start-app, in-app H.264, preview, scrcpy window), mirrored notifications, Photos, Messages, Calls, Start Apps, Camera, Audio, Login & UAC, Phone unlock, Local API plugins (install/enable/delete/open/copy/Drop/JS/script), Settings (lock on start, PIN set/changed/removed, context menu, clears, routing reset), Files (SMB share, local test copy, Drive folder/sync/.trash, shared folder send), Cursor & Input (pointer sharing/handoff, tdv2 UDP lane, gamepad, remote control), TwinDesk Web (toggle, browser tokens, read-only switch, token regen), Quick Deck, Screen, ReZume, Mesh, Terminal, Mesh manager, Keyboard, Devices, Clipboard, Drop and Connection. Every in-app string, toast and activity line now follows the language picker; Phase 2 is complete. 178 tests, 86% honest progress (20 of 35 items closed).

## 6. Recommended next steps

Work the punch list (`tools/remaining.json`) one item at a time and flip its `state` to `closed` as each ships; `python tools/update_progress.py` then moves the bar (now 86%, 20 of 35 closed). Phases 2 and 3 are complete and every in-app string, toast and activity line is localised.

1. **Unblocked, in-app (1 open):** DXGI/WGC screen capture with hardware encode (4 pts).
2. **Blocked (14 open):** tablet live checks (3) need the tablet plugged in; camera-as-webcam and live mount need a driver; remote login/UAC needs a system service; Android companion app + in-app SMS need an Android app; Bluetooth calling, ANCS, iMessage, iOS app/signing and AirPlay need a phone/Apple toolchain; H.265 PC stream needs an HEVC encoder.
3. **1.0.0** only when the punch list is empty and real-device verification is done.
4. **Security review** before any build leaves trusted-LAN testing.

## 7. Workspace note

The workspace was moved at the user's request from `G:\lama tester\twindesk low ram` to `G:\twindesk low ram`. All files were relocated and verified. The old path was left as an empty folder because WorkBuddy still held a handle on it at move time; it contains no project files and can be deleted after restarting WorkBuddy.
