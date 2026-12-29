---
type: "page"
id: "connection"
title: "Connection"
group: "Start"
source: "upstream/windows/ui-overview.js#L8"
native_status: "partial"
tags: ["twindesk", "page", "start"]
---

# Connection (`connection`)

> **Group:** Start · **Source:** `upstream/windows/ui-overview.js` line 8 · **Native status:** `partial`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Connection page (was Overview): this PC's address and Connect by address, pairing a phone with a
> QR code, the computers and phones found nearby, the link itself (connect, take over, Wi-Fi
> Direct, a phone's hotspot), the phone's wireless debugging and what is paired. The start page
> until something is connected; then Overview (shared/ui-device-*.js) shows the device.

## Native TwinDesk status

**Partial** — TLS-encrypted LAN sessions (rustls, self-signed cert, client-side pinning on reconnect), UDP discovery, connect-by-address, 6-digit pairing and paired devices work between native TwinDesk instances. Android/iOS, Bluetooth, Wi-Fi Direct, hotspot, QR and Tailscale are not yet ported. Page labels (protocol notice, this-computer card, pairing card, connect-by-address, nearby and paired lists) translated into all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-overview.js` (86 unique). This is the closest static equivalent of walking the page.

- Connection
- You’re using {there}
- {There} is using {me}
- Disconnect
- Connect
- Cancel
- Location settings
- Connect with Wi-Fi Direct
- Connect with hotspot
- Hotspot name
- Password
- Hotspot password
- Join
- iPhone or iPad
- Connect an iPhone or iPad
- The TwinDesk app with a QR code, its notifications over Bluetooth, or both.
- Copy
- Address
- Connect by address
- Can’t look for computers on this network.
- Fix firewall
- Bluetooth with phones
- Bluetooth with computers
- Keep the connected device
- A phone or tablet that opens TwinDesk doesn’t take over from the device in use. Connect it from here, or disconnect first.
- Refresh
- Looking…
- Reconnecting…
- Biometric unlock
- Nearby
- Found nearby
- Paired
- Wireless debugging
- Settings
- Bluetooth
- Network: automatic
- {address} (not seen now)
- Network to {name}
- Paired ✓
- Connected
- {error} {hint}
- The firewall blocks TwinDesk here: Fix firewall above.
- Waiting for {name} to allow…
- Connecting…
- Can’t reach {name} at {address}. Is TwinDesk open there, on the same Wi-Fi?
- Taking over…
- The other computer
- Pairing…
- Not connected
- This {kind} looks different now. Forget it and pair again.
- Open TwinDesk on {name}.
- Pick a computer below, or connect by address.
- Take over
- Switch on {name}’s hotspot, then type its name and password here.
- Asking {name} for Wi-Fi…
- Starting Wi-Fi Direct for {name}…
- Joining {ssid}…
- On Wi-Fi with {name}
- Password (saved)
- Back to Bluetooth
- No network
- Looking for TwinDesk at {address}…
- {error}. Connect by address still works.
- The firewall blocks it. Connect by address may still work.
- Retry
- Pair
- Codes match
- {address} · wants to connect
- Check the code: {code} (the same on {name}?)
- From {address} here
- Looking for computers…
- Open TwinDesk on the other computer.
- Last seen {time}
- Waking…
- Wake
- Connected · {address}
- Waking {name}…
- {route} can’t be reached; trying its other networks.
- Online
- Switch
- Forget
- Nothing paired yet
- Pair with a computer in Found nearby.
- info
- {me}
- 192.168.1.20

## IPC / bridge calls used

`confirmCode`, `connectAddress`, `connectAgain`, `connectGuest`, `copyText`, `disconnect`, `disconnectPhone`, `fixFirewall`, `forget`, `forgetGuest`, `netCancel`, `netJoinHotspot`, `netLocation`, `netWifi`, `pair`, `qrPair`, `refreshFound`, `setNet`, `setRoute`, `unlocker`, `wakePeer`

## Source

- `upstream/windows/ui-overview.js` (registration at line 8)

## Related

- [[02 UI/Pages/connection - Connection|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
