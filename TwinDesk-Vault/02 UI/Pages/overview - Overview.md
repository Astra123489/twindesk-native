---
type: "page"
id: "overview"
title: "Overview"
group: "Devices"
source: "upstream/shared/ui-device-pc.js#L17"
native_status: "working"
tags: ["twindesk", "page", "devices"]
---

# Overview (`overview`)

> **Group:** Devices · **Source:** `upstream/shared/ui-device-pc.js` line 17 · **Native status:** `working`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Overview of another computer (Mac, PC and Linux), shown once one is connected; its tile at the
> top of the sidebar opens it too. Before that, Connection is the start.
> Both computers and the link; Mesh manager (its power actions and Unlock, while this one manages it); Unlock (Biometric unlock, while it's locked), Ring, Lock, Sleep, Wi-Fi Direct and Disconnect; Quick actions as
> tiles, customized in place (D.tiles); its Bluetooth, Do
> not disturb and volume; what plays there; ReZume's offer; then what each feature that's on has
> (shared/ui-device-parts.js). The switches themselves are on each feature's page.
> A phone's Overview: shared/ui-device-android.js, an iPhone's or iPad's: shared/ui-device-ios.js.

## Registration facts

- shown for `['computer']`

## Native TwinDesk status

**Working** — Native Overview page: this computer card (name, ip:port, profile), desk counters (paired, nearby, clipboard items, notifications, transfers, activity events), connected computers with live uptime, routed channel badges (files, terminal, input, Drive) and Disconnect, quick jumps to Files, Drop, Screen, Activity, Connection and Devices, and the six newest activity events with an Open Activity button. Page labels in all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-device-pc.js` (26 unique). This is the closest static equivalent of walking the page.

- Lock
- Sleep
- Unlock
- Disconnect
- Quick actions
- Bluetooth
- Do not disturb
- Volume
- Controls
- Nothing is connected. Connect a phone or computer on the Connection page.
- Windows PC
- Linux computer
- Connected
- {value} ms
- System
- Address
- Link
- Stop ringing
- Ring
- Find {phone}
- On
- Off
- Send files
- To {phone}
- info
- Overview

## IPC / bridge calls used

`chooseSendFiles`, `disconnect`, `unlocker`

## Source

- `upstream/shared/ui-device-pc.js` (registration at line 17)

## Related

- [[02 UI/Pages/overview - Overview|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
