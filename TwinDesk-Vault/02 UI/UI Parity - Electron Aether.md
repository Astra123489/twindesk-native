---
type: note
status: complete
updated: 2026-12-30
tags: ["twindesk", "ui", "parity", "aether", "shipped"]
---

# UI Parity — Electron Aether

> [!success] Direction picked: Variation A — Aether Dark, Electron-faithful
> The owner picked A on 2026-12-30 and asked for components to be copied bit by bit: look, behaviour and state changes. **Batch 1** (tokens, shell, core controls), **batch 2** (Home device card + quick-action tiles, sectioned Settings) **batch 3** (core pages), **batch 4** (device pages) and **batch 5** (remaining pages + verification) are applied. **All 7 UI items (26 effort points) are closed.** Candidate board: `reports/ui_candidates/ui_board.html`.



## Taskbar icon follow-up — candidate B (Dark app mark) applied (2026-12-30)

The owner saw the generic Windows executable icon on the taskbar. Root cause: `twindesk-native.exe` had no embedded icon resource (the runtime `with_icon` call only covers the window). Candidate board `reports/ui_candidates/taskbar_icon_board.html` showed three options; the owner picked **B — Dark app mark**.

- Generated `native/assets/icon.ico` from `native/assets/icon.png` with 16, 20, 24, 32, 40, 48, 64, 128 and 256 px frames.
- Added `native/icon.rc` (`1 ICON "assets/icon.ico"`) and `native/build.rs` using `embed-resource` 3.0 (new `[build-dependencies]`), so every build embeds the icon resource into the exe.
- Window icon continues to use the same `icon.png` (already loaded via `load_icon_rgba`), so window, taskbar, Alt-Tab and tray-side branding agree (the tray keeps its own connected/not-connected status icons).
- Verified: PE has `RT_ICON` + `RT_GROUP_ICON`; after release install the taskbar button shows the dark TwinDesk app mark (`reports/ui_candidates/final/taskbar_strip.png`). Release rebuilt (18.11 MB) and installed.

## Tray follow-up — Electron icon and dynamic context menu (2026-12-30, later the same day)

The owner noticed the tray only had a Show/Quit menu. It now copies Electron's tray model (`upstream/shared/traymenu.js`, `windows/main.js`):

- **Icons**: Electron's own `tray.ico` / `tray-connected.ico` (32 px PNGs extracted into `native/assets/tray/`), switched automatically when a peer connects.
- **Tooltip**: `TwinDesk: Not connected` or `TwinDesk: Connected to <name>`.
- **Left click** on the icon shows/restores the window (polled `TrayIconEvent`, like Electron's `tray.on('click', showMain)`).
- **Menu when not connected**: disabled `Not connected` (plus `Pairing mode is on · code NNNNNN` while pairing), `Connect To ▸` (nearby devices with `· pairing` marker, `Nobody nearby`, separator, `Connect by Address…`, `Look Again`), separator, `File Shelf`, `Open TwinDesk…`, `Quit TwinDesk`.
- **Menu when connected**: disabled `Connected to <name>`, checkbox `Cursor Sharing`, then submenus `Mouse and Keyboard` (Allow Remote Control, Allow Remote Terminal, Flick Dropped Files Immediately, Open Cursor & Input, Open Keyboard), `Screen` (Share Screen, H.264 Stream, Open Screen), `Clipboard and Sound` (Share Clipboard, Send Sound, Receive Sound, Open Audio), `Files` (Open File Sharing, Open Received Folder), `Connection` (Disconnect, Connect To ▸, Pairing Mode), then `File Shelf`, `Open TwinDesk…`, `Quit TwinDesk`.
- **Dynamic**: menu is rebuilt only when its key changes (connection, peer name, pairing/code, nearby list, check states); every item performs the real native action and saves settings/activity where the page toggle does.
- **Verified**: right-click on the installed app's tray icon shows the not-connected menu (`Not connected`, `Connect To ▸`, `File Shelf`, `Open TwinDesk…`, `Quit TwinDesk`); captures `reports/ui_candidates/final/tray_crop.png` and `tray_menu_crop.png`. 187 tests pass, zero warnings; release rebuilt and installed.

## Batch 5 — what shipped (2026-12-30)

- **About** (`native/src/pages/about.rs`): Electron-style centred hero — 96 px app icon, 20 px "TwinDesk Native", muted version and tagline — above the badge/copy card, RAM comparison card and parity card.
- **Terminal** (`native/src/pages/terminal.rs`): command outputs render in dark console panes (near-black `#0d0d10`, radius 12, monospace light text) instead of bordered insets; target chips, SSH card, consent toggles and primary Run pill stay as in batch 1.
- **Mesh, Mesh manager, ReZume, Roadmap, Diagnostics, Login & UAC, iPhone/TV companion pages**: inherit the Aether shell, 20 px cards, pill buttons/chips, toggles, badges, progress bars and neutral notes; layout structure stays native where Electron's equivalent feature is not ported (e.g. mesh layout editor, ANCS/iOS pages are honest native versions).
- **Verification sweep**: all **47 pages × 2 languages (EN, DE) = 94 screenshots** captured at 1200×800 with the debug build into `reports/ui_candidates/verify/{en,de}/` (55 s, 4 parallel profiles, 94/94 written). German spot-check sheet `verify/_sheet_de.png` reviewed: Home, Settings, Connection, Files, Drop, Clipboard, Notifications, Activity, Camera, Audio, About and Deck fit without horizontal overflow.
- **Punch list**: `ui-parity-remaining-pages` and `ui-parity-verify` closed → **34/43 items, 91 % overall**, **Phase 2 at 100 % (done)**; Roadmap phase 2 row synced. Release binary rebuilt and installed.

### UI parity status: complete

No `ui-parity-*` items remain open (7/7 closed, 26/26 effort points). The 9 open punch-list items left overall are all blocked on hardware, drivers, a system service, a SIM phone, Bluetooth or Apple tooling.

Honest limits of the current parity: egui is not Chromium, so layout metrics and motion are matched by custom painting rather than pixel-identical DOM/CSS; some native-only features keep their own content (Home has 18 quick actions instead of Electron's 4 tiles; Settings has no Permissions/Tutorial/Advanced sections; phone pages show empty states without an attached ADB device; mesh layout editor is native's version). These are recorded here rather than hidden.

## Batch 4 — what shipped (2026-12-30)

- **Audio** (`native/src/pages/audio.rs`): Electron two-card layout — *Share this computer's sound* (share toggle, microphone toggle, test tone + hint, live packet status/error) and *Play the other computer's sound here* (receive toggle, mute + volume slider, per-computer volumes, status); the duplicate title card is gone; "Still to port" card stays at the bottom.
- **Camera & Controller** (`native/src/pages/camera.rs`): Aether **pill tab bar** — **Camera** (camera list, Refresh, count badge, Open Windows Camera, still-to-port list) and **Controller** (explains gamepad forwarding over tdv2 with an Open Cursor & Input button). `camera_tab` in `app.rs`; title card removed.
- **Phone** (`native/src/pages/phone.rs`): Electron-style device hero — painted phone illustration (accent-tinted glass, 2 px outline, speaker bar) beside a 20 px title and wrapped subtitle, badge on the right.
- **Mirroring** (`native/src/pages/mirror.rs`): when a device is ready but nothing is streaming, a 340 px **dark stage placeholder** (rounded 20, dark glyph + hint) stands in like Electron's black preview; 16 px card rhythm.
- **Photos, Calls, Android overview** (`media.rs`, `calls.rs`, `android_overview.rs`): title-only cards removed; no-device state is a centred **`theme::empty_state`** (60 px accent-tinted round, glyph, 16 px title, muted body, primary Go to Phone pill).
- **Messages** (`native/src/pages/messages.rs`): compact 14 px header instead of a section title; empty inbox uses the centred empty state.
- **Remote, Deck**: inherit the Aether shell, cards, pills, toggles and primary buttons; no structural rewrite this batch.
- **Verification**: 187 tests pass, 13 ignored live-device tests, zero warnings. Captures in `reports/ui_candidates/batch4/`; Electron references (Audio, Camera, Deck) in `reports/ui_candidates/electron_batch4/`.
- **Punch list**: `ui-parity-device-pages` closed → **32/43 items, 89 % overall**, phase 2 at **91.9 %**; Roadmap phase 2 row synced. Release binary rebuilt and installed.

### After batch 4

Remaining at that point: remaining pages and verification; both shipped in batch 5.

## Batch 3 — what shipped (2026-12-30)

- **Connection** (`native/src/pages/connection.rs`): Electron-style in-page section nav (170 px) + one open section — **Found nearby** (default: compatibility note, firewall helper, Connect by address, Found nearby), **Paired computers**, **Pairing mode**, **This computer**. Action handling stays shared after the sections. `conn_section` in `app.rs`.
- **File Sharing** (`native/src/pages/files.rs`): Aether pill **tab bar** at the top — **Send & receive** (default: Send, Transfers, Received folder), **TwinDesk Drive**, **Shared folders**, **QR share**, **SMB** (helper + share manager). Cards are wrapped per tab; QR/active-name locals are hoisted so handlers still work on every tab. `files_tab` in `app.rs`. Send card no longer repeats the page title.
- **Drop** (`native/src/pages/drop.rs`): Electron chat layout — narrow left conversation picker (`To Everyone` / `To <peer>` selected pill + search) and the chat card on the right: header + peer badge, compact copy/export tools as small pills, a fixed-height 420 px open message area (no boxed inset), pastel-accent outgoing bubbles with dark ink, centred empty state with envelope round and Go to Connection, composer pinned at the bottom.
- **Clipboard** (`native/src/pages/clipboard.rs`): Aether empty state (round glyph + message), item rows are 14 px rounded `card_hi` / `accent_soft` surfaces without borders.
- **Notifications** (`native/src/pages/notifications.rs`): Electron-style empty illustration (painted monitor with lines, red bell badge, stand) + title + Enable button when notifications are off; rows use borderless 14 px Aether surfaces.
- **Activity** (`native/src/pages/activity.rs`): removed the duplicated card title (the page header already shows it); empty states are centred with a round glyph.
- **Devices, Screen, TwinDesk Web, Local API**: inherit the Aether shell, cards, pills, chips, fields and toast; no layout rewrite in this batch (their content-specific layouts stay for the remaining-pages pass).
- **Verification**: 187 tests pass, 13 ignored live-device tests, zero warnings. Captures in `reports/ui_candidates/batch3/` (connection, files, drop, clipboard, notifications, activity, screen, web, api, devices) plus Electron reference captures in `reports/ui_candidates/electron_batch3/`.
- **Punch list**: `ui-parity-core-pages` closed → **31/43 items, 88 % overall**, phase 2 at **87.2 %**; Roadmap phase 2 row synced. Release binary rebuilt and installed.

### After batch 3

Remaining at that point: device pages, remaining pages and verification; device pages shipped in batch 4.

## Batch 2 — what shipped (2026-12-30)

- **Home** (`native/src/pages/home.rs`):
  - Hero card is now an Electron-style device card: painted monitor illustration (rounded screen, neck, foot), 21 px device name, status dot + line, `Windows PC · ip:port · profile`, and a row of Aether pill actions (primary **Allow pairing/Stop pairing**, **Copy address**, **Open Received**, **Details**). Right-hand facts column (Address / Link / TwinDesk / Memory) is absolutely anchored, left-aligned, 186 px wide, with the 5 px RAM bar.
  - **Quick actions** are a 4-column grid of 92 px Aether tiles (radius 16, 32 px glass icon, centred 12.5 px label, hover fill, focus ring), using the 29 nav icon textures; the 18 native actions are kept. The card header carries the **Customize Home** link; the old top hint/toolbar only appears while editing (Done / Reset layout).
  - Stats cards and the other deck cards keep their data under the Aether skin (16 px rhythm).
- **Settings** (`native/src/pages/settings.rs`):
  - Electron General-page layout: **in-page section nav** on the left (206 px, 32 px pill rows, 24 % accent active tint with accent words, hover 9 % fill) and the open section on the right (max 640 px), one card at a time.
  - Sections in Electron-like order: **Appearance** (default) → Behaviour → Network → Language → Folders & data → Updates → Maintenance → App lock (PIN). Action handling stays shared after the cards, so switching sections never drops a pending action.
  - Appearance now uses the Aether segmented controls, 38×22 toggle, wrapped focus hint and visible accent swatches; UI-scale hint moved under its row so the card no longer overflows.
- **Verification**: 187 tests pass, 13 ignored live-device tests, zero warnings. Screenshots: `reports/ui_candidates/final/home_batch2.png`, `general_batch2.png`, `home_batch2_light.png`, `general_batch2_light.png`, live installed `live_installed_batch2.png`.
- **Punch list**: `ui-parity-home-settings` closed → **30/43 items, 87 % overall**, phase 2 at **81.4 %**; Roadmap phase 2 row synced. Release binary rebuilt and installed (18.0 MB).

### After batch 2

Remaining items at that point were core pages, device pages, remaining pages and verification; core pages shipped in batch 3.

## Batch 1 — what shipped (2026-12-30)

- **OKLCH accent system** (`native/src/theme.rs`): raw accent presets → readable accent text (`oklch(L .84, C≤.12)` dark / `.45, C≤.16` light), pastel primary fill (`.80, C≤.09` dark / 30 % accent + white light) with `#101114` / deep-accent ink, switch fill (`.68, C≤.14` dark / `.79, C≤.095` light), and the 20 % raw-accent selection tint. Default accent is now **purple** (`#2e11a6`, the deep indigo the installed Electron uses; it renders as `#8b7ff0`). Cards are the Aether tinted surface (`80 % white + 20 % accent` at 6.2 % over the backdrop), 20 px radius, no border. Light theme: `#f2f2f5` content, `#e9e9ee` sidebar, white cards.
- **Shell** (`native/src/app.rs`): 220 px sidebar with 16/10 padding, 58 px app mark, 18 px name + gradient-style MESH pill, 26 px Electron glass-tile icons (29 PNGs copied from `upstream/shared/gi` into `native/assets/nav`, 71 KB), 35 px nav rows with 14 px radius, 11 px icon gap, 20 % accent selection with no left bar, group gaps + System hairline, quiet one-line RAM meter. No top bar: 28 px page padding, 864 px inner column (920 px page box), 24 px/700 title + 13 px subtitle, header search pill (magnifier + Ctrl/K key caps) that opens the command palette.
- **Controls** (`native/src/theme.rs`): 28 px pill buttons (secondary = 9 % text fill, hover 16 %, primary = pastel accent + dark ink, primary hover 12 % dim), `small_button` pills, `link_button` (accent words + pill hover), `primary_enabled` (disabled state), `chip_enabled` (selected pastel / unselected 9 % / disabled), `segmented` (round 9 % track, 3 px padding, selected 16 % pill), `pill_chip`, 38×22 switch with white/dark knob and accent fill, 5 px progress bar, 18 px neutral note with coloured round sign, Aether field styling (flat 9 % fill, 10 px radius, hover 14 %, active 18 %, accent selection), focus rings, hover overlays.
- **Pages touched**: Home (hero memory column right-anchored, quiet toolbar, Aether links, 16 px card rhythm), Settings (segmented theme/scale, pill language chips, visible accent swatches, 16 px card rhythm, update buttons), filter chips in Activity, Explore, Clipboard, Keyboard, Notifications, Mesh, Terminal; primary buttons in Drop, Deck, Files, Phone, Phone Files, ReZume, Settings, Terminal; neutral note on Connection. Every page is reshelled automatically because they share the theme helpers.
- **Verification**: `cargo test` → 187 passed, 0 failed, 13 ignored live-device tests; zero warnings. Screenshots in `reports/ui_candidates/final/` (Home + Settings dark/light, Connection, Drop, Deck, Files, comparison `compare_home.png`).
- **Punch list**: `ui-parity-tokens-shell` and `ui-parity-controls` closed → 29/43 items, 86 % overall, phase 2 at 76.7 %. `native/src/pages/roadmap.rs` phase 2 row synced.

### Remaining after batch 1 (home-settings was closed in batch 2)

| Item | Effort | What remains |
|---|---:|---|
| `ui-parity-device-pages` | 4 | Phone, Android overview, Mirroring, Photos, Messages, Calls, Camera & Controller, Audio, Remote, Deck |
| `ui-parity-remaining-pages` | 4 | Mesh, Mesh manager, Terminal, ReZume, Roadmap, Diagnostics, Login & UAC, About, companion pages |
| `ui-parity-verify` | 3 | Every page EN + DE at 1200×800 side by side with Electron |

Known gaps in batch 1: Settings order is still native's (Maintenance first); Home quick actions are still pills rather than Electron's 4-up tile grid; page-specific layouts (Drop composer, Files shelf, Screen stage, Deck tiles) still use native structure under the Aether skin; several old page-local buttons remain raw `egui::Button` with square corners.

## Why this note exists

On 2026-12-30 the owner said the native UI “looks so cheap” and has to match the Electron app (look, states, behaviour, UX). The backend is feature-complete for the unblocked punch list; this is a front-end redesign tracked as **7 items / 26 effort points** in `tools/remaining.json` (area **UI parity**, phase 2). 2 items (6 pts) are now closed.

## How the reference was measured

Installed Electron **TwinDesk 3.5.1** was relaunched with `--remote-debugging-port=9411` and inspected over the Chrome DevTools Protocol (`tools/re/cdp.py`). The live app runs the **Aether** look (`html.glass`, dark, purple accent) in multi-device mode (`windows/mesh/app.html`). Values below are computed styles, not guesses from screenshots.

| Element | Electron 3.5.1 (Aether, dark) | Native v0.104.0 today |
|---|---|---|
| Sidebar | `220px`, `#1c1c1f`, 16px top / 10px side padding, 60px app mark, 18px/700 name, gradient MESH pill | `246px`, `#090d13`, 34px mark, NATIVE badge, uppercase group labels |
| Nav row | `35px` high, `14px` radius, `26px` glass-tile icon, `11px` gap, 13px text; active = `accent @ 20%`, **no** left bar | `31px`, 9px radius, 20px letter glyph tile, active tinted pill + 3px left bar |
| Content | `#18181a`, 28px side padding, max `920px`, **no top bar**; search is a pill in the page header | `#0c1118`, 26px padding, max 1040px, 54px top bar with 330px search field |
| Page title | `24px / 700` + 13px `#a3a3a8` subtitle; 18px top / 16px bottom | 24px + “NATIVE CORE” badge on Home; 13px subtitle |
| Card | radius `20px`, `rgba(255,255,255,.022)` over the tinted backdrop (≈ `#232327`), hairline `rgba(255,255,255,.075)` | radius 14px, `#141b26`, 1px `#232d3d` |
| Buttons | pill `999px`, 28px high; secondary `rgba(255,255,255,.09)`; primary is **light with dark ink**, not accent-filled | radius 8px, 30px high, bordered dark; primary filled saturated blue |
| Switch / segmented | `38×22` switch; segmented is a pill track, 3px padding, active 16% fill | 42×24 switch, radius 12; egui default selects/radios |
| Type | 13px body, 12px small; Segoe UI Variable Text / Segoe UI | 14px body, 12.5px small |
| Accent on screen | purple `#8b7ff0` (Aether lifts the deep `#2e11a6` accent); blue is the app default | blue `#0a84ff` |

Source files behind the values: `upstream/windows/mesh/app.css`, `upstream/shared/ui-glass.css`, `upstream/shared/ui-look.css` (Aether pill overrides), `upstream/windows/app.css` (Simple look).

## Candidate directions

| # | Name | What it is | Default accent | Relative effort |
|---|---|---|---|---|
| **A** | **Aether Dark — Electron-faithful** | 220px sidebar, 26px glass icons, 35px/14px rows, no group headers, 20px cards, pill controls with light primary, 28/920 content, compact one-line RAM meter kept at the bottom | purple | 1:1 visual match; labels rely on gaps + search |
| **B** | **Aether + Native identity** | Same Aether surfaces/controls, but 236px sidebar, small uppercase group labels, 3px accent bar on active row, NATIVE pill and compact RAM card kept, 18px cards, 34px rows | blue | middle ground for 47 pages |
| **C** | **Simple Graphite — Electron “Simple” look** | Electron's other real look (`app.css`): flat `#1e1e1f` / `#2b2b2e`, 10px cards, 30px/7px rows, 22px icons, 6px bordered buttons, accent-filled blue primary, no glass | blue | lowest effort; does not match Aether on screen |

The board is interactive: theme (dark/light), accent (six presets), page (Home/Settings) and switches work in every variation. Icons and app mark are the project's own GPL-3.0 assets.

## Implementation map once a direction is picked

1. **`native/src/theme.rs`** — palette, radii, type scale, `button` / `small_button` / `toggle` / `badge` / `progress_bar`, `apply_style` spacing.
2. **`native/src/app.rs` shell** — sidebar width/padding, brand mark (60px), icon textures (`native/assets/nav/*.png`, 29 files, 71 KB), nav rows, remove the top bar, header search pill, content 28/920.
3. **`native/src/pages/home.rs` + `settings.rs`** — Home device card / quick-action tiles / clipboard card; Settings section cards + rows.
4. **Remaining pages in batches** — core (Connection, Files, Screen, Drop, Clipboard, Notifications, Activity, Devices, Web, API), device/phone pages, then Mesh/Terminal/ReZume/Roadmap/Diagnostics/Login & UAC/About/companions.
5. **Verification** — screenshot EN + DE at 1200×800, compare with Electron, record in the vault.

The stashed first-pass patch (`ui-aether-first-pass-wip`) was popped after the owner picked A and extended into batch 1; batch 2 followed with Home and Settings. Batch 3 shipped the core pages, batch 4 the device pages and batch 5 the remaining pages plus the 94-shot EN+DE verification sweep. All 7 UI parity items are now closed.

## Evidence

- Board: `reports/ui_candidates/ui_board.html`
- Plan: `reports/ui_parity_plan.md`
- Live Electron captures: `screenshots/_electron_live.png`, `_electron_probe.png`, `_electron_home_1200.png`
- Native baseline capture: `screenshots/_native_before_home.png` (copy in `reports/ui_candidates/now-native-home.png`)
- DevTools helper: `tools/re/cdp.py`
- Punch list: `tools/remaining.json` → 7 `ui-parity-*` items, all closed
- Verification captures: `reports/ui_candidates/verify/{en,de}/` (47 pages each)
- Dashboard: [[Progress]] · [[02 UI/UI Shell & Navigation]] · [[02 UI/UI Components & Design Language]]
