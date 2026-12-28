---
type: "page"
id: "about"
title: "About"
group: "System"
source: "upstream/windows/ui-about.js#L6"
native_status: "working"
tags: ["twindesk", "page", "system"]
---

# About (`about`)

> **Group:** System · **Source:** `upstream/windows/ui-about.js` line 6 · **Native status:** `working`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> About tab (same cards on all three apps): the app icon and version, update checks, the
> maker, this computer, the app's build and the licence. Facts come from shared/about.js.

## Native TwinDesk status

**Working** — Native version, license, upstream commit, live RAM comparison and links.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-about.js` (51 unique). This is the closest static equivalent of walking the page.

- About
- TwinDesk icon
- All your computers and phones as one desk
- by inukaasith
- Check now
- What’s New
- Don’t skip
- Download
- Check for updates automatically
- Install updates automatically
- Install automatically
- Downloads a new version and installs it while this computer is idle. Settings and permissions stay
- Check automatically
- Looks for new releases on GitHub every few hours
- This computer
- This app
- Thanks
- Updates
- Made by
- Portfolio
- Source code
- All releases
- Downloads for macOS, Windows and Linux
- Releases
- Log files
- What TwinDesk did and any crash, to attach to a bug report
- Open log folder
- Licence
- GNU General Public License v3
- Free and open source. Copyright © 2026 inukaasith
- Read
- Version {version}
- · {count} cores
- Version {version}. Updates come from the Microsoft Store
- Checking…
- Up to date
- Couldn’t check: {error}
- You have {version}. {action}
- Download {file}
- Opens the release page
- Version {version}. No releases published yet
- Version {version}{checked}
- · checked {time}
- Downloading… {percent}%
- Installing…
- Install now
- Couldn’t update: {error}
- You have {version}. Updates in place: no reinstall, your settings and permissions stay
- TwinDesk
- Inuka Asith
- Crafted with ☕ and ❤️ in Sri Lanka 🇱🇰

## IPC / bridge calls used

`checkUpdates`, `openLink`, `openUpdate`, `setUpdates`, `unskipUpdate`

## Source

- `upstream/windows/ui-about.js` (registration at line 6)

## Related

- [[02 UI/Pages/about - About|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
