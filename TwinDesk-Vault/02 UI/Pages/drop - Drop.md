---
type: "page"
id: "drop"
title: "Drop"
group: "Devices"
source: "upstream/shared/ui-drop.js#L36"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Drop (`drop`)

> **Group:** Devices · **Source:** `upstream/shared/ui-drop.js` line 36 · **Native status:** `partial`

## What it is

One conversation with all your devices: messages, links, pictures and files.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Drop (shared/drop.js, shared/drop-host.js): one conversation with every TwinDesk device, on Mac, Windows
> and Linux, one-to-one and Multi-device. The composer sends to everyone or to one device; files and
> pictures (up to 5 MB) go with the message. state.drop = {on, unread, rev}; the room itself comes from
> api.drop({do: 'view'}) when rev changes, so state pushes stay small.

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Text chat with connected native peers, persisted history, search, copy last/all/mine/received/summary/peer, export and clear; page labels (buttons, search, empty states, composer) translated into all 18 languages. Phone/web Drop targets are not yet ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-drop.js` (33 unique). This is the closest static equivalent of walking the page.

- Drop
- One conversation with all your devices: messages, links, pictures and files.
- Everyone
- Send to
- Devices
- To
- No messages yet. What you send here reaches every device, or the one you pick.
- Message
- Drop is off.
- Too large for Drop (5 MB at most): {names}. Send it from File Sharing instead.
- Couldn’t read {names}.
- Drop is off on {name}
- Attach files
- Send
- Done
- Clear All
- Removes every message from this computer only. The other devices keep theirs.
- To {name}
- one device
- {name}, only to you
- Open
- Save to Downloads
- Show in folder
- Copy
- Delete for me
- Delete for everyone
- Blocked: its messages aren’t shown here
- Connected
- Not connected
- Unblock
- Block
- No other devices yet
- Phones and computers connected to this one join the conversation.

## IPC / bridge calls used

None captured statically (page is driven by shared UI modules or direct DOM state).

## Source

- `upstream/shared/ui-drop.js` (registration at line 36)

## Related

- [[02 UI/Pages/drop - Drop|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
