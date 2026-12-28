---
type: ui
tags: ["twindesk", "ui", "navigation"]
---

# UI Shell & Navigation

The Windows renderer is a single HTML document (`windows/app.html`) with a persistent left sidebar and one `<section class="page">` per registered tab. All pages are built eagerly-ish through lazy view wrappers, but only the active page is visible; state is pushed from the Electron main process and every page re-renders from that state.

## DOM skeleton

```
<body>
  <nav id="sidebar">           identity block, device tiles, #nav tab list
  <main id="content">
    <section id="banner">      pairing banner (code + "Codes match" / "Cancel")
    <div id="pages">           one section.page per UI.tab registration
  </main>
  overlays / popups            pairing popups, command palette, tour, setup, updater modal
</body>
```

Styles are split across `windows/app.css`, `windows/app-pages.css` and a long list of shared `shared/ui-*.css` modules (phone hub, device pages, look, iPhone, shelf, arrange, home, web, drop, cursor portals, glass, skin, tour, sound mix, key presets, KVM map, updater).

## Sidebar

1. **Identity block** — app mark, “TwinDesk”, a status dot and one line of state:
   - `Not paired` → `Pairing…` → `Reconnecting…` → `Identity changed`
   - connected: `<peer name>, <transport>, <rtt> ms` (transport hidden when Wi-Fi)
2. **Device tiles** — `#phones`, `#pcs`, `#webdevs` render known/connected devices above the tab list. Clicking a phone or computer switches the whole page set to that device kind (`shared/ui-kinds.js`). A phone tile can open the nav-hidden `phone` page.
3. **Tab list** (`#nav`) — icon tile + label + state span, grouped with small gaps and one separator above bottom items:
   - Start: Home, Explore, Connection
   - Devices: Overview (per kind), Drop, Messages, Calls, Photos, Apps, Mirroring, Phone Files, Mount, Remote, Deck, ReZume
   - Screen & Input: Receive screen, Share screen, Mouse, Keyboard, Camera & Controller
   - Share: Activity, Clipboard, Notifications, File Sharing, Audio, Terminal
   - Multi-device: Multi-device, Mesh manager, TwinDesk Web, AirPlay & SMB
   - System: General, Plugins & Modules, TwinDesk iPhone, Login & UAC, Phone unlock, Debug, About
4. **Grouping constants** (in `windows/app.js`): `GROUP` assigns each tab base id to a group; `ORDER` fixes the default order; `ALIAS = { phone: 'overview' }` maps old names. `UI.arrangeOwn(...)` and `UI.arrangeHold(nav)` apply the user's saved per-device-kind arrangement (rename, reorder, groups/boxes, hide/show, custom pages) from `shared/navlayout.js` + `shared/ui-arrange.js`.

## Page lifecycle

For each tab definition:

1. `buildPage(def)` creates the `section.page` and its header:
   - `<h1>` title/heading, optional phase pill, beta/tag pill
   - description paragraph
   - optional page-level `master` switch
   - optional `wifiOnly` gate (disabled when the session is over Bluetooth, with a button to move to Wi-Fi)
   - optional `macOnly` note (e.g. “Not on Linux yet”)
2. A `FeatureArt` introduction picture replaces settings until the page is switched on (or dismissed once for switch-less pages). Pages in `FeatureArt.OFF` are empty while off.
3. `def.build(body, page)` returns the page's `render(state)` function. A build failure is caught so one broken tab cannot take down the sidebar.
4. `renderPage(view, state)` updates the gate/note/master/art, calls `render`, then fills `{name}`/`{me}` placeholders.

`show(id)` resolves aliases, device variants (`UI.pick`), and web-device sub-pages; hidden pages redirect to Home or Connection. `home(state)` chooses: ANCS Home → linked device Overview → Home (if present) → Connection.

## State and updates

- Main pushes a single serialisable **state object** (link, discovery, found, pairing, clipboard, files, notifications, phone hub, mesh, audio, camera, settings, etc.). Pages read it; actions call `api.*` IPC methods.
- `api.setTab(...)` persists the last tab; `UI.rerender()` re-renders the current page from other pages (Home settings cards).
- `UI.state` is also used by the command palette/search index (`shared/ui-search.js`, `shared/search-index.js`).

## Pairing and popups

- **Pairing banner** (`#banner`) shows the 6-digit code and “Codes match” / “Cancel”.
- Separate Electron windows exist for phone view, app view, HUD, monitor, sender, sound, own-sound and call audio; each has its own preload and HTML file.
- `pairpop.js`, `ui-qrpair.js`, `ui-adbqr.js`, `ui-iphone.js`, `ui-android.js` drive device-specific pairing flows.
- `ui-tour.js`, `ui-welcome.js`, `ui-intro.js`, `ui-setup.js` provide onboarding; `ui-updater-modal.js` handles updates.

## Keyboard and command palette

- Search / command palette (`Ctrl+K`/`Cmd+K`) is the plugin `command-palette` in the store; the built-in `shared/ui-search.js` + `shared/search-index.js` already search pages, features, settings and commands, and are reachable from the search entry.
- The built-in search index includes pages, commands, features and setting names, with typo tolerance and usage learning when the plugin is installed.

## Responsive / device-kind behaviour

- `shared/ui-kinds.js` selects page variants for computer / Android / iOS / TV / web / none. `TV_PAGES`, `ALWAYS_PAGES`, `WEB_KEEP` whitelist what each kind can show.
- iPhone-only Bluetooth mode (`ANCS`) shows `ancs-home` instead of the normal Home and swaps in iOS Calls/Messages pages.
- TwinDesk Web pages (`wd-*`) exist while a browser device tile is selected.

## Native TwinDesk mapping

The native shell reproduces the sidebar, grouping, active state, page headers, master switches, search overlay and dark/light appearance. It is a **clean-room egui implementation**, not an embedded Chromium view. See [[02 UI/UI Components & Design Language]] and [[04 Migration/Native Architecture (To-Be)]].
