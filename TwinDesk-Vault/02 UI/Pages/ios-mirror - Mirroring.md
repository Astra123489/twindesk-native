---
type: "page"
id: "ios-mirror"
title: "Mirroring"
group: "Devices"
source: "upstream/shared/ui-ios-screen.js#L17"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Mirroring (`ios-mirror`)

> **Group:** Devices · **Source:** `upstream/shared/ui-ios-screen.js` line 17 · **Native status:** `partial`

## What it is

Its screen in a window here, shared from the iPhone or iPad itself.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Mirroring of an iPhone or iPad (Mac, PC and Linux), in Mirroring's place while one is connected.
> iOS lets no app give its screen or take input, so the iPhone shares it itself: Show asks it
> (phone.mirror.want), Start Broadcast there starts its Share Screen (a broadcast extension), and
> the picture opens here in a window (shared/nativescreen.js; the Mac takes it over the USB cable
> when one is plugged in), at the picture quality picked here. Its sound comes here over AirPlay
> (AirPlay & SMB). What's open here, with Close. An Android phone's: shared/ui-mirror.js.

## Registration facts

- variant of `mirror`
- shown for `['ios']`

## Native TwinDesk status

**Partial** — Native iPhone mirroring page: honest companion page — links to Mirroring (Android over ADB), Remote and TwinDesk iPhone; mirroring the iPhone/iPad screen here, picture quality presets and sound are not ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-ios-screen.js` (21 unique). This is the closest static equivalent of walking the page.

- this Mac
- this computer
- this PC
- Mirroring
- Its screen in a window here, shared from the iPhone or iPad itself.
- Show screen
- Phone screen
- Open on {computer}
- Data saver · 4 Mb/s
- Balanced · 8 Mb/s
- Sharp · 16 Mb/s
- Sharpest · 24 Mb/s
- Picture quality
- Sound
- AirPlay & SMB
- the phone
- Screens need Wi-Fi: {phone} is connected through Bluetooth
- Asks {phone} to share its screen: Start Broadcast there, or Screen Mirroring to {computer} (its AirPlay receiver is turned on for it).
- Its sound plays here over AirPlay: Control Center on {phone}, Screen Mirroring or the AirPlay button, then {computer}.
- Mirror
- Close

## IPC / bridge calls used

`phoneCloseView`, `phoneScreen`, `setPhone`

## Source

- `upstream/shared/ui-ios-screen.js` (registration at line 17)

## Related

- [[02 UI/Pages/ios-mirror - Mirroring|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
