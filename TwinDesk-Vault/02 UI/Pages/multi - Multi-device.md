---
type: "page"
id: "multi"
title: "Multi-device"
group: "Multi-device"
source: "upstream/windows/ui-multi.js#L6"
native_status: "partial"
tags: ["twindesk", "page", "multi-device"]
---

# Multi-device (`multi`)

> **Group:** Multi-device · **Source:** `upstream/windows/ui-multi.js` line 6 · **Native status:** `partial`

## What it is

Several computers and phones connected at once

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Multi-device tab, one-to-one app: what it is and the button that turns it on (multi.js). TwinDesk
> restarts into mesh/main.js, whose own page (mesh/ui-multi.js) has the settings for several devices.

## Native TwinDesk status

**Partial** — Native Mesh page: multi-device topology overview (this computer, active peer, paired/nearby counts) with multiple simultaneous TLS sessions (Mesh-lite), broadcast clipboard/images/Drop/screen frames/ReZume, per-peer Disconnect, a per-channel routing table (files, remote terminal, remote input, Drive; Auto/global/primary fallback) an opt-in shared pointer map (cursor positions broadcast over the mesh with a live map) and experimental pointer edge handoff (push against the left/right edge to send the remote pointer to the opposite side), plus the full Mesh feature catalogue. Page labels in all 18 languages. Mesh managers and drag-and-drop handoff are not yet ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-multi.js` (9 unique). This is the closest static equivalent of walking the page.

- Multi-device
- Several computers and phones connected at once
- Turn on
- Restarting…
- Mesh mode
- Use several devices at once
- Computers and phones connected at the same time: one clipboard and one set of notifications for all, each screen edge leading to another device, a phone and a computer together
- TwinDesk restarts when you turn it on or off.
- info

## IPC / bridge calls used

`setMulti`

## Source

- `upstream/windows/ui-multi.js` (registration at line 6)

## Related

- [[02 UI/Pages/multi - Multi-device|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
