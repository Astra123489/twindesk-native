---
type: feature
tags: ["twindesk", "feature", "screen"]
---

# Screen Mirroring & Control

TwinDesk can show one device's screen in a window on another, extend a desktop onto a second device, or make a tablet/phone an extra monitor. This is one of the heaviest features to port because it combines capture, hardware encoding, transport, decoding, input injection and virtual displays.

## Modes

| Mode | Direction | UI entry | What happens |
|---|---|---|---|
| **Receive screen** (`mac-pc`) | Other computer → this PC | Page in Screen & Input | The other computer's screen in a window here, with optional control |
| **Share screen** (`pc-mac`) | This PC → other computer | Page in Screen & Input | Shows this PC's screens on the other device; Mirror or Extend |
| **Extend** | This PC's desktop → other computer/tablet | Share screen › Extend | Uses a real virtual display (Windows virtual display driver, `vdd.js`) with custom width/height 320–7680 |
| **Tablet as second screen** | Phone/tablet → this PC | Phone Overview / Remote / Deck | Mirror or Extend onto the phone/tablet, touch as mouse, touchpad mode |
| **Phone mirroring** (`mirror`, `ios-mirror`) | Android/iPhone → PC | Mirroring page | Whole phone in a window with touch, mouse, keyboard and sound |
| **Apps in windows** (`apps`, `papps`) | Other computer's or phone's apps → PC | Apps page | Individual app windows streamed on their own, with Dock/Start pinning |

## Pipeline (upstream)

- **Capture:** platform helpers (`windows-helper/capture`, `windows-helper/src`, `pcscreen.js`, `screen.js`, `vcam.js`, `vdd.js`). Hardware encoder with fallback; H.264 or H.265; up to **4K**.
- **Quality presets:** **Fastest**, **Smooth**, **Steady**; frame-rate cap; optional frame generation.
- **Transport:** the TLS session's HTTPS/WebSocket channel, or native helpers; phone sessions can move to Bluetooth for control while screens stay on Wi-Fi.
- **Display:** Electron `BrowserWindow`/`monitor.html` + `monitor.js` renders frames and forwards input; `phoneview`/`appview` render phone and app windows.
- **Input:** pointer, keyboard, touch, stylus/Apple Pencil with pressure, tilt and eraser, real multitouch on Windows; input is injected via the native helper (and ADB/accessibility for Android).
- **Pens:** drawing tablet / Apple Pencil over Sidecar-like mode.
- **Linux:** Extend on GNOME and X11; KDE Plasma Wayland has a guide/partial support.

## Behaviour details

- Every screen feature has its own page and switch; nothing runs until switched on.
- **Custom size on Windows:** Extend with any width/height from 320 to 7680 (validated in `windows/test/custom-size.test.js`).
- **Monitor lifecycle:** screen streams are created/released carefully (`screen-lifecycle.test.js`, `media-lifecycle.test.js`, `native-screen-release.test.js`).
- **macOnly notes:** some variants only work with a Mac peer; the page shows a note and disables controls.
- **Bluetooth gate:** Wi-Fi-only screen pages show a gate and a button to move the session to Wi-Fi Direct.
- **iPhone:** its screen can be shared into a window on the computer; the computer's screen can be shown on the iPhone/iPad (mirrored or extended, Apple Pencil as pen).

## Pages and modules

- [[02 UI/Pages/mac-pc - Receive screen]]
- [[02 UI/Pages/pc-mac - Share screen]]
- [[02 UI/Pages/mirror - Mirroring]]
- [[02 UI/Pages/ios-mirror - Mirroring]]
- [[02 UI/Pages/apps - Apps]]
- [[02 UI/Pages/papps - Apps]]
- [[02 UI/Pages/ios-papps - Apps]]
- Source: `windows/ui-receive.js`, `windows/ui-share.js`, `shared/ui-mirror.js`, `shared/ui-ios-screen.js`, `windows/pcscreen.js`, `windows/screen.js`, `windows/monitor*.js`, `windows/vdd.js`, `windows-helper/capture/`.

## Native TwinDesk v0.1 status

**Partial.** The native **Screen** page enumerates monitors and captures the local desktop with GDI into an in-app preview texture (refresh on demand). It does **not** yet encode or stream to a peer, receive a remote screen, inject input, create a virtual display, or stream phone/app windows. Planned phases 4–5 in [[04 Migration/Migration Roadmap]].
