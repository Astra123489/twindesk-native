---
type: "page"
id: "pc-mac"
title: "Share screen"
group: "Screen & Input"
source: "upstream/windows/ui-share.js#L6"
native_status: "partial"
tags: ["twindesk", "page", "screen-input"]
---

# Share screen (`pc-mac`)

> **Group:** Screen & Input · **Source:** `upstream/windows/ui-share.js` line 6 · **Native status:** `partial`

## What it is

See {me} in a window on the other computer.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Display › PC → Mac: this PC's screen in a window on the Mac, controlled from there.
> Mirror shows an existing monitor; Extend adds an extra (virtual) screen (vdd.js).

## Heading

{me}’s screen on {name}

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Screen page captures this computer, shares downscaled PNG preview frames (~1 fps) over TLS, and can allow the connected peer to control mouse (click, drag, wheel, pointer move) and keyboard (typed text + key combos) (opt-in). An opt-in H.264 stream (OpenH264 encoder, up to 10 fps at 960×540, ~800 kb/s, 2-second keyframe interval, over the existing TLS session) is in; H.265, 4K, virtual display and in-app phone mirroring are not yet ported. Page labels (capture card, remote screen card, controls, catalogue) translated into all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-share.js` (64 unique). This is the closest static equivalent of walking the page.

- Off
- Extend
- Mirror
- Mode
- Same as the other screen
- Custom size
- Width and height in pixels, from 320 to 7680 each.
- Set text and app sizes for this screen in Windows Settings › System › Display.
- 1080p (1920 × 1080), fastest
- 1440p (2560 × 1440), sharper
- 4K (3840 × 2160), sharpest
- Full size
- Low, 10 Mbps
- Medium, 20 Mbps
- High, 30 Mbps
- Best, 50 Mbps (wired)
- Max, 80 Mbps (wired)
- Match the display
- 60 fps
- 30 fps, lighter
- Include sound
- Receive input
- Remote start
- Let the other computer start and switch this screen
- Display
- Size
- Desktop pixels on the extra screen.
- Install
- Remove
- TwinDesk virtual display driver
- Virtual display driver not installed. Install it to use Extend.
- Screens
- Screen
- Quality
- Resolution
- Limits video height, preserving aspect ratio. Full size sends the original pixels.
- Frame rate
- Sound and control
- Remote
- Statistics
- Display driver
- Follow Size ({width} × {height})
- Starting the extra screen…
- On {device}
- Waiting for {device}
- Ready, starts when {device} opens it
- Connecting…
- TwinDesk virtual display, {width} × {height}
- {mbps} Mbps sent, network allows {targetMbps}
- {mbps} Mbps sent
- Installing…
- Removing…
- Installed. Adds the extra screen for Extend.
- Adds an extra screen for Extend. Installs a display driver and asks for administrator rights once.
- Receive input from {device}
- Let {device} start and switch this screen
- Opening the screen window there starts sharing; Extend and Mirror can be switched from there.
- bad
- Share screen
- {me}’s screen on {name}
- See {me} in a window on the other computer.
- 1920 × 1080
- 2560 × 1440
- 3840 × 2160

## IPC / bridge calls used

`installVdd`, `removeVdd`, `setPcScreen`, `setPcScreenMode`

## Source

- `upstream/windows/ui-share.js` (registration at line 6)

## Related

- [[02 UI/Pages/pc-mac - Share screen|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
