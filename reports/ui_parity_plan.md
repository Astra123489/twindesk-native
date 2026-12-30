# UI parity with the Electron app — plan (not started yet)

The native backend is feature-complete for the unblocked punch list, but the egui UI was only themed generically;
it does **not** yet match the Electron app's look, states and behaviour. This is a front-end redesign, tracked
separately from the backend punch list until the items are added to `tools/remaining.json`.

## Source of truth (upstream, in `upstream/`)
- `windows/app.css`, `windows/app-pages.css`, `windows/hud.css`, `windows/phoneview.css`, `windows/monitor.css`
- `shared/ui-*.css` modules (phone hub, device pages, look, iPhone, shelf, arrange, home, web, drop, cursor portals, glass, skin, tour, sound mix, key presets, …)
- `windows/app.html` / `app-pages.css` for layout structure (sidebar, top bar, cards, grids, empty states, toasts, modals)

## Steps
1. **Design tokens**: extract the Electron palette (background layers, card surfaces, borders, accent, good/warn/bad, text tiers, radii, shadows, spacing scale, font stack/sizes) from `app.css` + `shared/ui-*.css` into `native/src/theme.rs` (replace the current generic dark palette). Light/dark + accent presets as in upstream.
2. **App shell**: sidebar (width, logo, grouped nav, active pill, icons, collapse behaviour), top bar (page title/subtitle, status chips, search/command palette, window controls), content max-width/padding, card frame + section titles, toast placement/animation, modal/dialog chrome — match `app.html`/`app.css`.
3. **Controls**: buttons (primary/secondary/ghost/danger, sizes, radii, hover/active/disabled/focus ring), toggles (Electron switch look), text inputs/selects/sliders, badges/chips, tabs/segmented controls, progress bars, empty states, list rows, tables.
4. **Pages**, in order of daily use: Home (card deck grid), Settings (two-column sections), Files (shelf + transfers), Screen, Phone / Android overview, TwinDesk Web, Drop, Clipboard, Notifications, Activity, Devices, Connection, Local API, Mesh, Mirroring, Photos, Messages, Calls, Terminal, Roadmap, About, … (all 46).
5. **Verification**: screenshot each page in DE and EN at 1200×800 (`--screenshot`) and compare side by side with the Electron app (run upstream Electron build or use its CSS/screenshots); iterate until layout, colours, typography and interaction states match.
6. **Behaviour parity**: hover/focus/disabled states, keyboard navigation, empty/loading/error states, toast + dialog behaviour, card reorder/hide, sidebar collapse, animations.

## Status
- 2026-12-30: requested by the owner ("the UI looks so cheap … has to match the Electron one"). Not started; plan recorded here.
- 2026-12-30 08:35: reverse-engineered the installed Electron 3.5.1 Aether look over DevTools (`tools/re/cdp.py`) and built the standalone candidates board `reports/ui_candidates/ui_board.html` (NOW reference + variations A/B/C, interactive theme/accent/page/switches). 7 UI punch-list items added to `tools/remaining.json` (26 effort points, all open); overall 85 %.
- 2026-12-30 08:58: owner picked **Variation A — Aether Dark, Electron-faithful** and asked for components to be copied bit by bit (look, behaviour, state changes). **Batch 1 applied**: OKLCH accent system (raw accent → accent text / pastel primary / switch fill / 20 % selection), tinted 20 px cards, light theme, 220 px sidebar with 26 px glass icons (29 PNGs from `upstream/shared/gi`), no top bar, 28/864 content column, header search pill, pill buttons/chips/segmented/38×22 switch, Aether fields, neutral note helper; Home hero/toolbar, Settings controls, filter chips and primary buttons across pages. `ui-parity-tokens-shell` + `ui-parity-controls` closed → 29/43 items, 86 %, phase 2 76.7 %. 187 tests pass, zero warnings. Screenshots in `reports/ui_candidates/final/`. Remaining: Home/Settings redesign, core/device/remaining pages, EN+DE verification (5 items, 20 pts). Version still 0.104.0 (no release bump yet).
- 2026-12-30 09:17: **Batch 2 applied**: Home hero is now an Electron-style device card (painted monitor, 21 px name, status, pill actions, right-hand Address/Link/TwinDesk/Memory facts column) and Quick actions are a 4-column 92 px tile grid with glass icons; the top toolbar only shows in edit mode. Settings is now an Electron General-page layout: 206 px in-page section nav + one open card (max 640 px), sections Appearance → Behaviour → Network → Language → Folders & data → Updates → Maintenance → App lock (PIN), Appearance default. `ui-parity-home-settings` closed → 30/43 items, 87 %, phase 2 81.4 %; Roadmap row synced. 187 tests pass, zero warnings; release rebuilt + installed. Remaining UI: core pages, device pages, remaining pages, EN+DE verification (4 items / 16 pts).
