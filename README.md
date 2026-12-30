# TwinDesk Native — low-RAM migration workspace

This workspace contains everything for moving **TwinDesk** off Electron:

| Folder / file | What it is |
|---|---|
| `upstream/` | Clone of [InukaAsith/TwinDesk](https://github.com/InukaAsith/TwinDesk) (Windows package 3.6.3, GPL-3.0) — the reference source |
| `TwinDesk-Vault/` | **Open this folder in Obsidian.** Complete feature vault: 46 page notes, 3,319 extracted UI strings, 16 feature deep-dives, architecture, parity matrix, roadmap, benchmarks, canvas, and `Progress.md` |
| `native/` | Rust + `egui` single-process rewrite (`twindesk-native.exe`, 17.2 MB) |
| `reports/` | Measured RAM baselines, native benchmark, parity report |
| `screenshots/` | Screenshots of all 13 native pages (1200×800) |
| `tools/` | Reproducible scripts: inventory extraction, vault build, catalog sync, progress refresh; `remaining.json` is the honest punch list of everything still missing |
| `vault_data/inventory.json` | Machine-readable inventory behind the vault and the native Explore page |
| `VERSIONING.md` | Version policy: PATCH for fixes/small batches, MINOR for meaningful feature areas, 1.0.0 only at full parity |

## Quick start

1. **Obsidian:** *Open folder as vault* → `G:\twindesk low ram\TwinDesk-Vault` → open **`Progress.md`** for the live status card, or **`00 Start Here.md`**.
2. **Run the native app:** `native\target\release\twindesk-native.exe`
3. **Build from source:** `cd native && cargo build --release` (Rust 1.98+, MSVC toolchain)
4. **Tests:** `cd native && cargo test` → 187 passed + 13 live-device tests
5. **Refresh the Obsidian progress card:** `python tools\update_progress.py`

## Download — v0.106.0

All assets are attached to the [v0.106.0 GitHub release](https://github.com/Astra123489/twindesk-native/releases/tag/v0.106.0):

| Asset | For | Notes |
|---|---|---|
| `TwinDeskNative-Setup-0.106.0.exe` | Windows 10/11 x64 | Per-user installer (no admin). Installs to `%LOCALAPPDATA%\Programs\TwinDesk Native`, creates Desktop/Start Menu shortcuts and an uninstall entry. |
| `twindesk-native-0.106.0-full-windows-x64.zip` | Windows 10/11 x64 | Portable full edition: exe, LICENSE, THIRD_PARTY_NOTICES, README, installer folder. |
| `twindesk-native-0.106.0-lite-windows-x64.zip` | Windows 10/11 x64 | Portable lite edition: single exe + VERSION.txt. |
| `TwinDesk-Android-3.6.3.apk` | **Android 10+ phone or tablet** | **TwinDesk for Android (standard)** — the full Kotlin/Compose Android app: device discovery, pairing, clipboard, Drop, files, remote screen/control, notifications, mirroring, Deck, Media, Mesh and more. Sideload-safe (no notification access, SMS or Accessibility permissions). |
| `TwinDesk-Android-3.6.3-full.apk` | Android 10+ phone or tablet | **TwinDesk for Android (full)** — same app plus notification mirroring, Messages/SMS, and mouse/keyboard control without ADB. Install over the standard build after pairing through wireless debugging. |
| `TwinDeskCompanion-0.105.0.apk` | Android 8.0+ phone or tablet | Optional 17 KB companion for the Rust app's TLS phone hub (notifications + SMS only). |
| `latest.json` / `SHA256SUMS.txt` | Update manifests / verification | Signed update manifest (when a signing seed is configured) and SHA-256 checksums. |

**Automatic updates:** after the first install, TwinDesk Native checks the GitHub release feed on every launch (`https://github.com/Astra123489/twindesk-native/releases/latest/download/latest.json`). When a newer release is published, it downloads the full-edition zip, verifies the manifest's Ed25519 signature and the zip's SHA-256, swaps `twindesk-native.exe` and restarts itself — no manual download or reinstall. The update feed, signing key and automatic updates are on by default (Settings → Updates lets you turn them off or point at a custom feed).

**Using TwinDesk for Android:** install `TwinDesk-Android-3.6.3.apk` on the phone or tablet (`adb install -r` or copy the file and allow install from this source), then pair it with the computer on the same LAN from the app's setup flow. It is the real TwinDesk Android app built from the vendored `upstream/android` Gradle/Kotlin sources (app version 3.6.3, `com.twindesk.android`, minSdk 29), signed with the Android debug key; rebuild with `python tools/build_android.py`. **Pairing with TwinDesk Native:** v0.106.0 speaks the upstream LAN protocol directly — UDP 47801 discovery beacons/probes, TLS WebSocket on port 47840 (advertised in the beacon) and SAS numeric pairing. Open **Connection → TwinDesk for Android**, keep the Android bridge on, then pair from the app's setup flow: both screens show the same 6-digit code, click **Allow** on the PC, and clipboard, notifications, Drop messages and phone info sync over the session. Electron TwinDesk can still run alongside it; the different WSS port avoids a conflict. The optional `TwinDeskCompanion-0.105.0.apk` remains for the Rust phone hub on port 47830.

**Using the optional companion APK:** turn on **Phone hub** on the computer (Android overview page), create a 6-digit pairing code, then enter the computer address (`ip:47830`) and the code in TwinDesk Companion. On Xiaomi/MIUI tablets also allow autostart for notification forwarding.


## RAM result (measured on this PC)

| | Electron 3.5.1 (installed) | Native 0.2 | Change |
|---|---:|---:|---:|
| Working set, idle | 895.6 MB | **74.4 MB** | **−91.7% · 12.0× smaller** |
| Private bytes, idle | 452.3 MB | **84.2 MB** | **−81.4% · 5.4× smaller** |
| Processes | 8 | **1** | 8 → 1 |
| Executable | 245.8 MB (+47 MB app) | **17.2 MB** | ~26× smaller |

PC: Windows 10 Pro 19045, Intel i5-10400, 16 GB RAM, NVIDIA RTX 3050. See `reports/native_benchmark.md` and `TwinDesk-Vault/05 Benchmarks/RAM Reduction Estimate.md`.

## What the native app does today (v0.106.0)

**Working / partial (44 feature areas of 46 catalogued pages — every catalogued page now has a native page):**
- **Home** — dashboard with a customizable card deck (reorder / hide / show, Ctrl+E), quick actions, paired/nearby peers, live memory comparison
- **Connection** — TLS-encrypted sessions (rustls, self-signed cert, pinned on reconnect), UDP LAN discovery, connect by address, 6-digit pairing, paired computers (native-to-native only); page labels in all 18 languages
- **Clipboard** — live text and PNG image capture/sync (≤10 MB), replayable image history (5 × 2 MB), pin/copy/delete/clear, excluded-app filter, 16/64/256 KB text limit; page labels in all 18 languages
- **File Sharing** — file picker + drag-and-drop queue, chunked transfer (128 KB) to a native peer, local copy test, progress/cancel, Received folder, SMB share helper (share name, `net share` + firewall commands, UNC path, Open in Explorer), an **SMB share manager** (list Windows folder shares, create the Received share read-only, remove non-system shares with confirmation) and an Explorer “Send with TwinDesk” context menu (installed from Settings → Maintenance, backed by `--send`/`--flick`); page labels in all 18 languages
- **Drop** — persisted text chat with the connected peer, search, copy last/all/mine/received/summary/peer, export and clear; page labels in all 18 languages
- **Screen** — local screen capture through **DXGI Desktop Duplication** on the GPU (one shared D3D11 device, pointer-only frames skipped, the last frame reused when the desktop is unchanged, automatic GDI BitBlt fallback, capture backend badge on the page) + opt-in **Share my screen**: PNG preview frames (~1 fps) or an **H.264/H.265 video stream** (software OpenH264 built from bundled source by default, or a **hardware encoder** through Media Foundation — NVIDIA H.264 and HEVC encoder MFTs verified live — up to 10 fps at 960×540, ~800 kb/s, keyframe every 2 s, over the TLS session; toggles for H.264, hardware encoder and H.265 in the share card with the active encoder shown), live **Remote screen** viewer with an H.264/H.265/PNG badge, opt-in remote **mouse click / wheel / text** control; page labels in all 18 languages
- **Phone (ADB groundwork)** — finds adb, lists USB/wireless Android devices, pairs with a code, connects by `ip:port`, reads model/Android/battery, captures snapshots + an opt-in live ~1 fps preview, browses phone files, pulls/upload files, deletes with confirmation, creates folders, renames entries, sends a computer folder into the phone, sends taps, swipes, Back/Home/Recent/Power keys and typed text, installs APK files — the ADB surface is live-verified on a Xiaomi Pad 6 (Android 14): device info, screencap, `/sdcard` listing, push/pull/rename/remove, folder send, app list/launch/force-stop, notifications, SMS and call-log queries, URL open, tap + typed text, swipe scrolling, the unlock gesture (scaled to the screen size) and APK install; page labels in all 18 languages
- **Photos** — browse phone photos and videos over ADB, preview images as thumbnails, Copy to PC, Copy all new (skips what Received already has); page labels in all 18 languages
- **Phone Apps** — list, search, launch, force-stop and uninstall phone packages, open the phone in a scrcpy window; page labels in all 18 languages
- **Mirroring** — **scrcpy server protocol v5.2** (bundled server jar, Apache-2.0; no app needed on the phone — the server is pushed to `/data/local/tmp` over ADB): hardware-encoded **H.264 or H.265** (HEVC, decoded by the pure-Rust `rusty_h265` decoder, toggle on the page) from the phone's **screen, camera or a new 1280×720 virtual display** (with a **Launch app** field that sends scrcpy's start-app message so apps open on the virtual display), real touch drag (mouse or finger) and two-finger pinch on the picture, wheel scroll, lower latency — verified live on a Xiaomi Pad 6 (Android 14, 1800×2880): session in 0.9 s, first frame 1.1 s, 500×800 stream, pinch/scroll/text/HOME all accepted, H.265 500×800, camera 800×600, virtual display 800×450; **phone audio** — the scrcpy audio socket streams Opus (48 kHz stereo) that is decoded here with libopus and played on this computer's default output device via `cpal`, with a toggle on the Mirroring page and the output device shown in the session status (live-verified on the same tablet: 13 Opus packets in under 2 s); **in-app H.264 stream** via Android's built-in `screenrecord` as a no-push fallback (up to 800 px, ~4 Mb/s, auto-restarts every 3 minutes); plus the ~1 fps snapshot preview with keys, swipes and typed text and an external scrcpy window; page labels in all 18 languages
- **Start Apps** — every Start menu shortcut on this computer (all-users + per-user), live search, Open and Show in folder; page labels in all 18 languages
- **Mount** — mirror a phone folder (default `/sdcard/DCIM/Camera/`) into a folder on this computer over ADB (per-file pull that overwrites earlier copies) and map/unmap a drive letter to the copy with `subst`; the badge reads the live mapping, and while mapped an **auto-sync worker** pulls new or changed files every 15 s (status line shows how many were updated); page labels in all 18 languages
- **Messages** — open the phone's SMS app with number and text prefilled (`am start SENDTO`), read the phone's messages over ADB as **conversations** (newest-first thread list, open a thread to read it in order, reply from the thread box; clear notice when Android denies access) and jump to Drop for computer-to-computer messages; page labels in all 18 languages
- **Calls** — the phone's call log over ADB (incoming/outgoing/missed, duration, clear notice when Android denies access) and a dialer shortcut that opens the phone's dialer with the number filled in; page labels in all 18 languages
- **Phone unlock** — wake the phone, send the unlock swipe and type a PIN over ADB (digits only, then Enter); page labels in all 18 languages
- **Camera & Controller** — list the cameras on this computer, refresh, and open the Windows Camera app; page labels in all 18 languages
- **Remote** — QR code / URL to open TwinDesk Web on a phone and use its touchpad, on-screen keys and typed text as this computer's remote (needs remote control allowed on the receiving side); gamepad emulation and the phone app remote are not ported yet; page labels in all 18 languages
- **Phone Files** — two-pane two-way file manager: phone storage over ADB on the left (Browse/Up, new folder, inline rename, two-step delete, Copy to PC, Send folder…), a folder on this computer on the right (Open/Up, new folder, rename, delete, Send to phone); copies land in the transfer list and activity log; page labels in all 18 languages
- **TwinDesk iPhone** — QR code to open the Web companion on iPhone/iPad, plus the three upstream iPhone paths and honest status; page labels in all 18 languages
- **Mesh** — topology overview, simultaneous multi-peer TLS sessions with per-channel routing (files, terminal, input, Drive), shared pointer map, experimental edge handoff and an opt-in **tdv2 UDP input lane** (token-authenticated JSON datagrams, `--udp-input`, `--set-lane on|off`); page labels in all 18 languages
- **Mesh manager** — opt-in (off by default) lock / sleep / restart / shut down / **restart as administrator** (UAC prompt on that computer) of paired computers over the encrypted peer session, with a two-step confirm, request ids, replies and recent mesh events; page labels in all 18 languages
- **Cursor & Input / Keyboard / Quick Deck** — live pointer map, remote-control consent, input routing target, edge handoff (tdv2 UDP lane first, TLS fallback), **gamepad forwarding** (XInput controller → remote pointer/click/scroll over the UDP lane), virtual keyboard with Ctrl/Shift/Alt combos, touch-friendly deck tiles
- **TwinDesk Web (basic)** — opt-in local **HTTPS** (self-signed) + **access-token** protected status page + Drop form + Send clipboard text form + Received-files download + browser upload + screen snapshot with ~1 fps refresh + **H.264 live video** (`/screen.h264` streamed access units decoded in the page with WebCodecs `VideoDecoder`, Chrome/Edge) + remote control (`/api/input`) + named full/read-only browser tokens + JSON APIs (`/api/status`, `/api/health`, `/api/files`, `/api/activity`, `/api/clipboard`, `/api/peers`, `/api/routes`) + `POST /api/notify` + a phone-sized **Quick Deck page** (`/deck`: Drop, clipboard send/pull, notification, upload; linked from the home page) + an **image clipboard card** (`GET /clipboard.png` shows the computer's latest clipboard image, *Copy image to this device* uses the async clipboard API, *Send an image to the computer* converts the picture to PNG in the browser and POSTs `/api/clipboard-image`, which puts it on the Windows clipboard and syncs it to peers) + **pairing codes** (create a one-time 6-digit code on the computer, type it on the browser's login page, the browser gets its own full-permission token) + **computer sound on the phone** (`GET /audio.opus` streams the Opus packets of Sound sharing / microphone sharing as `[u32 seq][u16 len][packet]` chunks; the *Computer sound* card plays them with WebCodecs `AudioDecoder` + Web Audio, Chrome/Edge; a browser listener keeps the capture running without a connected peer)
- **Local API / MCP / Plugins** — loopback JSON API (status, peers, files, files/send, activity with `kind`/`q` filters, plugins, routes, drop, clipboard, notify, input, **connect** and **pairing**), `--api` CLI client (incl. `send <path…> [--flick]`, `connect <host:port> [code]`, `pairing on|off`), MCP stdio server (`--mcp`, 11 tools incl. `twindesk_send_files`) and plugin manifests (declarative actions plus **script plugins**: a `.ps1` next to a manifest runs only after a two-step confirm, and a `.js` runs in a **sandboxed JavaScript engine** — pure Boa JS with only `log()` and `notify()`, loop/recursion limits, no files or network — output and notifications land in the inbox) with a store index whose entries can be **Ed25519-signed** (optional store public key on the page; `--sign-store <index.json> <seed>` signs an index); page labels in all 18 languages
- **ReZume** — explicit handoff of a copied link, existing file path or foreground window title, auto-offer copied links option, Open here / Copy / Dismiss, and **active browser-tab capture** (3-second countdown reads the browser address bar via Ctrl+L, restores the clipboard, Esc; Chrome/Edge/Firefox/Zen/Brave/Vivaldi/Opera; `--detect-url` CLI); page labels in all 18 languages
- **Notifications** — in-app inbox + native Windows toast notifications (toggle in Settings, test button in Diagnostics) + activity timeline; page labels in all 18 languages
- **Activity** — one timeline of everything TwinDesk did on this profile with 9 kind filters, live search, Copy list / Copy shown, CSV export and a two-step Clear; page labels in all 18 languages
- **Terminal** — local `cmd /C`, remote commands over the TLS peer session, and **SSH** through the system OpenSSH client (saved host/user/port, key helper); page labels in all 18 languages
- **Audio** — play a short test tone through this computer's default output to check the speakers, **phone audio** while scrcpy mirroring runs (Opus over the scrcpy audio socket → libopus → `cpal` on the default output device; toggle on the Mirroring page), and **sound sharing between computers**: this computer's sound is captured with WASAPI loopback, encoded as Opus (48 kHz stereo, 20 ms frames, 96 kb/s) and streamed over the encrypted peer session; the other computer decodes it and plays it on its default output device; a **Share the microphone instead of the computer's sound** toggle switches the source to the default input device (cpal → Opus → same channel) (toggles, mute, 0–100 % volume slider, **per-computer volume** sliders for every computer heard, live packet counters and error line on the Audio page); page labels in all 18 languages
- **Login & UAC** — see whether this session runs as administrator, lock this computer and restart as administrator through UAC; page labels in all 18 languages
- **Android overview** — phone info over ADB, auto-rotate toggle, brightness setter, screen off/lock and shortcuts to Wi-Fi, Bluetooth and mobile-data settings; page labels in all 18 languages
- **Companion pages (iPhone / TV)** — iPhone overview and TV overview with a TwinDesk Web QR code, copy/open URL and links to the native pages that work today, plus honest pages for iPhone home (ANCS), calls, share apps, mirroring and messages that link to the Android-over-ADB equivalents; page labels in all 18 languages
- **Settings** — theme, accent, UI scale, tray, close-to-tray, start with Windows, ports, clipboard/notifications toggles, **app lock (PIN)** with lock-on-start, idle auto-lock and Ctrl+L (`--set-pin`), **accessibility** (keyboard focus ring on custom controls, Space/Enter activation, larger buttons & hit targets option), maintenance (backup/restore/reset, Explorer context-menu install/remove), updates (signed manifests, auto-install), 18-language picker (navigation, titles, subtitles, Settings/Home/Keyboard/Cursor/Deck, Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Mesh manager, Files, Phone, Phone Files, Photos, Phone Apps, Mirroring, Mount, Messages, Start Apps, Audio, Calls, Camera & Controller, Login & UAC, Phone unlock, iPhone home, Share apps, iPhone calls, iPhone overview, Android overview, TV overview, iPhone mirroring, iPhone messages, Remote, About, Roadmap, Activity and Overview page labels, firewall-command helper (`--firewall-cmd`), plus localised relative timestamps everywhere)
- **Explore** — searchable catalogue of all 46 upstream pages with status; page labels in all 18 languages
- **Devices** — connected peer overview with permissions, shared-capabilities table and activity stats; page labels in all 18 languages
- **Overview** — this computer, desk counters (paired, nearby, clipboard, notifications, transfers, events), connected computers with live uptime and routed-channel badges, quick jumps to Files / Drop / Screen / Activity / Connection / Devices, and the six newest events; page labels in all 18 languages
- **Diagnostics** — ports, paths, live memory, recent events, one-click diagnostics copy; page labels in all 18 languages
- **Roadmap** — honest migration progress, same score as `Progress.md`: (shipped points + closed points) ÷ (shipped points + all points), read from `tools/remaining.json`, with the open punch list (area, title, effort 1–5, blocker) right under the headline; page labels in all 18 languages (phase status notes stay English)
- **About** — licence, credits, live RAM comparison; page labels in all 18 languages (the GPL notice itself stays English)

**Not yet ported — the punch list (9 open items, 27 closed; tracked in `tools/remaining.json`, shown on the Roadmap page and in `Progress.md`):** Android companion notification forwarding on MIUI (needs the app's autostart permission); real SMS delivery (needs a phone with a SIM); ANCS over Bluetooth, iMessage, iOS app/signing and AirPlay; Bluetooth calling (HFP); a true driver-based live mount of phone storage; phone camera as a PC webcam (virtual-camera driver); remote login/UAC screens (full KVM); the developer roadmap notes (English only). All 9 carry a blocker (hardware, driver, system service, a SIM, another app or Apple tooling). Everything is catalogued in the vault and tracked in `TwinDesk-Vault/04 Migration/Parity Matrix.md`.

> **Honest status:** every one of the 46 catalogued pages has a native page (5 working, 41 partial, 0 planned) and the vault captures 100% of the upstream feature surface, but the native binary is **not a complete 1:1 replacement yet**. Progress is measured against an effort-weighted punch list (`tools/remaining.json`): **90% = (300 shipped + 61 closed) ÷ (300 shipped + 101 total) across 36 items — 27 items closed, 9 still open (40 effort points)**. The bar only reaches 100% when every item is closed and verified; no unblocked item remains — all 9 open items need hardware, a driver, a system service, a SIM, another app or Apple tooling (flagged as `blocker` on the Roadmap page). Phases 2 and 3 are complete, every in-app string, toast and activity line follows the language picker, and the Android companion app pairs with the new TLS phone hub (verified live on a Xiaomi Pad 6).

## Native protocol (prototype)

Native peers use UDP broadcast discovery (`47800`) + plain TCP newline-JSON (`47801`): pairing, clipboard, Drop, and chunked files. Sessions use TLS 1.2/1.3 (rustls) with a self-signed certificate per installation; clients pin the peer certificate on first connection and reject a changed one. The host identifies peers by device ID + pairing code. Still not compatible with upstream Electron/phone peers. See `TwinDesk-Vault/03 Features/Security Privacy & Protocol.md`.

## Useful flags

```
twindesk-native.exe [--profile <name>] [--page <id>] [--hidden]
                    [--smoke] [--screenshot <png>] [--exit-after <secs>]
                    [--lang <code>] [--api <cmd>] [--mcp] [--web-url]
                    [--set-lane <on|off>] [--udp-input <host:port> <json>]
                    [--set-pin <digits|off>] [--detect-url]
```

Environment overrides for local two-instance testing: `TDN_TCP_PORT`, `TDN_UDP_PORT`.

## Regenerate the vault

```powershell
python tools\extract_inventory.py     # parse upstream → vault_data/inventory.json
python tools\build_vault.py           # regenerate page notes, indexes, parity, canvas
python tools\sync_native_catalog.py   # regenerate native/src/catalog.rs
python tools\update_progress.py       # refresh Progress.md card + timestamp
```

## Licence

GPL-3.0. TwinDesk Native is a derivative work of TwinDesk © 2026 inukaasith. See `upstream/LICENSE` and `TwinDesk-Vault/06 Reference/Upstream LICENSE (GPL-3.0).txt`.
