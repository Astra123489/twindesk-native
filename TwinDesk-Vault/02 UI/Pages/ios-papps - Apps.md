---
type: "page"
id: "ios-papps"
title: "Apps"
group: "Devices"
source: "upstream/shared/ui-apps-share.js#L96"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Apps (`ios-papps`)

> **Group:** Devices · **Source:** `upstream/shared/ui-apps-share.js` line 96 · **Native status:** `partial`

## What it is

Open this computer’s apps on the iPhone or iPad.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> This computer's apps on the phone (Mac, PC and Linux, both modes): the phone's Apps page lists them and
> opens each window there, as another computer does (mac/appsend.js, windows/pcapps.js, linux/pcapps.js).
> The same switch as the computers' Apps tab (the Mac's apps.offer, the PC's and Linux's pcApps.allow).
> UI.appsShare({ compact }) → { el, update(s) }: the switch, what's open there, which apps it can open
> (shared/apps-offer.js) and the picture. compact: the switch alone, the rest behind Options.
> Android: at the top of Phone apps (shared/ui-mirror.js). An iPhone's or iPad's own apps can't open
> here, so their Apps page is only this.

## Registration facts

- variant of `papps`
- shown for `['ios']`

## Native TwinDesk status

**Partial** — Native Share apps page: honest companion page — links to Start Apps, Phone Apps and TwinDesk iPhone and a clear note that opening this computer's apps on an iPhone/iPad, app selection and picture quality are not ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-apps-share.js` (22 unique). This is the closest static equivalent of walking the page.

- Share apps
- Options
- Open {me}’s apps on {name}
- Open there now
- Picture quality
- The same as Share screen’s
- Share screen
- Choose…
- Apps it can open
- Search apps
- Loading…
- Couldn’t list the apps
- No app matches
- Needs an Xorg session: Wayland doesn’t let apps show other apps’ windows
- On {name}, open Apps in TwinDesk
- {count} open on {name}
- None open
- {count} hidden, on every device
- All of them. Switch off the ones no device should see or open
- Done
- Apps
- Open this computer’s apps on the iPhone or iPad.

## IPC / bridge calls used

`ownApps`, `setApps`, `setPcApps`

## Source

- `upstream/shared/ui-apps-share.js` (registration at line 96)

## Related

- [[02 UI/Pages/ios-papps - Apps|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
