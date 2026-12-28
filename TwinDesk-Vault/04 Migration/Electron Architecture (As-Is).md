---
type: migration
tags: ["twindesk", "migration", "electron", "architecture"]
---

# Electron Architecture (As-Is)

TwinDesk for Windows is an Electron 44 application with a large Node.js main process, a DOM renderer and several native helpers. The source is `upstream/windows/` (24,369 JS lines at the top level), `upstream/shared/` (461 JS files, 85,377 lines) and helpers in `windows-helper/`, `native/tdfast/`, `ios-control/`, `ios-signer/`.

## Process model

```
┌──────────────────────────── TwinDesk.exe (Electron 44.10.1) ────────────────────────────┐
│ main process (Node 24)                                                                  │
│   main.js (~120 KB)  ipc.js (~38 KB)  settings.js  discovery.js  link.js  peer.js       │
│   server.js  kvm.js  filedrop.js  filerecv.js  clip.js  notifs.js  phone-bridge.js ...  │
│   loads shared/*.js (protocol, state machines, phone hub, drive, mesh, plugins)          │
├─────────────────────────────────────────────────────────────────────────────────────────┤
│ renderer #1  app.html + app.js + 100+ ui-*.js  (sandboxed, contextIsolation, CSP)       │
│ renderer #2  phoneview / appview / monitor / hud / sender / sound / call windows         │
├─────────────────────────────────────────────────────────────────────────────────────────┤
│ utility processes  fx2 HTTPS file server, audio, media, etc.                             │
│ GPU process        Chromium compositor                                                   │
└─────────────────────────────────────────────────────────────────────────────────────────┘
       │ IPC (preload-app.js, preload-*.js)           │ child_process / spawn
       ▼                                               ▼
  renderer API (window.td)                    native helpers: windows-helper (C#/C++ capture,
                                               calls, pad, shellmenu, vcam), tdfast (Rust UDP
                                               input lane), bundled adb, ios-control, ios-signer
```

## Key modules

| Layer | Files | Responsibility |
|---|---|---|
| Lifecycle & windows | `windows/main.js` | single-instance lock, tray, `BrowserWindow`s, nativeTheme, global shortcuts, notifications, protocol handlers, state push |
| IPC | `windows/ipc.js`, `preload-*.js` | ~150 IPC channels; renderer calls `api.*` |
| Networking | `discovery.js`, `link.js`, `peer.js`, `server.js`, `hostpair.js`, `identity.js`, `wired.js`, `wifi.js`, `wake.js` | UDP discovery, TLS WSS session, pairing, identity, wake-on-LAN |
| Input | `kvm.js`, `remote-input.js`, `native-screen.js`, `screen.js`, `monitor-*.js` | pointer/keyboard sharing, screen capture, monitor window |
| Files | `filedrop.js`, `filerecv.js`, `dragrecv.js`, `fclip.js`, `fetchfile.js`, `sendto.js`, `smb.js` | drag/drop, transfer queue, shared folders |
| Clipboard | `clip.js`, `shared/clipsync.js`, `clipimage.js`, `cliprecent.js` | text/picture sync, filtering, history |
| Notifications | `notifs.js`, `shared/notifrules.js`, `shared/ancs*.js` | OS notifications, rules, ANCS |
| Phone | `phone-bridge.js`, `phoneview*.js`, `adb.js`, `scrcpy.js`, `callaudio.js`, `pcscreen.js`, `pcapps.js`, `peerapps.js` | Android bridge, mirroring, calls, apps |
| Audio / camera | `sound.js`, `vcam.js`, `gamepad.js`, `hud.js`, `helper.js` | sound routing, virtual camera, controller |
| Platform helpers | `vdd.js`, `firewall.js`, `sshd.js`, `terminal.js`, `explorer.js`, `shellmenu.js`, `activity.js` | virtual display, firewall, SSH, shell, Explorer menus, activity readers |
| UI | `windows/app.js`, `ui-*.js`, `app.css`, `app-pages.css`, `shared/ui-*.js/css` | sidebar, pages, popups, themes, 18 languages |

## Data flow

1. `main.js` creates services (discovery, link, clipboard, files, phone bridge, …) and loads settings.
2. Services call `buildState()` and push a serialised **state** object to the main window; the renderer's `UI.state` updates and the active page's `render(state)` runs.
3. User actions call `window.td.*` (exposed by preload) → `ipcMain` handlers → services → new state pushed back.
4. Native helpers are spawned as child processes and communicate over stdio/HTTP/UDP; `tdfast` owns the tdv2 UDP lane and fx2 owns a separate HTTPS server.

## Why it uses so much RAM

Measured on this PC with the installed 3.5.1 build, idle with the main window open (see [[05 Benchmarks/Electron Baseline]]):

| Process | Working set |
|---|---:|
| main (Node + all loaded modules + native bindings) | **293.7 MB** |
| renderer (main UI, Chromium) | 145.2 MB |
| utility #1 (fx2/file server) | 88.6 MB |
| utility #2 | 86.8 MB |
| utility #3 | 78.9 MB |
| second renderer | 77.1 MB |
| GPU process | 68.1 MB |
| utility #4 | 57.2 MB |
| **Total** | **895.6 MB** (private 452.3 MB) |

The cost is structural, not a leak: each Electron process carries its own V8 isolate, Chromium/Node runtime overhead and loaded modules; the main process alone (before the UI) is ~294 MB. This is why moving the **shell and control plane** to a single native process is the single biggest lever.

## Constraints discovered

- `windows/package.json` pins Electron `^44.10.1`; the installed exe is 246 MB and ships Chromium resources.
- Renderer is sandboxed with strict CSP; it cannot call Node directly — everything goes through preload/IPC.
- The renderer depends on Chromium-only features (DOM, CSS backdrop/glass, WebAudio, WebRTC, `<dialog>`, etc.) and 100+ script globals (`UI`, `I18n`, `TdModules`, …).
- A “just wrap the website in a smaller shell” migration would keep Chromium and most of the RAM; a real reduction requires replacing both the shell **and** the Node control plane.
- The real-time pieces are already native (`tdfast`, capture helpers), which de-risks the performance-critical part of the rewrite.

## Related

- [[04 Migration/Native Architecture (To-Be)]]
- [[04 Migration/Parity Matrix]]
- [[06 Reference/Source Map]]
