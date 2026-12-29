---
type: "page"
id: "remote"
title: "Remote"
group: "Devices"
source: "upstream/shared/ui-remote.js#L15"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Remote (`remote`)

> **Group:** Devices · **Source:** `upstream/shared/ui-remote.js` line 15 · **Native status:** `partial`

## What it is

Use the phone as this computer’s touchpad, keyboard or gamepad.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Remote tab (Mac, PC and Linux; with a phone): the phone's Remote page — a touchpad and keyboard,
> or a gamepad whose buttons press keys — moves this computer's pointer, clicks, scrolls and types
> (shared/phone-remote.js). Its switch at the top lets it, on until turned off; it's taken only
> while this computer's own mouse is at home (not on the phone or another computer: Cursor).
> Real gamepad: the gamepad page as a real controller here (an Xbox 360 controller on Windows, a
> uinput gamepad on Linux), its driver installed the first time it's turned on; the Mac says why
> it can't and points to the phone's As a Bluetooth gamepad.

## Registration facts

- shown for `['android', 'ios']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Remote page: scan a QR code (or copy/open the URL) to open TwinDesk Web on a phone and use its Touchpad + Remote control section as this computer's touchpad and keyboard — slide/tap/drag/right-click, on-screen keys, typed text and click-to-left-click on the live screen snapshot, with the remote-control permission hint and TwinDesk Web on/off state. The TwinDesk phone app remote, gamepad emulation (Xbox 360 / DualShock 4) and a dedicated phone-side remote page remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-remote.js` (24 unique). This is the closest static equivalent of walking the page.

- Remote
- Use the phone as this computer’s touchpad, keyboard or gamepad.
- Now
- On {name}
- Open TwinDesk › Remote there, then Touchpad and keyboard or Gamepad. Its speed, tap to click and the gamepad’s keys are set there
- Phone as a remote
- What the phone can be
- Real gamepad
- Xbox 360 controller
- PlayStation (DualShock 4)
- Controller
- For games that take only a PlayStation controller. Nintendo controllers can’t be made here
- Gamepad
- Not on this computer
- Off: the gamepad page’s sticks and buttons press keys (WASD, the mouse), as set on {name}
- On: {name}’s gamepad page is a game controller here ({controller})
- On: {name}’s gamepad page is a game controller here
- On: ready when {name} is connected
- Off: {name}’s Remote page can’t move or type here
- In use: {name} is moving the pointer or typing here
- {name}’s Remote page is open and ready
- Ready: open the Remote page on {name}
- warn
- info

## IPC / bridge calls used

`setRemote`

## Source

- `upstream/shared/ui-remote.js` (registration at line 15)

## Related

- [[02 UI/Pages/remote - Remote|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
