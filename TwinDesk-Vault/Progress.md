---
type: dashboard
last_refreshed: "2026-12-29T22:08:07+06:00"
overall_percent: 83
current_phase: "Phase 2 — Desktop polish & background service"
tags: ["twindesk", "migration", "progress", "dashboard"]
---

# Migration Progress

> [!abstract] Migration Progress Card
> **Overall progress: 83%**
>
> `████████████████████░░░░` **83%**
>
> **Punch list:** 12 of 30 items closed · 66 of 90 effort points still open
>
> **Current stage:** Phase 2 — Desktop polish & background service · **Status:** In progress
>
> **Last refreshed:** 2026-12-29 22:08 (UTC+06:00)
>
> **Next milestone:** Work the remaining 18 punch-list items one at a time (12 closed: + Cursor & Input / Keyboard / Screen inline hints). Next: Settings subtitles/hints (47 strings), activity-log lines, QR share/resume, H.265/DXGI capture; 13 items still need hardware, a driver, a service or another app. 1.0.0 only when the list is empty and real-device verification is done.
>
> **Page parity:** 5 working · 41 partial · 0 planned of 46 catalogued pages

<progress value="83" max="100">83%</progress>

> [!tip] Refresh this card
> Run `python tools/update_progress.py` from the project root after any milestone. It recomputes the bars, timestamps and page counts and rewrites this note. Obsidian does not execute scripts for security, so this is a refresh-on-command card, not live telemetry.

## Stage progress

| Stage | Weight | Progress | Bar | Status | What is done / what remains |
|---|---:|---:|---|---|---|
| Phase 0 — Inventory & baseline | 10% | **100%** | `████████████████████` | ✅ Done | Repo cloned, 46 pages / 3,319 UI strings extracted, Electron baseline measured (895.6 MB WS / 452.3 MB private / 8 processes). |
| Phase 1 — Vault & native core | 25% | **100%** | `████████████████████` | ✅ Done | Obsidian vault complete (85 notes + canvas + Progress dashboard). Native Rust/egui core (v0.99.2) built, tested (176 tests + 7 live-device tests), zero warnings, benchmarked at 74.4 MB WS / 84.2 MB private / 1 process. |
| Phase 2 — Desktop polish & background service | 10% | **90%** | `██████████████████░░` | 🟡 In progress | Theme, accent, UI scale (90–150%), tray, close-to-tray, autostart, clipboard filters/limits, Home deck customization, OS toast toggle, settings persistence, app lock (PIN lock screen: lock on start, idle auto-lock, Ctrl+L / palette / top-bar Lock, --set-pin, salted SHA-256 hash), Settings → Maintenance (clear logs/history, reset Home/routing, copy profile summary, backup & restore profile, restart as administrator), language picker with all 18 upstream languages for navigation, page titles, page subtitles, Settings section titles, Home card headings, Keyboard, Cursor & Input Deck, Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Mesh manager, Files, Phone, Phone Files, Photos, Phone Apps, Mirroring, Mount, Messages, Start Apps, Audio, Calls, Camera & Controller, Login & UAC, Phone unlock, iPhone home, Share apps, iPhone calls, iPhone overview, Android overview, TV overview, iPhone mirroring, iPhone messages, Remote, About, Roadmap, Activity and Overview page labels (1393 in-page keys × 18 languages) plus relative timestamps localised on every page, update-check + download with SHA-256 verification, Ed25519-signed manifests, auto-install, release packager and per-user installer script work. Explorer “Send with TwinDesk” context menu (HKCU), --send/--flick CLI and --firewall-cmd helper work. Accessibility: keyboard focus ring on the custom buttons and toggles, Space/Enter activation, and a Settings option for larger buttons and hit targets. Status lines of the Calls, Messages, Mount, Start Apps, companion, SMB share manager and plugin-script flows are localised too. Phone, Phone Files, Settings app-lock, Local API plugin-store, Mesh/Mesh-manager and connect/disconnect status lines and toasts are localised too (60 ui.st.* keys, filled through a trf placeholder helper), as are the toasts of Connection, Drop, Clipboard, Terminal, ReZume, Quick Deck, Keyboard, Home, Cursor & Input, Mesh, Devices, TwinDesk Web, Notifications and Diagnostics (107 ui.toast.* keys); the Files (29 strings, 27 new ui.toast.* keys) and Settings (28 strings, 25 new keys) page toasts are localised too, so every page's toasts now follow the language picker. Home (empty states, quick links, activity placeholder) and Quick Deck (tile hints, input placeholders, subtitle) inline strings are localised too through 16 new ui.home.* / ui.deck.* keys. Cursor & Input (lane controls, token buttons, script hint, keys/gamepad/routing hints, active-link counter), Keyboard (remote-control hint, combo hint, Send hover) and Screen (H.264 toggle hint) inline strings are localised too (21 new ui.cursor.* / ui.keyboard.* / ui.screen.* keys). Still open on the punch list: Settings subtitles/hints (47 strings), activity-log lines and the developer roadmap notes (English only). |
| Phase 3 — Desktop feature parity | 20% | **94%** | `███████████████████░` | 🟡 In progress | Clipboard text + live images with replayable history, filters, DPAPI encryption at rest, chunked files, Send folder, Shared folders, two-way Drive sync with auto-sync + conflict copies + .trash tombstones, Flick quick-send + animation, Windows toasts, notification quiet hours + OTP code copy, experimental phone notification mirroring over ADB, SMB share helper UI (custom share name, create/remove/firewall commands, UNC path, Open in Explorer), Drop, Home deck, expanded Device Overview and Diagnostics work. Phone files: new folder, rename and send-folder over ADB; Explorer “Send with TwinDesk” context menu; Native Activity page (9 kind filters, live search, CSV export, guarded clear). Native Overview page (desk counters, connected computers with route badges, quick jumps, recent events). Files now has an SMB share manager (list Windows folder shares, create the Received share read-only, remove non-system shares with a two-step confirm) and pointer handoff prefers the tdv2 UDP lane when it is enabled (TLS fallback). The File Shelf can now be reordered by dragging rows (⠿ handle, egui drag-and-drop, order persisted), and shared folders are per device: a folder added while connected to a computer belongs to that computer (Settings.device_shared_folders), global ones are marked 'Any computer', and Send is only offered when the matching computer is connected. Still open on the punch list: QR share and resumable transfers. |
| Phase 4 — Screen, input & ReZume | 15% | **81%** | `████████████████░░░░` | 🟡 In progress | TLS, remote screen preview (~1 fps PNG over TLS), remote mouse control (click, drag, hover move, wheel) and keyboard (typed text, keys, combos), Cursor & Input and Keyboard pages, the opt-in tdv2 UDP input lane (token-authenticated JSON datagrams, Cursor & Input card, --udp-input CLI, Local API udp_lane status), ReZume handoff + auto-offer for links and files + active browser-tab capture (address-bar read via Ctrl+L with clipboard restore), peer remote commands and SSH via OpenSSH with an SSH setup helper work. H.264 screen streaming (OpenH264 encoder/decoder built from bundled source: opt-in 10 fps 960×540 ~800 kb/s stream over the TLS session, keyframe every 2 s, decoded into the remote viewer with an H.264 badge) is in. H.265 phone mirroring, the phone camera source and a virtual display are in too (scrcpy 5.2 + rusty_h265, live-verified). Still open on the punch list: H.265 for the PC-to-PC stream (needs an HEVC encoder), DXGI Desktop Duplication / WGC capture with hardware encode, and remote login/UAC screens (full KVM, needs a system service). General UI Automation tab detection remains; apps can be launched on the virtual display with the scrcpy start-app message from the Mirroring page. |
| Phase 5 — Phones, web, audio & camera | 12% | **71%** | `██████████████░░░░░░` | 🟡 In progress | Basic TwinDesk Web (HTTPS, primary + named browser tokens with full/read-only permissions and last-used tracking, status/Drop/clipboard/files/upload/screen snapshot with live ~1 fps refresh, copy-to-device buttons for recent text, JSON APIs incl. /api/peers and /api/routes + POST /api/notify, remote control via /api/input), ADB discovery/info/snapshots + live ~1 fps preview/files/APK/input/pairing/unlock/app list, launch, force-stop, guarded uninstall/reboot/experimental notification mirroring + scrcpy launcher + PNG screenshot save, Mesh with simultaneous sessions + per-channel routing, an iPhone QR/join page, a Quick Deck page and a two-pane Phone Files page (phone storage over ADB ↔ PC folder, copy either way) a Remote page (QR to the TwinDesk Web touchpad/keyboard on a phone), Photos, Phone Apps and Mirroring pages (ADB media browse/copy, app launch/stop/uninstall + scrcpy window, live preview with tap/swipe/keys/text), a Mount page (mirror a phone folder into a local folder over ADB, map/unmap a drive letter with subst, auto-sync every 15 s while mapped), a Messages page (open the phone's SMS app prefilled, read the inbox when Android allows, Drop shortcut) a Start Apps page (Start menu shortcuts with search, launch and show-in-folder), a Calls page (phone call log over ADB, dialer shortcut with number prefilled), a Phone unlock page (wake + swipe, PIN typed over ADB), a Camera & Controller page (camera list, open the Windows Camera app) an Audio page (test tone on the default output), an in-app SMS conversation view on the Messages page (thread list, thread reading, reply), gamepad forwarding over the tdv2 UDP lane (XInput), an Android overview page (phone info, auto-rotate toggle, brightness setter, lock, settings shortcuts over ADB) and companion pages for iPhone (overview with TwinDesk Web QR/URL, home/ANCS, calls, share apps, mirroring, messages) and TV (overview with TwinDesk Web QR/URL) work. Every catalogued page now has a native page (5 working, 41 partial, 0 planned); the remaining depth items are listed per page. In-app H.264 phone mirroring is in (ADB `screenrecord --output-format=h264` → access-unit splitter → OpenH264 decoder → live texture on the Mirroring page, auto-restart every 3 minutes, tap-to-tap, up to 800 px, ~4 Mb/s). The scrcpy server protocol (v2.7, bundled server jar, Apache-2.0) is in as well: hardware-encoded H.264 stream, device metadata, real touch drag and two-finger pinch on the picture and wheel scroll through scrcpy control messages. Phone audio is in too: the scrcpy audio socket streams Opus packets that are decoded here with libopus (audiopus) and played on this computer's default output device through cpal (toggle on the Mirroring page; verified live on the Xiaomi Pad 6: 13 Opus packets in under 2 s). The ADB surface was live-verified on the same tablet (device info, screencap, /sdcard listing, push/pull/rename/remove, folder send, app list/launch/force-stop, notifications, SMS and call-log queries): the symlinked /sdcard listing was fixed, the --limit option Android 14 rejects on content query was dropped, and empty SMS/call-log output now reads as empty rather than access denied. Sound sharing between computers is in as well (WASAPI loopback capture, Opus 96 kb/s over the encrypted peer session, cpal playback, toggles and packet counters on the Audio page; 30 packets per 600 ms live on this PC). The web companion now streams H.264 live video to the browser (WebCodecs VideoDecoder on /screen.h264, live-tested on this PC), and shared sound has a mute toggle and 0-100% volume slider. Sound sharing can also send the default microphone (cpal input -> Opus -> same channel, live: 25 packets in 500 ms), and the mapped mount drive auto-syncs every 15 s (missing/changed files only). TwinDesk Web gained a phone-sized Quick Deck page (/deck: Drop, clipboard send/pull, notification, upload; linked from the home page) and an image clipboard card (GET /clipboard.png shows the computer's latest clipboard image, 'Copy image to this device' uses the async clipboard API, 'Send an image to the computer' converts the picture to PNG in the browser and POSTs /api/clipboard-image, which lands on the Windows clipboard and syncs to peers). Browsers can now pair with a one-time 6-digit code: the computer's TwinDesk Web page creates a code (2 minutes, one use, cancelled after five wrong tries), the browser types it on the login page and receives its own full-permission token, which appears under Named browser tokens. Computer sound reaches the phone too: sound sharing also pushes its Opus packets into a ring buffer, GET /audio.opus streams them as [u32 seq][u16 len][packet] chunks and the web home page's Computer sound card plays them with WebCodecs AudioDecoder + Web Audio (Chrome/Edge); a browser listener keeps the capture running even without a connected peer. The two-instance check ran two live app processes (twoA/twoB profiles on ports 47851–47854) driven entirely through the Local API: POST /v1/pairing turned pairing mode on the host, GET /v1/status exposed its 6-digit code, POST /v1/connect paired from the other instance, and clipboard text, Drop, a file sent with Flick (126 bytes landed in Received), remote input, and screen sharing (both sides logged 'Receiving remote screen (1280×720 preview)') all crossed between the two processes. The Local API gained POST /v1/connect {"addr","code"}, POST /v1/pairing {"on"}, a pairing_code field in /v1/status and --api connect / pairing CLI verbs. Still open on the punch list: phone camera as a PC webcam (needs a virtual-camera driver); a true driver-based live mount (WinFsp/Dokan, driver); Android companion app and in-app SMS sending; Bluetooth calling (HFP); iPhone ANCS, iMessage, iOS app/signing and AirPlay; live re-verification of the ADB surface, scrcpy start-app and mount auto-sync on a connected tablet; two-instance and real-browser verification. |
| Phase 6 — Advanced & ecosystem | 8% | **80%** | `████████████████░░░░` | 🟡 In progress | Simultaneous multi-peer TLS sessions with broadcast clipboard/images/Drop/screen/ReZume and a per-channel routing table; one shared notification pool; shared pointer map with experimental edge handoff; loopback Local automation API (status, peers, files, activity, plugins, routes, drop, clipboard, notify, input); --api CLI client (incl. send/input/notify and activity filters); MCP stdio server with 11 tools (incl. twindesk_send_files); plugin manifests with enable/disable/delete, declarative sandboxed actions and a plugin store index; lite/full edition packaging + CHANGELOG generator; ADB swipe-unlock helper; restart-as-administrator (UAC); SMB share command helper. Mesh manager page (opt-in lock/sleep/restart/shutdown of paired computers over the peer session) and a Login & UAC page (integrity-level readout, lock this computer, restart as administrator) added. Script plugins (a manifest can reference a .ps1 file next to itself; it runs only after a two-step confirm and its output lands in a notification) and a built-in SMB share manager are in. Script plugins can now be sandboxed JavaScript (.js) actions run in the pure-Rust Boa engine (fresh context per run, only log() and notify(), loop/recursion limits, 64 KB cap), and the Mesh manager gained a Restart as admin action (elevate) that triggers a UAC prompt on the remote computer. Plugin store indexes can now be Ed25519-signed: the Local API page takes an optional store public key, verifies the index signature when loading it and reports 'signature verified'; `--sign-store <index.json> <seed>` signs an index file. Shared sound gained per-computer volume sliders (incoming audio frames carry the sender name; gain = global volume x that computer's volume, 0% mutes). Still open on the punch list: AirPlay screen mirroring (needs iPhone/AirPlay receiver work). |

## Punch list — what is still missing (18 open)

Effort: 1 tiny · 2 small · 3 medium · 4 large · 5 very large. A blocker means hardware, a driver, a system service or another app is needed before the item can be finished. Source of truth: `tools/remaining.json`.

| Area | Item | Effort | Blocker |
|---|---|---:|---|
| Android bridge | Android companion app with TLS phone-hub pairing | 5 | `android-app` |
|  | In-app SMS sending without the phone's messaging app (needs the companion app) | 3 | `android-app` |
| Bluetooth | Bluetooth calling (HFP) | 5 | `bluetooth` |
| Files & Drive | QR share and resumable transfers | 4 | — |
| Localisation | Localise activity-log lines (currently English only) | 4 | — |
|  | Localise the Settings subtitles/hints (47 strings) and the Local API / About inline hints | 1 | — |
| Phone & camera | Phone camera/microphone as a real PC webcam (virtual camera driver) | 4 | `driver` |
| Phone & storage | True driver-based live mount of phone storage (WinFsp/Dokan/MTP) | 5 | `driver` |
| Real-device verification | Live-verify the remaining ADB surface on the tablet (tap/swipe/text, unlock/PIN, APK install, URL open) | 2 | `tablet` |
|  | Live-verify mount auto-sync | 1 | `tablet` |
|  | Live-verify scrcpy start_app on the virtual display | 1 | `tablet` |
| Screen & input | Remote login / UAC screens (full KVM: capture and control the secure desktop) | 5 | `system-service` |
| Screen & streaming | DXGI Desktop Duplication / WGC capture with hardware encode for screen sharing | 4 | — |
|  | H.265 for the PC-to-PC screen stream (needs an HEVC encoder) | 4 | — |
| iPhone | iOS app and signing | 5 | `macos` |
|  | AirPlay screen mirroring | 5 | `iphone` |
|  | ANCS notifications over Bluetooth | 5 | `iphone` |
|  | iMessage | 3 | `apple` |

## Closed from the punch list (12)

- Localise the Files page toasts (29 strings) (Localisation, effort 2)
- Localise the Settings page toasts (28 strings) (Localisation, effort 2)
- Localise the inline hints on Home (empty states, quick links) and Quick Deck (16 strings) (Localisation, effort 1)
- Localise the inline hints on Cursor & Input, Keyboard and Screen (19 strings: lane controls, script hint, key hints, H.264 toggle) (Localisation, effort 1)
- Draggable File Shelf reordering (Files & Drive, effort 2)
- Per-device shared folders (Files & Drive, effort 2)
- Image clipboard in TwinDesk Web (TwinDesk Web, effort 2)
- Deck page in TwinDesk Web (TwinDesk Web, effort 2)
- Per-browser pairing codes for TwinDesk Web (TwinDesk Web, effort 3)
- Send computer sound to the phone (Phone & audio, effort 3)
- Two-instance end-to-end check (two live app processes: pairing by code, clipboard, Drop, file via Flick, remote input, screen share; driven through the Local API connect/pairing commands) (Verification, effort 3)
- Web companion in a real browser (Chrome headless render of home, Quick Deck and login pages; drop/clipboard/notify/input/upload/screen endpoints exercised on the live app process) (Verification, effort 1)

## Page parity snapshot

- **Working native equivalents:** 5 / 46 (11%) `██░░░░░░░░░░░░░░░░░░`
- **Partial native equivalents:** 41 / 46 (89%) `██████████████████░░`
- **Planned (catalogued, not yet ported):** 0 / 46 (0%) `░░░░░░░░░░░░░░░░░░░░`
- **UI strings catalogued:** 3319

## How progress is calculated

**Overall = (shipped points + closed points) ÷ (shipped points + all points).** Shipped points (300) are the effort already delivered; every item on the punch list carries an effort weight 1–5 and only counts once its state is `closed` in `tools/remaining.json`. Right now: (300 + 24) ÷ (300 + 90) = **83%**. Phase percentages use the same formula per phase, so a phase only reads 100 % when it has no open items left. The bar cannot reach 100 % while anything is still on the punch list.

## Related

- [[00 Start Here]]
- [[04 Migration/Parity Matrix]]
- [[04 Migration/Migration Roadmap]]
- [[05 Benchmarks/Native Benchmark]]
