---
type: ui
tags: ["twindesk", "ui", "design-system"]
---

# UI Components & Design Language

TwinDesk uses a macOS-inspired “Aether” design language: rounded cards on a softly tinted background, a narrow icon sidebar, coloured gradient icon tiles, compact pill buttons, blue switches, and a consistent row pattern (`title`, optional hint, control on the right).

## Visual system

- **Themes:** Aether (default) and Simple, plus store themes (e.g. Pastels). Each has light and dark variants. Theme choice is in `shared/look.js`, applied early by `shared/look-early.js` to avoid a flash; native `nativeTheme` follows it.
- **Accent colour:** user-selectable; theme accents can override (`themeAccent`).
- **Backdrop:** optional wallpaper/backdrop style for the app background.
- **Glass / skin:** `shared/ui-glass.css`, `ui-skin.css`, `ui-look.css` add translucent surfaces and icon-tile gradients.
- **Sidebar icon tiles:** each page has a gradient `color` and an icon name; `UI.glassIcon(tile, color, icon)` paints it.
- **Typography:** system UI stack (Segoe UI on Windows); compact sizes, strong page titles, muted descriptions.
- **Density:** rows are compact, grouped into cards; pages are long, scrollable single columns with section cards.

## Core components (renderer)

| Component | Helper | Behaviour |
|---|---|---|
| Page header | `buildPage` | Title, optional phase/tag pills, description, optional master switch |
| Card | `UI.card(title, children, {actions})` | Rounded section with header title and optional action buttons |
| Row | `UI.row(title, hint, controls, opts)` | Left text + right controls; `opts.literal` disables `{name}` substitution; `row.update(state)` for live values |
| Note | `UI.note(kind, text)` | Inline info/warn/success callout |
| Button | `UI.button(label, onclick, variant)` | Variants: default, `primary`, `small`, `destructive`, `grow` |
| Switch | `UI.switch(onChange, {label, disabled})` | Pill toggle; page master switches use the same look |
| Select / pictures | `UI.select(options, cb)`, `UI.pictures(options, cb)` | Dropdown or illustrated segmented choices |
| Input | `el('input', {...})` | Text/password/number/tel, with aria-labels |
| Grouped sections | `UI.groupedSections([...])` | Connection-style grouped lists with subheadings |
| Empty state | page-specific `hub-empty`, `hm-empty` | Line icon + explanatory text |
| Pairing banner | `#banner` | Code + “Codes match” / “Cancel” |
| Popups / sheets | `pairpop.js`, `ui-carddeck.js`, `ui-arrange.js` | Pairing, card picker, arrangement editors |
| Command palette | `ui-search.js` / plugin | Search pages, settings, commands, devices, contacts, apps |

## Page header states

- **Off page:** settings dim, introduction art shown until switched on.
- **Unavailable for this peer:** note shown, controls disabled (`macOnly`, e.g. “Not on Linux yet”).
- **Bluetooth-only session:** Wi-Fi-only pages show a gate with a button to switch to Wi-Fi Direct.
- **Badge states:** `on` (active), `warn` (attention), counts (unread), `''` none — rendered by `renderSidebar`.

## Appearance settings (General › Appearance)

- Theme / style picker with live preview
- Light / dark / system mode
- Accent colour
- Backdrop
- Tray icon style
- “Show a popup when switching” (Off / While connected / Always)
- Phone wallpaper on tile/Overview
- Media controls visibility
- “Keep display awake”
- “Hide TwinDesk from screen shares”

## Localization and accessibility

- **18 languages**, including RTL Arabic, Persian and Hebrew (`dir` handled by look layer). All UI strings go through `I18n.t()` with `{placeholder}` interpolation.
- Buttons and inputs carry `aria-label`, `role=tab`/`tabpanel`, `aria-selected`, `aria-controls`; nav is labelled “Sections”.
- Focus-visible styling and reduced-motion handling exist in shared CSS.

## Native TwinDesk v0.1 appearance

- Single-window Rust/egui app with a **dark/light theme**, blue accent and custom-painted rounded cards.
- Sidebar: 236 px, TwinDesk mark, status dot + peer line, grouped nav with glyph tiles, active accent bar.
- Cards: 14 px radius, subtle border, 16–20 px padding; section titles 15–16 px semibold; muted hints.
- Segoe UI (with fallback) is loaded from the system font directory to keep the binary small and the text native.
- Pages are clean-room layouts; they do **not** reuse upstream HTML/CSS. Visual parity is close in structure and tone, not pixel-identical. See [[04 Migration/Parity Matrix]].
