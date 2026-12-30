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
