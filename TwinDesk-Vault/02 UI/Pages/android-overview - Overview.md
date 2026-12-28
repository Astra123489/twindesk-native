---
type: "page"
id: "android-overview"
title: "Overview"
group: "Devices"
source: "upstream/shared/ui-device-android.js#L38"
native_status: "planned"
tags: ["twindesk", "page", "devices"]
---

# Overview (`android-overview`)

> **Group:** Devices · **Source:** `upstream/shared/ui-device-android.js` line 38 · **Native status:** `planned`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Overview of an Android phone (Mac, PC and Linux), in Overview's place while one is connected; its
> tile at the top of the sidebar opens it too.
> Its picture, battery and link; Show screen, Ring, Lock, Wi-Fi Direct, hotspot, Disconnect; its
> storage, network, control (wireless debugging or Accessibility) and signal; Shortcuts (its
> screen, Ring, Lock, Send files, every page in the sidebar) as tiles; what plays there;
> its quick settings as tiles too (both customized in place: D.tiles) (Wi-Fi, Bluetooth, data, hotspot, torch, Do not disturb, rotation, battery
> saver), its volume and ringer; ReZume's offer; the latest notifications (a one-time code gets
> Copy), the clipboard, its most used apps and Send files (shared/ui-device-parts.js).

## Registration facts

- variant of `overview`
- shown for `['android']`

## Native TwinDesk status

**Planned** — Not yet ported to the native app. Behaviour and UI are fully catalogued here for the migration.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-device-android.js` (48 unique). This is the closest static equivalent of walking the page.

- Wi-Fi
- Bluetooth
- Mobile data
- Hotspot
- Torch
- Do not disturb
- Auto-rotate
- Auto-brightness
- Battery saver
- Ring
- Vibrate
- Silent
- Show screen
- Lock
- Use hotspot
- Disconnect
- Shortcuts
- Media volume
- Ring volume
- Notification volume
- Alarm volume
- Other volumes
- Quick actions
- Nothing is connected. Connect a phone or computer on the Connection page.
- Connected
- {value} ms
- Needs wireless debugging (Connection)
- Accessibility
- ADB · ready
- ADB · connecting
- ADB · not paired
- ADB · off
- Not set up
- Storage
- {used} of {total} GB
- Network
- Control
- Signal
- Link
- Stop ringing
- Find {phone}
- Send files
- To {phone}
- On
- Off
- Opens the setting on the phone
- info
- Overview

## IPC / bridge calls used

`chooseSendFiles`, `disconnect`, `disconnectPhone`, `netWifi`, `phoneScreen`

## Source

- `upstream/shared/ui-device-android.js` (registration at line 38)

## Related

- [[02 UI/Pages/android-overview - Overview|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
