---
type: "page"
id: "mount"
title: "Mount"
group: "Devices"
source: "upstream/windows/ui-mount.js#L7"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Mount (`mount`)

> **Group:** Devices · **Source:** `upstream/windows/ui-mount.js` line 7 · **Native status:** `partial`

## What it is

The phone’s storage as a drive in Explorer, through ADB: the cable (USB debugging) or wireless debugging.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Mount tab: the phone's storage as a drive in Explorer (phonedrive.js). Off, TwinDesk doesn't look
> for the phone or touch its files at all; on, only Mount does, and only while it's mounted.
> Port of mac/ui-mount.js.

## Registration facts

- shown for `['android']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Mount page: mirror a phone folder over ADB into a local folder (per-file pull that overwrites earlier copies, Sync mirror now) and map a drive letter to the copy with subst (Map drive letter / Unmap drive, live mapped badge parsed from subst output, C refused). While the drive is mapped a background worker re-syncs every 15 s, pulling only files that are missing locally or have a different size, and the page shows how many files were updated. A true filesystem driver mount of phone storage remains.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-mount.js` (16 unique). This is the closest static equivalent of walking the page.

- Mount
- The phone’s storage as a drive in Explorer, through ADB: the cable (USB debugging) or wireless debugging.
- Show
- Unmount
- Show the phone in Explorer
- Off
- Switch it on to mount the phone
- Wireless Debugging
- Phone Files
- Drive
- Mount works through ADB, and wireless debugging is off on the phone. Switch it on (Connection), or plug the phone in with USB debugging on. Phone Files works without it.
- Mounting…
- As a drive in This PC{drive}, {connection}.
- through the cable
- over wireless debugging
- Plug the phone in with USB debugging on, or connect it with wireless debugging, then Mount.

## IPC / bridge calls used

`phoneMount`, `phoneUnmount`, `setMount`

## Source

- `upstream/windows/ui-mount.js` (registration at line 7)

## Related

- [[02 UI/Pages/mount - Mount|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
