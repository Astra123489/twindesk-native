---
type: "page"
id: "apps"
title: "Apps"
group: "Screen & Input"
source: "upstream/windows/ui-apps.js#L8"
native_status: "partial"
tags: ["twindesk", "page", "screen-input"]
---

# Apps (`apps`)

> **Group:** Screen & Input · **Source:** `upstream/windows/ui-apps.js` line 8 · **Native status:** `partial`

## What it is

Use apps from the other computer in their own windows.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Apps tab. Mac → PC: the Mac's apps with their icons; click one and it opens on the Mac,
> its windows appearing here as their own windows with their own taskbar buttons. PC → Mac (phase
> 13): the Mac opens this PC's apps; each of their windows is streamed on its own to a Mac window.
> Between two PCs the same both ways (peerapps.js here, pcapps.js there); no Pin to Start.

## Registration facts

- shown for `['computer']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Start Apps page: lists Start menu shortcuts from the all-users and per-user Start Menu Programs folders (recursive .lnk scan with uninstall/readme noise filtered, deduplicated by name), live search, count badge, Refresh, Open (launches through the shell) and Show in folder. Apps from the other computer in their own windows, app sharing and Start/taskbar pinning remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-apps.js` (42 unique). This is the closest static equivalent of walking the page.

- {app} is in Start › TwinDesk Apps. Right-click it there to pin it to Start or the taskbar.
- Couldn’t add {app} to Start: {error}
- Couldn’t open {detail}
- Couldn’t list this PC’s apps: {error}
- Refresh
- Search apps
- Show apps from {name}
- Share my apps with {name}
- Right Ctrl
- Left Ctrl
- Right Alt
- Left Alt
- Right Shift
- Left Shift
- Right Windows key
- Left Windows key
- Move windows
- Key to hold
- Hold it, then click anywhere in a window and drag
- Move windows to {name}
- Mac apps
- Search
- Open now
- Needs an Xorg session: Wayland doesn’t let apps move other apps’ windows
- Switch on Move windows on {name} too
- {device}’s apps
- {count} open here
- {count} open on {name}
- Waiting for {name}
- Turned off on {name}
- Connecting…
- None open
- Open {app} on {device}
- Pin to Start
- Pin {app} to Start
- Loading…
- No app matches
- No apps yet
- Click Refresh to ask {name} for its apps.
- warn
- Apps
- Use apps from the other computer in their own windows.

## IPC / bridge calls used

`launchApp`, `listApps`, `pinApp`, `setMacApps`, `setPcApps`

## Source

- `upstream/windows/ui-apps.js` (registration at line 8)

## Related

- [[02 UI/Pages/apps - Apps|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
