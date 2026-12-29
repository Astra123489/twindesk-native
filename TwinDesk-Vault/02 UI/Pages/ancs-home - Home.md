---
type: "page"
id: "ancs-home"
title: "Home"
group: "Devices"
source: "upstream/shared/ui-ancs-home.js#L13"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Home (`ancs-home`)

> **Group:** Devices · **Source:** `upstream/shared/ui-ancs-home.js` line 13 · **Native status:** `partial`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> The iPhone's Home while only its Bluetooth is used (ANCS mode, Windows and Linux): its battery, how it's
> connected, what plays there, its last calls and messages; without the TwinDesk app ever paired, a card about it.
> Shown with nothing else connected, or with another device connected once the iPhone's tile is picked
> (UI.ancsMode, shared/ui-kinds.js).

## Registration facts

- variant of `home`

## Native TwinDesk status

**Partial** — Native iPhone home page: honest companion page — links to TwinDesk iPhone, Notifications and Calls plus a clear note that ANCS over Bluetooth (recent calls, latest messages, iPhone shortcuts) needs a paired iPhone and the iOS companion app.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-ancs-home.js` (25 unique). This is the closest static equivalent of walking the page.

- Calls
- Messages
- Shortcuts
- See all
- Recent calls
- Latest messages
- Incoming
- Outgoing
- Missed
- Declined
- Unknown number
- No calls yet
- No messages yet
- Connected, ANCS mode
- Link
- Bluetooth
- Open TwinDesk on the iPhone for the rest
- Install TwinDesk on the iPhone
- Files, clipboard, photos and its screen come through the app. It connects by itself when it’s opened.
- Calls, messages and notifications work without it. The app adds files, clipboard, photos and its screen.
- Install
- Connecting…
- Connect full
- TwinDesk is near on the iPhone
- Home

## IPC / bridge calls used

`ancsDo`, `connectPhone`

## Source

- `upstream/shared/ui-ancs-home.js` (registration at line 13)

## Related

- [[02 UI/Pages/ancs-home - Home|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
