---
type: "page"
id: "home"
title: "Home"
group: "Start"
source: "upstream/shared/ui-home.js#L338"
native_status: "partial"
tags: ["twindesk", "page", "start"]
---

# Home (`home`)

> **Group:** Start · **Source:** `upstream/shared/ui-home.js` line 338 · **Native status:** `partial`

## What it is

Pick a device nearby, or pair a new one.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Home (Mac, Windows, Linux; one-to-one and Multi-device): the first page with nothing connected. A short,
> calm page of cards, a deck (shared/ui-carddeck.js) to arrange like the Deck's tiles: Customize Home (the
> link at the bottom, or Cmd/Ctrl+E) moves and resizes cards, Add card brings in more:
> Connect: This computer (its desktop picture, its name; where it can be found, which opens General ›
> Network and Bluetooth), Nearby devices, Paired devices, New devices, Pair a phone, TwinDesk Web devices;
> TwinDesk: Explore, Share without connecting, Get started, and the switches of TwinDesk Web,
> Multi-device and AirPlay & SMB;
> Settings: any card of General, TwinDesk Web, AirPlay & SMB or Multi-device, each with the settings
> picked for it, in the order picked (its … menu, Edit settings).
> Forget, addresses and the rest stay on Connection. With a device connected, Home is that device's own
> page (its Overview, titled Home), a deck too, with any page's settings to add. General › Startup › Open
> TwinDesk to: Home or Connection; the Home module off (General › Modules): no Home, TwinDesk opens to
> Connection.

## Heading

Connect a device to get started

## Native TwinDesk status

**Partial** — Native dashboard with a customizable card deck (reorder, hide/show; Ctrl+E), quick actions and live memory. Upstream add/resize cards and arbitrary embedded settings cards are not yet ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-home.js` (64 unique). This is the closest static equivalent of walking the page.

- This computer
- Home
- Connection
- Open TwinDesk to
- While nothing is connected
- Connect to a paired phone when it’s nearby
- On the same network, with a current TwinDesk on the phone. A phone you disconnect stays disconnected.
- Turn on Bluetooth on both devices and keep them close to each other.
- Turn on “{phones}” or “{computers}” above. On another computer, turn it on there too.
- Bluetooth with phones
- Bluetooth with computers
- Open TwinDesk on both and allow Bluetooth if it asks. On Android, that is Nearby devices.
- Choose the other device under “{nearby}” on Home. Don’t pair it in the system’s Bluetooth settings.
- Nearby devices
- Check that both show the same 6-digit code, and confirm. From then on they connect by themselves.
- It isn’t there? Update TwinDesk on both devices, then open it again.
- Show
- Bluetooth setup guide
- Hide
- Connect without a network, step by step
- Connecting…
- Nearby, not connected
- Away, last seen {when}
- Connect
- Wake
- Not now
- 1 send waiting
- {n} sends waiting
- Clipboard history
- Activity
- Discoverable
- On any network nearby
- On this network
- Phones on any network nearby
- Computers on any network nearby
- No network
- All devices
- Paired devices
- New devices
- Computers nearby, not paired yet
- Pair a phone
- Scan with the TwinDesk app or the iPhone camera
- TwinDesk Web is off
- Open
- No browsers connected
- TwinDesk Web devices
- Manage TwinDesk Web
- Explore TwinDesk
- What each device can do
- Share without connecting
- Share by QR code
- File Shelf
- TwinDesk Web
- Get started
- Show me around
- Set up TwinDesk
- Turned on
- Open {page}
- Nearby. Connect it, or pick another device.
- Away. It reconnects when it’s back, or pick another device.
- Connect a device to get started
- Pick a device nearby, or pair a new one.
- Pair
- Customize Home

## IPC / bridge calls used

`pair`, `pairWith`, `qrPair`, `qrShare`, `setNet`, `showFileShelf`, `wakePeer`, `wallpaper`

## Source

- `upstream/shared/ui-home.js` (registration at line 338)

## Related

- [[02 UI/Pages/home - Home|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
