---
type: "page"
id: "mac-pc"
title: "Receive screen"
group: "Screen & Input"
source: "upstream/windows/ui-receive.js#L8"
native_status: "partial"
tags: ["twindesk", "page", "screen-input"]
---

# Receive screen (`mac-pc`)

> **Group:** Screen & Input · **Source:** `upstream/windows/ui-receive.js` line 8 · **Native status:** `partial`

## What it is

See the other computer’s screen in a window here.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Display › Mac → PC: the Mac's screen in the Monitor 2 window; this PC owns the window, the screen
> sound volume and F11/F9. When the other computer lets us (its screen.state `remote`),
> Open and the switch start/stop its sharing there and Extend | Mirror switches it (screen.ctl).
> No "Open automatically" — the other computer sends nothing until Open here.

## Heading

{Name}’s screen on {me}

## Registration facts

- shown for `['computer']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Screen page shows the remote computer's preview frames (PNG over TLS, ~1 fps), captures this computer locally (GDI), and supports opt-in remote mouse clicks/drag/wheel/text injection, hover pointer moves and key combos (Enter, Esc, Tab, arrows, Ctrl+A/C/V, Alt+Tab, F-keys). An H.264 stream (OpenH264 decoder, up to 10 fps, H.264/PNG badge in the remote viewer) is in; H.265, virtual display and in-app phone mirroring are not yet ported. Page labels (capture card, remote screen card, controls, catalogue) translated into all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-receive.js` (32 unique). This is the closest static equivalent of walking the page.

- Open
- Screen window
- Off
- Mirror
- Extend
- Mode
- {Name} shares
- Play sound
- Frame generation
- Fills in late or dropped frames, and adds in-between frames when this screen is faster than the stream
- Sound
- Full screen
- Show
- Waiting for {device}
- Showing {screen}
- Sharing on {device}. Open to watch.
- Open starts sharing on {device}
- Turn on sharing on {device}
- Connect to choose from here
- Update TwinDesk on the other computer to choose from here
- The other computer doesn’t allow choosing from here
- An extra screen for it, shown here
- Its main screen, shown here
- Pick Mirror or Extend, or just press Open
- Not connected
- Paused, nobody watching
- Live
- Live, view only
- {mbps} Mbps received
- Receive screen
- {Name}’s screen on {me}
- See the other computer’s screen in a window here.

## IPC / bridge calls used

`openMonitor`, `remoteScreen`, `setMonitor`

## Source

- `upstream/windows/ui-receive.js` (registration at line 8)

## Related

- [[02 UI/Pages/mac-pc - Receive screen|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
