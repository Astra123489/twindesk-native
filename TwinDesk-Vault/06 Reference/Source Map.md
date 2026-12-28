---
type: reference
tags: ["twindesk", "reference", "source"]
---

# Source Map

Where to look in `upstream/` for each part of TwinDesk. Paths are relative to the repository root; the clone is pinned at the commit present in `upstream/.git`.

## Top level

| Path | Contents |
|---|---|
| `windows/` | Windows Electron main process, preloads, renderer pages, helpers glue, tests, installer scripts |
| `mac/`, `linux/` | Desktop shells for macOS and Linux (same renderer architecture, platform code) |
| `shared/` | 461 JS modules + CSS + 18 languages shared by desktop shells (protocol, UI pages, phone hub, drive, mesh, plugins, etc.) |
| `web/` | Browser client (`twindesk.local`) with Deck, remote, plugins, service worker, 18 languages |
| `android/`, `android-tv/` | Native Android / Android TV apps (Kotlin) |
| `ios/`, `ios-control/`, `ios-signer/` | iPhone/iPad app and the Windows-side signer/installer helpers |
| `windows-helper/` | C#/C++ helpers: capture, calls, pad, shellmenu, vcam |
| `native/tdfast/` | Rust input lane (tdv2 UDP) |
| `plugins/` | Plugin documentation (store content lives in `InukaAsith/twindesk-plugins`) |
| `docs/` | Protocol, mesh, drive, Flick, Full KVM, phone unlock, plugins, local API, relay, screen mesh, widgets, etc. |
| `CHANGELOG.md` | Full release history; 3.6.x is the current line |
| `README.md` | Feature overview, comparisons, setup guides |

## Windows desktop key files

| Area | Files |
|---|---|
| Main process | `main.js`, `ipc.js`, `store.js`, `settings.js`, `identity.js`, `hostpair.js`, `pair*` |
| Windows / tray / theme | `main.js` (`createMainWindow`, `createTray`, `applyTray`), `shared/look.js`, `ui-*.css` |
| Discovery & link | `discovery.js`, `link.js`, `peer.js`, `server.js`, `wired.js`, `wifi.js`, `wake.js` |
| Input / KVM | `kvm.js`, `remote-input.js`, `native-screen.js`, `screen.js`, `monitor*.js`, `hud*.js` |
| Clipboard | `clip.js`, `fclip.js`, `shared/clipsync.js`, `clipqueue.js`, `cliprecent.js`, `clipimage.js` |
| Files | `filedrop.js`, `filerecv.js`, `dragrecv.js`, `fetchfile.js`, `sendto.js`, `smb.js`, `explorer.js`, `shellmenu.js` |
| Notifications | `notifs.js`, `shared/notifrules.js`, `battery-alerts.js`, `disconnect-alerts.js` |
| Phone bridge | `phone-bridge.js`, `phoneview*.js`, `adb.js`, `scrcpy.js`, `callaudio.js`, `pcscreen.js`, `pcapps.js`, `peerapps.js` |
| Audio / camera | `sound.js`, `sound-renderer.js`, `vcam.js`, `gamepad.js`, `hud.js` |
| Terminal / SSH | `terminal.js`, `sshd.js` |
| Virtual display | `vdd.js`, `windows-helper/vdd-*` scripts, `scripts/vdd-*.ps1` |
| UI pages | `ui-overview.js` (Connection), `ui-share.js`, `ui-receive.js`, `ui-cursor.js`, `ui-keyboard.js`, `ui-clipboard.js`, `ui-notifs.js`, `ui-files.js`, `ui-audio.js`, `ui-apps.js`, `ui-terminal.js`, `ui-mount.js`, `ui-multi.js`, `ui-phone.js`, `ui-general.js`, `ui-about.js` |
| Renderer shell | `app.html`, `app.js`, `app.css`, `app-pages.css`, `ui-kit.js`, `preload-app.js` |

## Shared page modules

| Page(s) | Files |
|---|---|
| Home, Explore, Connection | `ui-home.js`, `ui-homegrid.js`, `ui-live-cards.js`, `ui-carddeck.js`, `ui-explore.js`, `ui-intro.js`, `ui-welcome.js`, `ui-setup.js` |
| Device overviews | `ui-device-parts.js`, `ui-device-pc.js`, `ui-device-android.js`, `ui-device-ios.js`, `ui-device-tv.js`, `ui-ancs-home.js` |
| Phone hub | `ui-hub.js`, `ui-calls.js`, `ui-messages.js`, `ui-media.js`, `ui-pfiles.js`, `ui-apps-share.js`, `ui-mirror.js`, `ui-ios-screen.js`, `ui-ios-sign.js` |
| Input | `ui-cursor.js`, `ui-keyboard.js`, `ui-remote.js`, `ui-key-prefix*.js`, `kvm-*.js`, `cursor-*.js` |
| Sharing | `ui-clipboard.js` (win), `ui-notifs.js` (win), `ui-timeline.js`, `ui-files.js` (win), `ui-drive.js`, `ui-outbox.js`, `ui-qrshare.js`, `ui-shelf.js`, `ui-flick.js` |
| Media | `ui-audio.js` (win), `ui-sound-mix.js`, `ui-mic.js`, `ui-camera.js`, `ui-pads.js`, `ui-remote.js`, `ui-deck.js` + `deck-*.js` |
| Multi / Web | `ui-multi.js`, `ui-meshmgr.js`, `ui-web.js`, `ui-drop.js`, `ui-fullkvm.js`, `ui-plugins.js`, `plugin-rows.js` |
| System | `ui-arrange.js`, `navlayout.js`, `ui-search.js`, `search-index.js`, `ui-tour.js`, `ui-about.js`, `ui-editions.js` |

## Feature docs

- `docs/protocol.md` — tdv1/tdv2, fx/fx2, session, quiet links
- `docs/flick.md` — Flick ways, thresholds, animations, settings
- `docs/drive.md` — Drive and shared folders engine
- `docs/rezume.md` — per-platform activity detection matrix
- `docs/full-kvm.md` — Professional service, secure desktop, editions
- `docs/phone-unlock.md` — Android unlock key exchange
- `docs/mesh.md`, `docs/mesh-graph.md`, `docs/multi-device.md` — mesh
- `docs/plugins.md`, `plugins/README.md` — plugin API and store
- `docs/local-api.md`, `docs/relay.md`, `docs/screen-mesh.md`, `docs/widgets.md`, `docs/capabilities.md`
- `docs/guide/` — user guide (getting started, FAQ, known limitations, privacy/security, troubleshooting)

## Native TwinDesk (`native/`)

See [[04 Migration/Native Architecture (To-Be)]] for the module layout. Generated catalog data lives in `native/src/catalog.rs`; keep it in sync with `vault_data/inventory.json` using `tools/sync_native_catalog.py`.
