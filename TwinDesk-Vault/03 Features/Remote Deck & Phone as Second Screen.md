---
type: feature
tags: ["twindesk", "feature", "remote", "deck"]
---

# Remote, Deck & Phone as Second Screen

## Remote (`remote`)

The phone becomes a touchpad, keyboard, presenter or game controller for the computer.

- **Touchpad & keyboard** for couch use, including keys a phone keyboard lacks; three-finger tap = middle click.
- **Air mouse** (point the phone to move the pointer) and **Presentation** mode with a laser pointer.
- **On-screen gamepad** (Xbox-style layout) with see-through overlay; buttons press chosen keys, or **Real gamepad** makes the computer see an actual controller.
- **Voice typing**, media controls and keyboard shortcuts.
- Availability: Android, iPhone and Web. Master switch “Allow this phone to control this computer” (`setRemote({allow})`), plus per-pair settings.

## Deck (`deck`)

A grid of buttons on the phone/tablet/browser that controls the computer, in **spaces** and **pages**.

- **Tiles:** shortcuts, live sliders for sound and brightness, Bluetooth devices, sound output, files, saved scripts opened like a double-click, a dashboard with coding agents and build status.
- **Window space:** shows the computer's windows; tap apps, pick a layout to arrange them, save a set and re-arrange with one tap.
- **Full-screen mode** with widgets.
- **Editor** (`shared/ui-deck.js`, `deck-model.js`, `deck-catalog.js`, `deck-icons.js`, `deck-agents.js`, `deck-sys.js`): multiple spaces, pages, grid columns/rows, tile sizes, icons/colours, actions (shortcut, media, sound, windows, page jump, script, agent dashboard), import/export of pages and spaces, long-press drag, duplicate, delete, full-screen presentation.
- **Home uses the same deck engine** on computers, Android and iPhone — see [[02 UI/Home & Customization]].
- Deck tiles on phone can also launch **plugin pages** (Shared notepad/canvas etc.).

## Phone as a second screen

- Turn a tablet or phone into an extra monitor: **Extend** for more desktop space, **Mirror** to duplicate the screen.
- Touch acts as the mouse, or switch to touchpad mode; Apple Pencil on iPad draws on the computer with pressure, tilt and eraser.
- On Windows, Extend uses the virtual display driver with custom sizes (320–7680).

## Pages and modules

- [[02 UI/Pages/remote - Remote]]
- [[02 UI/Pages/deck - Deck]]
- Source: `shared/ui-remote.js`, `shared/ui-deck.js`, `shared/deck-*.js`, `windows/deck-*` (if any), `shared/remote-*`.

## Native TwinDesk v0.1 status

**Planned.** No phone remote or Deck editor yet. The command palette in the native app is a desktop-only convenience; the full Deck engine is a phase 5 item in [[04 Migration/Migration Roadmap]].
