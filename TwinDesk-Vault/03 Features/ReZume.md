---
type: feature
tags: ["twindesk", "feature", "rezume"]
---

# ReZume

**Pick up right where you left off on your other device.** A button is already waiting when you sit down at the other computer: continue the browser tab, video, document or phone app that was in front on the first device.

## What goes

| From | What | How it is read | Opens on the other side |
|---|---|---|---|
| Windows | Browser tab | Address bar via UI Automation (`frontActivity`), else browser session files | Default browser, or the matching phone app |
| Windows | Document | Windows Recent list matched to window title, app command line, PotPlayer/VLC playlists, files next to Recent's newest | File is transferred (`file.offer` drop `rezume`) and opened |
| macOS | Browser tab | Safari/Chromium via Apple Events, Firefox session file | As above |
| macOS | Document | Front window's `AXDocument`, Spotlight fallback for players | As above |
| Linux | Browser tab | Address bar via AT-SPI, else Firefox session / Chromium history | As above |
| Linux | Document | `recently-used.xbel` / KDE RecentDocuments, VLC list | As above |
| Phone | Browser tab / app | Accessibility view id / foreground app (or wireless debugging) | Browser or phone app window |
| Computer | App window | App in front when it has no web page/document (off by default) | Its windows streamed one by one |

- Local files (`file://`, PDF in browser) are offered as documents, never links; only `http`/`https` URLs are opened.
- **Off until turned on** (ReZume tab on computers, ReZume page on phones); nothing is read and no permission is asked before that. One switch per pair (`pair.sync`, key `rezume`).
- In a mesh, ReZume works with one chosen device at a time (`ReZume with`); picks are mutual between computers.
- Modules: `shared/ui-rezume.js`, `shared/docfind.js`, `shared/rezume-solo.js`, `windows/activity.js`, `docs/rezume.md`.

## Pages and modules

- [[02 UI/Pages/rezume - ReZume]]
- Source: `shared/ui-rezume.js`, `windows/activity.js`, `docs/rezume.md`.

## Native TwinDesk v0.1 status

**Planned.** Needs foreground-window/UI Automation readers and a file-offer flow; phase 4 of [[04 Migration/Migration Roadmap]]. The vault keeps the full detection matrix above so each platform reader can be ported and tested one at a time.
