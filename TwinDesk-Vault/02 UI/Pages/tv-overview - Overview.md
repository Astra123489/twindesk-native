---
type: "page"
id: "tv-overview"
title: "Overview"
group: "Devices"
source: "upstream/shared/ui-device-tv.js#L12"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Overview (`tv-overview`)

> **Group:** Devices · **Source:** `upstream/shared/ui-device-tv.js` line 12 · **Native status:** `partial`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Overview of a TwinDesk TV (android-tv/), Mac, PC and Linux, in Overview's place while one is connected.
> A TV takes only this computer's screen and sound, files both ways and the cursor and keyboard
> (shared/ui-kinds.js TV_PAGES): its picture, link, Share screen, Send files, Disconnect, and those
> pages as tiles.

## Registration facts

- variant of `overview`
- shown for `['tv']`

## Native TwinDesk status

**Partial** — Native TV overview page: QR code + copy/open URL to open TwinDesk Web on a TV browser, links to TwinDesk Web, File Sharing and Drop; screen sharing to the TV, sending files to Downloads › TwinDesk, latency and disconnect are not ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-device-tv.js` (12 unique). This is the closest static equivalent of walking the page.

- Share screen
- Send files
- Disconnect
- Drop files here
- They go to Downloads › TwinDesk on the TV.
- Choose…
- Shortcuts
- Connected
- {value} ms
- Screen
- Link
- Overview

## IPC / bridge calls used

`chooseSendFiles`, `disconnect`, `disconnectPhone`, `pathsOf`, `sendFiles`

## Source

- `upstream/shared/ui-device-tv.js` (registration at line 12)

## Related

- [[02 UI/Pages/tv-overview - Overview|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
