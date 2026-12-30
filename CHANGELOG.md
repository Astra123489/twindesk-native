# Changelog

All notable releases of TwinDesk Native, newest first. Generated from git history by `tools/changelog.py`.

## v0.106.0 — 2026-12-30

upstream TwinDesk Android protocol bridge (UDP discovery, WSS SAS pairing, clipboard/notification/Drop)

## v0.105.0 — 2026-12-30

Aether UI parity, tray menu, taskbar icon, auto-update from GitHub releases

- `0c16419` android: ship real TwinDesk for Android APKs (standard + full) in v0.105.0 release
- `663a1e5` docs: v0.105.0 release notes, GitHub release and auto-update feed notes
- `913f367` docs: refresh CHANGELOG and progress card for v0.105.0

## v0.104.0 — 2026-12-30

Android companion app + TLS phone hub (net/phone_hub.rs pairing/notif/SMS, Android overview hub card, Messages page SMS via hub, companion/android Java app + build.py → TwinDeskCompanion.apk); closes android-companion-app; 187 tests + 13 live-device tests; 90% (27/36)

- `f7461ec` icon: embed dark TwinDesk app mark as the executable icon (taskbar)
- `f509ba7` tray: Electron icon, tooltip, left-click and dynamic context menu
- `fc06471` ui: Aether parity batch 5 — remaining pages + EN/DE verification sweep
- `1970e34` ui: Aether parity batch 4 — device pages
- `5cd4e88` ui: Aether parity batch 3 — core pages
- `90b9228` ui: Aether parity batch 2 — Home device card + tiles, sectioned Settings
- `4fbbe34` docs: add live capture of installed Aether batch 1
- `48dc7e6` ui: Aether parity batch 1 — tokens, shell, controls (Variation A picked)
- `0a0c012` installer: per-user TwinDesk Native setup (installer/ Rust crate: embeds the release exe, Desktop + Start Menu shortcuts, HKCU uninstall entry, --silent/--no-launch/--uninstall); docs: record UI parity plan
- `241eb82` docs: record owner decision to skip Bluetooth/Apple/iPhone/macOS punch-list items; note remaining blockers
- `40d5d5f` docs: refresh CHANGELOG.md (through v0.104.0)

## v0.103.0 — 2026-12-30

hardware H.264/HEVC encoding via Media Foundation encoder MFTs + H.265 PC-to-PC screen stream (codec tag on VideoFrame, rusty_h265 receiver, Screen page toggles + encoder badge); closes screen-hw-encode and screen-h265-pc; 183 tests + 11 live-device tests; 89% (26/36)

- `d331640` docs: refresh CHANGELOG.md (through v0.103.0)

## v0.102.1 — 2026-12-30

tablet live verification on Xiaomi Pad 6 (Android 14) — URL open, tap + typed text, swipe, unlock gesture, APK install, scrcpy start-app on the virtual display (Settings resumed on Display #12), mount auto-sync via subst; unlock swipe now scales with the reported screen size (unlock_steps_for); closes phone-verify-adb, phone-verify-scrcpy-startapp, phone-verify-mount-autosync; 180 tests + 10 live-device tests; 87% (24/36)

- `28afc63` docs: refresh CHANGELOG.md (through v0.102.1)

## v0.102.0 — 2026-12-30

DXGI Desktop Duplication GPU screen capture (shared D3D11 + IDXGIOutputDuplication session, pointer-only frames skipped, cached frame when unchanged, GDI BitBlt fallback, capture-backend badge + subtitle); closes screen-dxgi, hardware encode split out as encoder-blocked screen-hw-encode; 179 tests; 86% (21/36)

- `2848759` docs: refresh CHANGELOG.md (through v0.102.0)

## v0.101.0 — 2026-12-30

activity log fully localised — remaining 92 page activity sites across 25 pages (113 ui.act.* keys, 1771 in-page keys); closes loc-activity-pages-phone and loc-activity-pages-rest; Phase 2 complete; 86% honest progress (20/35)

- `80cdb2f` docs: refresh CHANGELOG.md (through v0.101.0)

## v0.100.5 — 2026-12-30

activity-log batch 4 — phone-side page activity lines localised (23 sites, 13 keys, reuse ui.st.*); pages item split

- `c74e493` docs: refresh CHANGELOG.md (through v0.100.5)

## v0.100.4 — 2026-12-29

activity-log batch 3 — all literal core activity lines localised (loc-activity-core closed; 18/34, 84%)

- `6372f15` docs: binary size 16.9 MB for v0.100.4
- `aec9af1` docs: refresh CHANGELOG.md (through v0.100.4)

## v0.100.3 — 2026-12-29

activity-log batch 2 — 20 more core lines localised (36 of ~61 app.rs sites; 1624 keys)

- `8bc8229` docs: refresh CHANGELOG.md (through v0.100.3)

## v0.100.2 — 2026-12-29

activity-log localisation layer (ActivityItem key/args + display, push_activity_key; 17 core lines in 18 languages, 1604 keys)

- `f877001` docs: refresh CHANGELOG.md (through v0.100.2)

## v0.100.1 — 2026-12-29

honest re-scoping — activity-log localisation split into core/pages (5+5 pts), H.265 PC stream marked encoder-blocked (83%, 17/34)

- `b99e1ca` docs: refresh CHANGELOG.md (through v0.100.1)

## v0.100.0 — 2026-12-29

resumable file transfers (FileResume handshake + .part files) and Files page QR share; Phase 3 complete (17/33, 84%)

- `bc711d0` docs: refresh CHANGELOG.md (through v0.100.0)

## v0.99.5 — 2026-12-29

finish Settings localisation (Appearance/Behaviour/Network/Folders, update badges, file dialogs, language subtitle, PIN badges, API hints; 61 keys x 18 languages); 16/33 closed (83%)

- `960fbec` docs: refresh CHANGELOG.md (through v0.99.5)

## v0.99.4 — 2026-12-29

Settings clear/reset/copy buttons and PIN form localised (14 keys x 18 languages); 14/33 closed (83%)

- `d6d508c` docs: refresh CHANGELOG.md (through v0.99.4)

## v0.99.3 — 2026-12-29

Settings Maintenance / App lock / Updates blocks localised (25 keys x 18 languages); 13/31 closed (83%)

- `1047e7b` docs: binary size 16.7 MB, Settings screenshot for v0.99.3
- `6414abe` docs: refresh CHANGELOG.md (through v0.99.3)

## v0.99.2 — 2026-12-29

Cursor & Input, Keyboard and Screen inline hints localised (21 keys x 18 languages); loc-inline-input closed (12/30, 83%)

- `7903707` docs: binary size 16.6 MB for v0.99.2
- `9da6e18` docs: refresh CHANGELOG.md (through v0.99.2)

## v0.99.1 — 2026-12-29

Home and Quick Deck inline hints localised (16 keys x 18 languages), loc-inline-status split; 11/30 closed (83%)

- `ed4499e` docs: refresh CHANGELOG.md (through v0.99.1)

## v0.99.0 — 2026-12-29

Local API connect/pairing commands + two-instance end-to-end check (10/28 punch-list items closed, 83%)

- `f5cb163` docs: refresh CHANGELOG.md (through v0.99.0)

## v0.98.1 — 2026-12-29

real-browser verification pass (Chrome render + live endpoint checks), punch list 9/28 closed

- `0e0124d` docs: refresh CHANGELOG.md (through v0.98.1)

## v0.98.0 — 2026-12-29

TwinDesk Web pairing codes + computer sound on the phone (/audio.opus + WebCodecs audio); 8/28 punch-list items closed (82%)

- `2978960` docs: refresh CHANGELOG.md (through v0.98.0)

## v0.97.0 — 2026-12-29

punch-list batch 1 — Files/Settings toasts, draggable File Shelf, per-device shared folders, web Quick Deck + image clipboard (6/28 closed, 81%)

- `7a629da` progress: re-estimate four vague punch-list items honestly (80% = 312/390), refresh vault and parity report
- `13a25be` docs: refresh CHANGELOG.md (through v0.97.0)

## v0.96.0 — 2026-12-29

honest progress metric — effort-weighted punch list (tools/remaining.json), Roadmap shows open items with effort/blocker, stale not-yet strings fixed

- `320fff1` docs: refresh CHANGELOG.md (through v0.96.0)

## v0.95.4 — 2026-12-29

TwinDesk Web, Notifications and Diagnostics toasts localised (25 shared ui.toast.* keys x 18 languages)

- `f66839d` docs: refresh CHANGELOG.md (through v0.95.4)

## v0.95.3 — 2026-12-29

ReZume, Quick Deck, Keyboard, Home, Cursor & Input, Mesh and Devices toasts localised (29 shared ui.toast.* keys x 18 languages)

- `25553f1` docs: refresh CHANGELOG.md (through v0.95.3)

## v0.95.2 — 2026-12-29

Clipboard and Terminal toasts localised (31 shared ui.toast.* keys x 18 languages)

- `fa00467` docs: refresh CHANGELOG.md (through v0.95.2)

## v0.95.1 — 2026-12-29

Connection and Drop toasts localised (22 shared ui.toast.* keys x 18 languages), Mesh manager subtitle refreshed

- `198da18` docs: refresh CHANGELOG.md (through v0.95.1)

## v0.95.0 — 2026-12-29

Ed25519-signed plugin store indexes (optional public key, verification on load, --sign-store CLI) and per-computer volume sliders for shared sound

- `1c41b70` docs: refresh CHANGELOG.md (through v0.95.0)

## v0.94.0 — 2026-12-29

microphone sharing (cpal input -> stereo 48 kHz -> Opus -> Wire::AudioFrame) with Audio page toggle; mount auto-sync every 15 s while a drive letter is mapped

- `a9ce2d0` docs: refresh CHANGELOG.md (through v0.94.0)

## v0.93.0 — 2026-12-29

sandboxed JavaScript plugin actions (Boa engine, log/notify only, loop+recursion limits), Mesh manager Restart as admin (remote UAC)

- `edfa786` docs: refresh CHANGELOG.md (through v0.93.0)

## v0.92.0 — 2026-12-29

web companion H.264 live video (/screen.h264 + WebCodecs), scrcpy start_app launch on virtual display, shared-sound mute + volume slider, control-socket write timeout

- `3e01aa6` docs: refresh CHANGELOG.md (through v0.92.0)

## v0.91.0 — 2026-12-29

sound sharing between computers (WASAPI loopback -> Opus 96 kb/s -> Wire::AudioFrame over TLS -> cpal playback), Audio page toggles and packet counters

- `914f9ff` docs: refresh CHANGELOG.md (through v0.91.0)

## v0.90.0 — 2026-12-29

scrcpy server 5.2 (v5.x protocol), H.265/HEVC mirroring via rusty_h265, phone camera source, 1280x720 virtual display — live-verified on Xiaomi Pad 6

- `e45253c` docs: refresh CHANGELOG.md (through v0.90.0)

## v0.89.2 — 2026-12-29

localisation sweep — Phone, Phone Files, Settings lock, Local API store, Mesh and connect status lines/toasts in 18 languages (60 ui.st.* keys, trf helper); refreshed phone subtitle/todo text

- `caedb2b` docs: refresh CHANGELOG.md (through v0.89.2)

## v0.89.1 — 2026-12-29

ADB live-verification pass on Xiaomi Pad 6 (Android 14) — symlinked /sdcard listing, content query --limit fix, empty SMS/call-log wording, live adb_live_device_pass test

- `12d94e2` docs: refresh CHANGELOG.md (through v0.89.1)

## v0.89.0 — 2026-12-29

phone audio over the scrcpy audio socket (Opus via libopus/audiopus, played through cpal) with Mirroring page toggle; live-verified on Xiaomi Pad 6

- `8ae8367` docs: refresh CHANGELOG.md (through v0.89.0)

## v0.88.1 — 2026-12-29

scrcpy handshake fixed and verified live on Xiaomi Pad 6 (Android 14); live-device smoke tests for scrcpy and screenrecord streams

- `8daaf37` docs: refresh CHANGELOG.md (through v0.88.1)

## v0.88.0 — 2026-12-29

batch CV - scrcpy server protocol v2.7 (bundled server, hardware H.264 stream, touch/scroll/keycode/text control, real touch drag + two-finger pinch + wheel scroll)

- `8ab9041` docs: refresh CHANGELOG.md (through v0.88.0)

## v0.87.0 — 2026-12-29

batch CU - in-app H.264 phone mirroring (ADB screenrecord -> access-unit splitter -> OpenH264 decoder -> live texture, auto-restart, tap-to-tap)

- `1891232` docs: refresh CHANGELOG.md (through v0.87.0)

## v0.86.0 — 2026-12-29

batch CT - H.264 screen streaming with OpenH264 (bundled source, zero-delay encode, TLS VideoFrame wire, decoded remote viewer, H.264/PNG badge)

- `f3ba563` docs: refresh CHANGELOG.md (through v0.86.0)

## v0.85.1 — 2026-12-29

batch CS - accessibility pass (focus rings, Space/Enter activation, larger hit targets setting) and localised status lines for newest pages

- `ea0a946` docs: refresh CHANGELOG.md (through v0.85.1)

## v0.85.0 — 2026-12-29

batch CR - SMS conversations with reply, XInput gamepad forwarding over tdv2 UDP lane, SMB share manager, script plugins, UDP-lane edge handoff

- `e5c8eed` docs: refresh CHANGELOG.md (through v0.85.0)

## v0.84.0 — 2026-12-29

batch CQ - Android overview page and iPhone/TV companion pages; every catalogued page now has a native page (0 planned)

- `785fdc7` docs: refresh CHANGELOG.md (through v0.84.0)

## v0.83.0 — 2026-12-29

batch CP - Audio, Calls, Camera & Controller, Login & UAC and Phone unlock pages

- `ae641de` docs: update screenshot count in parity report
- `933135e` docs: refresh CHANGELOG.md (through v0.83.0)

## v0.82.0 — 2026-12-29

batch CO - Mount, Messages and Start Apps pages (ADB mirror folder + subst drive letter, phone SMS prefilled + inbox read, Start menu app launcher)

- `7bf5a90` docs: refresh CHANGELOG.md (through v0.82.0)

## v0.81.0 — 2026-12-29

batch CN - Photos, Phone Apps and Mirroring pages (ADB media browse/copy, app launch/stop/uninstall, live snapshot mirroring)

- `637777b` docs: refresh CHANGELOG.md (through v0.81.0)

## v0.80.0 — 2026-12-29

batch CM - Remote page (QR to TwinDesk Web touchpad/keyboard on a phone, works-today and not-ported lists)

- `6992fd7` docs: refresh CHANGELOG.md (through v0.80.0)

## v0.79.0 — 2026-12-29

batch CL - Mesh manager page (opt-in lock/sleep/restart/shutdown of paired computers over the peer session)

- `aa91320` docs: refresh CHANGELOG.md (through v0.79.0)

## v0.78.1 — 2026-12-29

batch CK - polish: Phone Files shortcuts, firewall button on Connection

- `6790ce8` docs: refresh CHANGELOG.md (through v0.78.1)

## v0.78.0 — 2026-12-29

batch CJ - Phone Files page (two-pane two-way file manager: phone over ADB <-> PC folder)

- `a91cbfe` docs: refresh CHANGELOG.md (through v0.78.0)

## v0.77.0 — 2026-12-29

batch CI - Overview page (desk counters, peers with route badges, quick jumps, recent events), MCP send_files, --api send, activity filters

- `cfa299b` docs: refresh CHANGELOG.md (through v0.77.0)

## v0.76.0 — 2026-12-29

batch CH - Activity page (filters, search, CSV export, guarded clear), catalogued as working

- `1695416` docs: refresh CHANGELOG.md (through v0.76.0)

## v0.75.0 — 2026-12-29

batch CG - phone files new folder/rename/send folder, Explorer Send with TwinDesk menu, --send CLI, /v1/files/send API, firewall helper

- `08a09a2` docs: refresh CHANGELOG.md (through v0.75.0)

## v0.74.0 — 2026-12-29

batch CF - i18n phase 18: About and Roadmap pages in all 18 languages (65 keys)

- `4a26d90` docs: refresh CHANGELOG.md (through v0.74.0)

## v0.73.0 — 2026-12-29

batch CE - i18n phase 17: Phone page in all 18 languages (92 keys)

- `38eedf3` docs: refresh CHANGELOG.md (through v0.73.0)

## v0.72.0 — 2026-12-29

batch CD - i18n phase 16: Files page in all 18 languages (80 keys)

- `8549569` docs: refresh CHANGELOG.md (through v0.72.0)

## v0.71.0 — 2026-12-29

batch CC - i18n phase 15: Mesh page in all 18 languages (60 keys)

- `be3491e` docs: refresh CHANGELOG.md (through v0.71.0)

## v0.70.0 — 2026-12-29

batch CB - i18n phase 14: Terminal page in all 18 languages (63 keys)

- `311f52a` docs: refresh CHANGELOG.md (through v0.70.0)

## v0.69.0 — 2026-12-29

batch CA - i18n phase 13: TwinDesk Web page in all 18 languages (60 keys)

- `2411b61` docs: refresh CHANGELOG.md (through v0.69.0)

## v0.68.0 — 2026-12-29

batch BZ - i18n phase 12: Local API page in all 18 languages (51 keys), plugin-store note updated

- `41b10ec` docs: refresh CHANGELOG.md (through v0.68.0)

## v0.67.0 — 2026-12-29

batch BY - i18n phase 11: Clipboard page in all 18 languages (47 keys), wrapped history toolbar

- `b57aac9` docs: refresh CHANGELOG.md (through v0.67.0)

## v0.66.0 — 2026-12-29

batch BX - i18n phase 10: Connection page in all 18 languages (47 keys)

- `c5a5ac2` docs: refresh CHANGELOG.md (through v0.66.0)

## v0.65.0 — 2026-12-29

batch BW - i18n phase 9: Devices page in all 18 languages (50 keys), shared-capabilities table reflects working features

- `7f0361e` docs: refresh CHANGELOG.md (through v0.65.0)

## v0.64.0 — 2026-12-29

batch BV - i18n phase 8: Explore page in all 18 languages, localised relative timestamps everywhere (i18n_time)

- `24fb6e6` docs: refresh CHANGELOG.md (through v0.64.0)

## v0.63.0 — 2026-12-29

batch BU - i18n phase 7: Screen page in all 18 languages (45 keys), wrapped labels

- `7f642f2` docs: refresh CHANGELOG.md (through v0.63.0)

## v0.62.0 — 2026-12-29

batch BT - ReZume active browser-tab capture (Ctrl+L address bar read with clipboard restore), URL normaliser, --detect-url

- `cc75094` docs: refresh CHANGELOG.md (through v0.62.0)

## v0.61.0 — 2026-12-29

batch BS - i18n phase 6: Notifications page in all 18 languages (36 keys), wrapped toolbar

- `8ffce91` docs: refresh CHANGELOG.md (through v0.61.0)

## v0.60.0 — 2026-12-29

batch BR - i18n phase 5: TwinDesk iPhone page in all 18 languages (27 keys)

- `1cdc2d8` docs: refresh CHANGELOG.md (through v0.60.0)

## v0.59.0 — 2026-12-29

batch BQ - i18n phase 4: Diagnostics page in all 18 languages (38 keys)

- `25e117c` docs: refresh CHANGELOG.md (through v0.59.0)

## v0.58.0 — 2026-12-29

batch BP - i18n phase 3: ReZume page in all 18 languages, wrapped labels

- `25e3cc2` docs: refresh CHANGELOG.md (through v0.58.0)

## v0.57.0 — 2026-12-29

batch BO - i18n phase 2: Drop page in all 18 languages, wrapped toolbar, language coverage line

- `41d2fa0` docs: refresh CHANGELOG.md (through v0.57.0)

## v0.56.0 — 2026-12-29

batch BN - app lock (PIN), SMB share helper UI, Web POST /api/notify

- `6e655e0` docs: refresh CHANGELOG.md (through v0.56.0)

## v0.55.0 — 2026-12-29

batch BM - opt-in tdv2 UDP input lane, Web /api/peers + /api/routes, zero-warning cleanup

- `bbdd63d` docs: refresh CHANGELOG.md (through v0.55.0)

## v0.54.1 — 2026-12-29

batch BL - fix Web Drop form field (body, legacy x= accepted), Home Open Deck shortcut

- `9d6db7e` docs: refresh CHANGELOG.md (through v0.54.1)

## v0.54.0 — 2026-12-29

batch BK - save phone screenshots as PNG, copy-to-device buttons for recent text on Web page, Home Open Cursor & Input

- `6dc5661` docs: refresh CHANGELOG.md (through v0.54.0)

## v0.53.0 — 2026-12-29

batch BJ - --api input/notify CLI commands (key, text, click, rclick, move, drag, wheel, notify), payload tests

- `0bc6dc2` docs: refresh CHANGELOG.md (through v0.53.0)

## v0.52.0 — 2026-12-29

batch BI - guarded ADB app uninstall, Home Open Keyboard quick action

- `47151e1` docs: phone catalogue status includes force-stop, guarded uninstall, open-link and guarded reboot
- `2f29d0d` docs: refresh CHANGELOG.md (through v0.52.0)

## v0.51.0 — 2026-12-29

batch BH - Deck page labels in all 18 languages (tiles, buttons, state words)

- `9695ace` docs: refresh CHANGELOG.md (through v0.51.0)

## v0.50.0 — 2026-12-29

batch BG - Cursor & Input page labels in all 18 languages (pointer map, sharing, handoff, control cards)

- `ce2ff64` docs: refresh CHANGELOG.md (through v0.50.0)

## v0.49.0 — 2026-12-29

batch BF - Local API POST /v1/input + twindesk_input MCP tool (10 tools), input-kind hint includes drag

- `ae2e02a` docs: refresh CHANGELOG.md (through v0.49.0)

## v0.48.0 — 2026-12-29

batch BE - Keyboard page labels in all 18 languages, press-and-drag on browser touchpad

- `d54d0aa` docs: refresh CHANGELOG.md (through v0.48.0)

## v0.47.0 — 2026-12-29

batch BD - remote drag gestures (press/move/release on preview + drag in web /api/input), 98%

- `63d728e` docs: refresh CHANGELOG.md (through v0.47.0)

## v0.46.0 — 2026-12-29

batch BC - UI scale setting (90-150%), --web-url CLI, ReZume Open on this PC

- `e375c4d` docs: refresh CHANGELOG.md (through v0.46.0)

## v0.45.0 — 2026-12-29

batch BB - Keyboard page (virtual keys, Ctrl/Shift/Alt combos, F1-F12, typed text to routed input computer), 19 partial pages

- `7304827` docs: refresh CHANGELOG.md (through v0.45.0)

## v0.44.0 — 2026-12-29

batch BA - Cursor & Input page (pointer map, sharing/handoff toggles, remote-control consent, input routing, Control remote), 18 partial pages

- `27372e9` docs: refresh CHANGELOG.md (through v0.44.0)

## v0.43.0 — 2026-12-29

batch AZ - per-token Web last-used tracking, guarded phone reboot button

- `f0233cc` docs: refresh CHANGELOG.md (through v0.43.0)

## v0.42.0 — 2026-12-29

batch AY - phone force-stop + open link on phone over ADB, refreshed benchmark (74.4 MB WS / 84.2 MB private)

- `5c69eb3` docs: refresh CHANGELOG.md (through v0.42.0)

## v0.41.0 — 2026-12-29

batch AX - Android app list & launch over ADB on Phone page

- `6974291` docs: phone catalogue status includes app list/launch, unlock and scrcpy launcher
- `6d10311` docs: refresh CHANGELOG.md (through v0.41.0)

## v0.40.0 — 2026-12-29

batch AW - translated in-page labels (Settings section titles + Home card headings in all 18 languages)

- `889168c` docs: refresh CHANGELOG.md (through v0.40.0)

## v0.39.0 — 2026-12-29

finish batch AV metadata (roadmap Phase 5, vault, progress, docs versions)

## v0.39.0 — 2026-12-29

batch AV - scrcpy mirror launcher on Phone page (find installed scrcpy + launch for selected device)

- `1797121` docs: refresh CHANGELOG.md (through v0.39.0)

## v0.38.0 — 2026-12-29

batch AU - ADB unlock gesture, restart as administrator (UAC), SMB share command helper

- `df51120` docs: refresh CHANGELOG.md (through v0.38.0)

## v0.37.0 — 2026-12-29

batch AT - Quick Deck page (big touch tiles: Drop, clipboard, screen share, remote-control consent, Web, capture, Flick), 18-language title/subtitle, 17 partial pages

- `2340c70` docs: refresh CHANGELOG.md (through v0.37.0)

## v0.36.0 — 2026-12-29

batch AS - plugin store groundwork (JSON index load + install manifests), sample store index

- `a6e8b8f` docs: refresh CHANGELOG.md (through v0.36.0)

## v0.35.0 — 2026-12-29

batch AR - profile backup & restore in Maintenance, ReZume auto-offer for copied files

- `ec497f6` docs: refresh CHANGELOG.md (through v0.35.0)

## v0.34.0 — 2026-12-29

batch AQ - Settings Maintenance card, lite/full edition packaging, generated CHANGELOG.md, Updates copy fix

## v0.33.0 — 2026-12-29

batch AP - POST /v1/notify + twindesk_notify MCP tool (9 tools), live ~1 fps screen refresh on Web page (fix notify event dispatch)

## v0.32.0 — 2026-12-29

batch AO - experimental phone notification mirroring over ADB (dumpsys parser + Phone button) and browser touchpad on TwinDesk Web page

## v0.31.0 — 2026-12-29

batch AN - experimental pointer edge handoff (edge_hit/handoff_entry, worker thread warps remote pointer + recentres, Mesh toggle)

## v0.30.0 — 2026-12-29

batch AM - page subtitles translated in all 18 languages (header + command palette)

## v0.29.0 — 2026-12-29

batch AL - shared pointer map (Wire::Pointer cursor broadcast, live Mesh Pointer map card, opt-in Share pointer position)

## v0.28.0 — 2026-12-29

batch AK - notification quiet hours (pause toasts + mesh sharing) and one-click OTP code copy

## v0.27.0 — 2026-12-29

batch AJ - auto-install of downloaded updates (zip exe extraction, swap-and-restart helper, Install & restart confirm UI, --install-update/--dry-run)

## v0.26.0 — 2026-12-29

batch AI - remote control from TwinDesk Web page (POST /api/input clicks/keys/text, clickable snapshot + key buttons + text box)

## v0.25.0 — 2026-12-29

batch AH - Ed25519-signed update manifests (pinned pubkey, --gen-update-key, --sign-update, signature badges)

## v0.24.0 — 2026-12-29

batch AG - Local API /v1/plugins + /v1/routes, 8 MCP tools, read-only per-browser Web tokens (403 on writes)

## v0.23.0 — 2026-12-29

batch AF - cross-mesh notification pool (Wire::Notify, source tags, per-device filter, share toggle), expanded Device Overview

## v0.22.0 — 2026-12-29

batch AE - all 18 upstream languages for navigation/page titles (pl, sv, uk, vi), updates card copy fix

## v0.21.0 — 2026-12-29

batch AD - update download with SHA-256 verification (binary-safe fetch, --download-update, Settings Download button, sha256 in latest.json)

## v0.20.0 — 2026-12-29

batch AC - SSH setup helper (status detect, ed25519 key + authorized_keys, admin sshd commands, --ssh-setup, Terminal SSH card)

## v0.19.0 — 2026-12-29

batch AB - remote key combos + hover pointer moves over remote preview, key buttons on Screen page

## v0.18.0 — 2026-12-29

batch AA - DPAPI encryption at rest for Drop/notifications/ReZume, --set-encryption CLI, diagnostics line

## v0.17.0 — 2026-12-29

batch Z - DPAPI-encrypted clipboard history at rest, toggle + badge on Clipboard page, store tests

## v0.16.0 — 2026-12-29

batch Y - declarative sandboxed plugin actions (open_url, copy_text, drop_text, notify), plugin action UI, copy plugin list

- `e526890` docs: test count 49 in roadmap/progress

## v0.15.0 — 2026-12-29

batch X - per-channel routing table in Mesh (files, terminal, input, Drive) with Auto/global/primary fallback

## v0.14.0 — 2026-12-29

batch W - update-check groundwork (latest.json + --check-update), release packager (zip + manifest), per-user installer script

## v0.13.0 — 2026-12-29

batch V - localisation groundwork (14-language picker, translated nav/page titles, script fallback fonts, --lang)

## v0.12.0 — 2026-12-29

batch U - MCP stdio server (6 tools over Local API), plugin enable/disable/delete, CLI flag-order fix

## v0.11.0 — 2026-12-29

batch T - loopback Local automation API + --api CLI client, plugin manifest groundwork, Local API page

## v0.10.0 — 2026-12-29

batch S - per-peer targeting for files, remote terminal and remote input

## v0.9.10 — 2026-12-29

batch R - warning-zero build (allow deprecated/unused/dead_code lints)

## v0.9.9 — 2026-12-29

batch Q - compiler warning cleanup (imports, unused vars/params, dead-code allows)

## v0.9.8 — 2026-12-29

batch P - 10 small quick/copy items

## v0.9.7 — 2026-12-29

batch O - pairing-code uniqueness fix + 8 copy/quick items

## v0.9.6 — 2026-12-29

batch N - 10 small UX/copy items

## v0.9.5 — 2026-12-29

batch M - 10 unit tests (formatting, endpoints, pairing code, ADB sort, form decode, wire validation, defaults)

## v0.9.4 — 2026-12-29

batch L - home quick actions, clipboard image clear, queue/peer/system copies, terminal cleanup, bulk web token revoke

## v0.9.3 — 2026-12-29

batch K - 8 tests + 2 web security fixes (401 on screen.png, X-Frame-Options)

## v0.9.2 — 2026-12-29

batch J - 10 targeted copy shortcuts

## v0.9.1 — 2026-12-29

batch I - web activity/clipboard read APIs + 10 copy shortcuts

## v0.9.0 — 2026-12-29

batch H - named per-browser Web tokens (add/copy URL/revoke) + 4 copy shortcuts

- `52cb2c9` fix: initialize valid_tokens in web tests (Batch H follow-up)

## v0.8.1 — 2026-12-29

batch G - 10 copy/export shortcuts across pages

## v0.8.0 — 2026-12-29

batch F - simultaneous multi-peer sessions (Mesh-lite) with broadcast clipboard/Drop/screen/ReZume, per-peer disconnect, copy items

## v0.7.4 — 2026-12-29

batch E - 13 UX/export/copy items (unpin all, clipboard export, notif search, message/output copy, received count, device ID/overview copy, desk summary, detected copy, version info, data path, app folder)

## v0.7.3 — 2026-12-29

batch D - web health/files APIs, Drive trash cleanup, Drop export, phone copy info

## v0.7.2 — 2026-12-29

batch C - Web JSON APIs, settings export/import, home reset layout, Drop search

- `6b9609a` docs: versioning policy (patch for fixes, minor for meaningful features, 1.0 only at full parity)

## v0.7.1 — 2026-12-29

batch B - Drive trash tombstones, shared folders, web counters/headers, phone quick actions + last device

## v0.7.0 — 2026-12-29

batch A - transfer folder reveal, clipboard search clear/count, home web/drop actions, phone auto info, web port edit

## v0.6.15 — 2026-12-29

clear read notifications action, 77%

## v0.6.14 — 2026-12-29

clear Drop chat action, 77%

## v0.6.13 — 2026-12-29

unread-only filter in Notifications, 77%

## v0.6.12 — 2026-12-29

disconnect wireless ADB devices from Phone page, 77%

## v0.6.11 — 2026-12-29

open completed transfers from File Sharing, 77%

## v0.6.10 — 2026-12-29

rotate Web access token from Web page, 77%

## v0.6.9 — 2026-12-29

clipboard history search filter, 77%

## v0.6.8 — 2026-12-29

phone swipe gestures over ADB, 77%

## v0.6.7 — 2026-12-29

type text on phone over ADB, 77%

## v0.6.6 — 2026-12-29

phone tap + key control over ADB, 77%

## v0.6.5 — 2026-12-29

install APK on connected phone (adb install -r), 77%

## v0.6.4 — 2026-12-29

persistent File Shelf queue across restarts, 77%

## v0.6.3 — 2026-12-29

Web companion screen snapshot (/screen.png), 77%

## v0.6.2 — 2026-12-29

wireless ADB pairing (adb pair) on Phone page, 77%

## v0.6.1 — 2026-12-29

Drive auto-sync on connect + conflict copies, 77%

## v0.6.0 — 2026-12-29

two-way TwinDesk Drive manifest sync, 16 tests, 76%

## v0.5.6 — 2026-12-29

ReZume auto-offer copied links, 75%

## v0.5.5 — 2026-12-29

TwinDesk Drive (basic one-way Sync now push), 16 tests, 74%

## v0.5.4 — 2026-12-29

live phone preview (~1 fps via adb screencap), 16 tests, 73%

## v0.5.3 — 2026-12-29

Send folder recursively to peer (max 200 files), 16 tests, 73%

## v0.5.2 — 2026-12-29

Web companion access-token protection (401 + sign-in form), 72%

## v0.5.1 — 2026-12-29

Web companion served over HTTPS (self-signed), 71%

## v0.5.0 — 2026-12-29

Web companion multipart file upload into Received, 15 tests, 71%

## v0.4.9 — 2026-12-29

Web companion Received-files listing + download, 70%

## v0.4.8 — 2026-12-29

TwinDesk iPhone QR/join page, 16 partial pages, 69%

## v0.4.7 — 2026-12-29

Web companion clipboard form + recent text preview, 68%

## v0.4.6 — 2026-12-29

replayable image clipboard history (5 x 2 MB), 67%

## v0.4.5 — 2026-12-29

Mesh topology page + peer switching, 15 partial pages, 66%

## v0.4.4 — 2026-12-29

ADB phone uploads + guarded delete, 14 tests, 66%

## v0.4.3 — 2026-12-29

ADB phone file browsing + pull into Received, 14 tests, 65%

## v0.4.2 — 2026-12-29

ADB device info + single-frame phone screen snapshot, 13 tests, 64%

## v0.4.1 — 2026-12-29

Phone page with ADB discovery + wireless connect groundwork, 12 tests, 63%

## v0.4.0 — 2026-12-29

basic TwinDesk Web companion (status page + Drop), 11 tests, 62%

## v0.3.4 — 2026-12-29

SSH mode via system OpenSSH in Terminal, 9 tests, 59%

## v0.3.3 — 2026-12-29

ReZume explicit handoff page + protocol, 58%

## v0.3.2 — 2026-12-29

opt-in remote mouse/text control over TLS, 57%

## v0.3.1 — 2026-12-29

remote screen preview frames over TLS with live viewer, 55%

## v0.3.0 — 2026-12-29

TLS transport with pinned peer certificates (rustls), 8 tests, 53%

## v0.2.4 — 2026-12-28

native Windows toast notifications, test-toast CLI, vault/progress refresh (50%)

## v0.2.3 — 2026-12-28

native Diagnostics page, vault/progress refresh (49%)

## v0.2.2 — 2026-12-28

Flick fly-across animation, Choose & Flick, File Shelf wording (48%)

## v0.2.1 — 2026-12-28

Flick quick-send, Device Overview stats, refreshed vault and progress (47%)

- `92de4c5` TwinDesk Native v0.2.0: low-RAM Rust rewrite, Obsidian feature vault, benchmarks
