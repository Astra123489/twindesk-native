---
type: "page"
id: "debug"
title: "Debug"
group: "System"
source: "upstream/shared/ui-debug.js#L13"
native_status: "partial"
tags: ["twindesk", "page", "system"]
---

# Debug (`debug`)

> **Group:** System · **Source:** `upstream/shared/ui-debug.js` line 13 · **Native status:** `partial`

## What it is

Status, logs, screenshots and diagnostics of any device

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Debug tab (Multi-device; Windows, Linux and the Mac): any device of the mesh from this one (docs/debug.md).
> This computer: which devices may debug it, Allow any command, its own verbose log. Devices: every
> device of the mesh (direct or through another), whether it lets us in, and for the one picked its live
> status, verbose log, logs (whole, the end, a search), a screenshot, the diagnostics, a command, a
> restart. Activity: what was asked, both ways. The work is shared/meshdebug.js, through api.debugAsk.
> 
> Asks only while this page is on screen: hello of each device every HELLO_MS, the picked device's status
> every STATUS_MS (BLE_STATUS_MS through Bluetooth). A device that doesn't answer (an older app, a phone)
> is asked again only after a while (meshdebug.js).

## Native TwinDesk status

**Partial** — Native Diagnostics page: version, ports, data paths, live memory, recent events and one-click copy of a diagnostics report; page labels (toolbar, System / Network / Live memory / Recent events cards, state words) translated into all 18 languages. Remote device logs/screenshots remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-debug.js` (74 unique). This is the closest static equivalent of walking the page.

- Debug
- Status, logs, screenshots and diagnostics of any device
- This computer
- That device doesn’t let this computer debug it (its Debug tab)
- No answer: an older TwinDesk, or a phone
- Not reachable from here now
- Connected through Bluetooth: too slow for this
- Allow any command is off on that device
- It took too long
- It didn’t work
- Allow any command
- Off
- 15 min
- 1 h
- 2 h
- Verbose log here
- Open log folder
- Let these devices debug this computer
- They can read its status and logs, take screenshots and run the diagnostics. Off for every device until you turn it on
- Logs
- What Debug fetches from a device is kept beside its logs, under peers
- {names} debugged this computer in the last 2 minutes
- Through {names}
- No other computer is paired yet
- On for {count} more min. A device you let in can run any command here, as you
- Off: the devices you let in run the fixed diagnostics only. On, it turns itself off after an hour
- Everything
- {tags}, for {count} more min
- More detail in this computer’s log for a while: links that go silent, the input lane, quiet links, messages
- Devices
- Phone: not yet
- Asking…
- Doesn’t let this computer in
- Lets this computer in
- through {names}
- connected
- not connected
- Close
- Keep it up to date
- Status
- Now
- On: {tags}
- Verbose log
- Find
- Show file
- {count} lines with “{text}”
- Whole
- Last 1 MB
- Take
- Taking…
- display {n} of {count}
- Screenshot
- {count} h
- Run
- Running…
- (nothing)
- Diagnostics
- A command, run there as that person
- Command
- Click again to restart
- Restarting…
- Restart TwinDesk
- Restart
- Full KVM service
- Full KVM machine node
- As of {time}
- Activity
- here
- refused
- Nothing asked yet
- Back
- warn
- info
- TwinDesk.log

## IPC / bridge calls used

`debugAsk`, `debugShow`, `openLink`, `setDebug`

## Source

- `upstream/shared/ui-debug.js` (registration at line 13)

## Related

- [[02 UI/Pages/debug - Debug|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
