---
type: "page"
id: "ios-overview"
title: "Overview"
group: "Devices"
source: "upstream/shared/ui-device-ios.js#L18"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Overview (`ios-overview`)

> **Group:** Devices · **Source:** `upstream/shared/ui-device-ios.js` line 18 · **Native status:** `partial`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Overview of an iPhone or iPad (Mac, PC and Linux), in Overview's place while one is connected;
> its tile at the top of the sidebar opens it too.
> Its picture, battery and link (Wi-Fi, Bluetooth or the USB cable); Show screen (it asks the
> iPhone to share it: Start Broadcast there), Ring (find it), Disconnect; its storage and link;
> Shortcuts (Show screen, Ring, Send files, every page in the sidebar) as tiles, customized in
> place (D.tiles); what plays there; ReZume's offer; the latest notifications (a one-time code gets Copy), the
> clipboard and Send files (shared/ui-device-parts.js).
> iOS lets no app give its quick settings, its apps, Wi-Fi Direct or a hotspot, so they aren't here.

## Registration facts

- variant of `overview`
- shown for `['ios']`

## Native TwinDesk status

**Partial** — Native iPhone overview page: QR code + copy/open URL to join an iPhone or iPad through TwinDesk Web, links to TwinDesk iPhone, Remote and TwinDesk Web; storage/battery/network readouts, latency, disconnect and the iOS companion app are not ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-device-ios.js` (20 unique). This is the closest static equivalent of walking the page.

- Show screen
- Disconnect
- Shortcuts
- Nothing is connected. Connect a phone or computer on the Connection page.
- Connected
- {value} ms
- Screens need Wi-Fi: {phone} is connected through Bluetooth
- Storage
- {used} of {total} GB
- Network
- Link
- Needs Wi-Fi or the cable
- Asks {phone} to share it
- Stop ringing
- Ring
- Find {phone}
- Send files
- To {phone}
- info
- Overview

## IPC / bridge calls used

`chooseSendFiles`, `disconnect`, `disconnectPhone`, `phoneScreen`

## Source

- `upstream/shared/ui-device-ios.js` (registration at line 18)

## Related

- [[02 UI/Pages/ios-overview - Overview|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
