---
type: feature
tags: ["twindesk", "feature", "web"]
---

# TwinDesk Web

Any device with a browser joins the desk at **`twindesk.local`** — no app to install. On iPhone/iPad this is the third connection path (Safari), alongside the app and Bluetooth-only ANCS.

## How it works

- The desktop runs a small web server / relay endpoint on the local network; the browser client is `web/` (`index.html`, `app.js`, `deck.js`, `pcapps.js`, `plugins.js`, `sw.js`, `td-bridge.js`, vendor assets, 18 languages).
- A browser device is paired like any device (QR/code) and appears as a tile (`#webdevs`). While its tile is picked, the sidebar shows web-device pages `wd-*` (`shared/ui-web.js`).
- **Permissions per browser device:** screen, control, files, clipboard, notifications, etc. are switched on its pages (`webAllow`).
- Pages for a web device: `wd-overview` (device hero), `wd-drop` (messages/files with this device; drag files here to send), plus variants of the desktop features. `WEB_KEEP` lists pages shared between web and normal mode (TwinDesk Web, AirPlay & SMB, General, About).
- The web client includes **Deck** (tile grid), remote/touchpad, file send, clipboard, screen view, Flick shelf, and plugin pages (e.g. Shared notepad/canvas).

## Connection page integration

- **TwinDesk Web devices** card lists paired browsers; “Manage TwinDesk Web” opens the `web` page.
- The page master switch turns the local web server on/off; status badge `on` when active.

## Pages and modules

- [[02 UI/Pages/web - TwinDesk Web]]
- `wd-overview`, `wd-drop` and the other `wd-*` pages (see [[02 UI/Pages Index]]; they are web-only variants registered in `shared/ui-web.js` and are listed in `vault_data/inventory.json` under `all_tab_registrations`)
- [[02 UI/Pages/airplay - AirPlay & SMB]]
- Source: `shared/ui-web.js`, `web/`, `windows/web.js`, `windows/server.js`.

## Native TwinDesk v0.1 status

**Planned.** No embedded web server or browser client yet. The native Rust core can host an HTTP/WebSocket server with a small static client without bringing Chromium into the desktop process; phase 5 of [[04 Migration/Migration Roadmap]].
