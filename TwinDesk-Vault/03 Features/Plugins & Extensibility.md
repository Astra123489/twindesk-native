---
type: feature
tags: ["twindesk", "feature", "plugins", "extensibility"]
---

# Plugins & Extensibility

Plugins add whole features to TwinDesk: pages, tools, windows, animations, themes and phone-side pages. They need TwinDesk 3.4+ and are installed from **General › Plugins & Modules › Open › Browse**. Each shows what it may use before install; the store is at [InukaAsith/twindesk-plugins](https://github.com/InukaAsith/twindesk-plugins).

## Store plugins highlighted in the README

| Plugin | What it does |
|---|---|
| **Notchie** | A dynamic-island notch for all devices: music with lyrics, dock for windows/desktops, phone control, notifications, batteries, file shelf, day, notes, Gemini |
| **AI agents** | Claude, Cursor, Codex etc. can look up messages/contacts, save photos, send files; per-permission Off/Ask/Allow, preview window, Stop |
| **Command palette** | One shortcut finds/runs actions, devices, contacts, phone apps, notifications, settings, pages; typo tolerance, usage learning |
| **Crossing animations** | Eight pointer-crossing animations: Tide, Aurora, Petals, Constellation, Confetti, Sound bars, Frost, Fireflies; multicolour or two colours |
| **Key mapping** | Keyboard/mouse/controller mapped onto phone game controls; per-game layouts |
| **Automations** | “When this happens, do that” rules; twelve ready-made (lock when away, mute for a call, copy sign-in codes…), custom triggers |
| **LocalSend** | Files, folders and text to/from any LocalSend device; asks before saving |
| **Pastels** | Mint/peach/lavender theme with own accent colours |
| **TwinDesk CLI** | 24 commands for terminal/scripts |
| **Ping** | How fast computers answer |

## How plugins integrate

- **Renderer:** `shared/ui-plugins.js` loads plugin manifests/pages; plugin pages register as tabs (`UI.tab({ id, plugin: plugin.id, title, desc, icon, color, order: 80, build })`), can add Home/General cards and Deck tiles.
- **Main process:** `windows/plugins.js` / `windows/plugin-*.js` handle install, updates, enable/disable, permissions and message passing; `shared/modules.js` handles built-in modules that can be switched off at start (off modules are not loaded).
- **Phone/Web:** a plugin can have pages in Android/iOS apps and TwinDesk Web (Shared notepad, Shared canvas).
- **Plugin UI contract:** pages are HTML/DOM fragments (`p.html ? sheet(...) : place(...)`) with a power switch; `plugin-rows.js` renders installed rows.
- **Security:** each plugin declares capabilities shown before install; plugins are open source and reviewed before listing.

## Built-in modules vs plugins

- **Modules** are TwinDesk's own features that can be disabled in General › Plugins & Modules (Flick, File Shelf, Home, Login & UAC, etc.); disabled modules are excluded from startup (`Mods.offQuery`).
- **Plugins** are external additions from the store.

## Pages and modules

- [[02 UI/Pages/general - General]] (Plugins & Modules card)
- Source: `shared/ui-plugins.js`, `shared/plugin-rows.js`, `shared/modload.js`, `shared/modules.js`, `windows/plugins.js`, `plugins/README.md`, `docs/plugins.md`.

## Native TwinDesk v0.1 status

**Planned.** No plugin runtime or store yet. A native plugin API should be capability-based (WASM or signed process) rather than injecting DOM into the UI; phase 6 of [[04 Migration/Migration Roadmap]].
