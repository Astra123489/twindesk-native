---
type: "page"
id: "clipboard"
title: "Clipboard"
group: "Share"
source: "upstream/windows/ui-clipboard.js#L6"
native_status: "partial"
tags: ["twindesk", "page", "share"]
---

# Clipboard (`clipboard`)

> **Group:** Share · **Source:** `upstream/windows/ui-clipboard.js` line 6 · **Native status:** `partial`

## What it is

Copy on one computer, paste on the other.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Clipboard tab: accept (Mac → PC) and send (PC → Mac) as two direction cards, then
> timing, privacy and the Recent list for both.

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Live text and PNG image capture/sync, history with pin/copy/delete/clear, max text size and excluded-app filter. Up to 5 recent images (PNG ≤ 2 MB each) are stored replayable; larger images are live-only. Clipboard text, Drop messages, notifications and ReZume offers are encrypted at rest with Windows DPAPI (toggle on the Clipboard page, `--set-encryption on|off` CLI). Per-app queueing and queue-while-away remain. Page labels (history toolbar, search, item badges, settings card) translated into all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-clipboard.js` (51 unique). This is the closest static equivalent of walking the page.

- Clipboard
- Copy on one computer, paste on the other.
- Instantly
- When you switch
- Sync
- Skip passwords
- Pictures
- Largest text
- Off
- 10 items
- 20 items
- 50 items
- 100 items
- Copy on {name}, paste on {me}
- Copy on {me}, paste on {name}
- Queue copies while away
- Put the latest on the clipboard
- When queued copies arrive here, the newest one is pasted next
- While away
- Pause Recent
- Copies still go across, they aren’t listed meanwhile
- Move a copied item to the top
- Off: the same copy again stays where it was. Pinned items always stay
- Leave out these apps
- What you copy in them isn’t sent or listed. Program names, separated by commas
- Recent items
- Never saved to disk
- Share this device’s clipboard
- Receive the other devices’ clipboard
- Share the clipboard with
- Receive the clipboard from
- Privacy
- From password managers
- Kept encrypted, as History says
- As soon as you copy
- When you move to the other computer
- Pictures and screenshots you copy, up to 10 MB, both ways
- Turn on Pictures on {device} too (TwinDesk 2.3 or later there)
- Pictures and screenshots you copy, up to 10 MB, both ways. Not over Bluetooth
- Longer text isn’t sent. Pictures: up to 10 MB
- Longer text isn’t sent
- Copies made while {name} is away aren’t kept
- {count} waiting for {name}: they go in its Recent, not on its clipboard
- Copies made while {name} is away go in its Recent when it’s back, not on its clipboard
- Turned off on {device}
- Last item not sent: {reason}.
- info
- 16 KB
- 64 KB
- 256 KB
- keepass.exe, bitwarden.exe

## IPC / bridge calls used

`setClipboard`, `setConsent`

## Source

- `upstream/windows/ui-clipboard.js` (registration at line 6)

## Related

- [[02 UI/Pages/clipboard - Clipboard|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
