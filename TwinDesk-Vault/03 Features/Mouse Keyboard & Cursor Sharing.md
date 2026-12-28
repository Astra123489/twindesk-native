---
type: feature
tags: ["twindesk", "feature", "input", "mouse", "keyboard"]
---

# Mouse, Keyboard & Cursor Sharing

The original reason TwinDesk exists: push the pointer off the edge of one screen and keep working on the other computer. Keyboard, Caps Lock/Num Lock, media keys, volume, brightness and trackpad gestures follow the pointer.

## Core behaviour

- **Screen layout:** drag the other computer's screens on the Mouse page to match the physical desk; the pointer crosses only where screens touch.
- **Cursor lock:** keeps the pointer on its current computer — Scroll Lock (F14 on Mac), Mouse page, tray/menu bar.
- **Hold a key to cross:** pick Command, Control, Alt or Shift; the pointer leaves only while held.
- **Emergency return:** `Ctrl+Alt+Command+Esc` (configurable) stops sharing at once and brings mouse and keyboard home.
- **Double-tap hotkey:** toggles cursor sharing on/off; another double-tap returns everything home.
- **Edge resistance / crossing cooldown / arrival guard:** push a little further to cross; wait before crossing back out the same edge; ignore accidental flicks off the edge you just came through.
- **Shake to find / return:** shake this computer's mouse or trackpad to bring the pointer back (Gentle / Normal / Firm).
- **Sync touchpads:** on = every computer's trackpad moves the one pointer; off = using this computer's trackpad takes the pointer back.
- **Reverse scrolling**, **trackpad gestures** (pinch zoom, desktop swipe, Task View/Mission Control, back/forward), **pointer speed**.
- **Linux touchpads:** taps, two-finger scrolling and pinch drive the other device.
- **Crowded Wi-Fi option:** pointer and keys can ride Bluetooth while screens, files and clipboard stay on Wi-Fi (off by default).

## Keyboard-specific

- **Keyboard switching:** type on whichever computer the pointer is on, or switch explicitly with the hotkey.
- **Modifier translation:** Ctrl can act as ⌘ so `Ctrl+C` copies on the Mac; key presets, per-device shortcuts, remapping of modifier keys, function keys, media keys and office/creative keys (`shared/key-presets.js`, `shared/ui-key-presets.js`).
- **“Always type the other keyboard's letters”** even when this PC has the same language.
- **Key mapping plugin:** maps keyboard/mouse/controller onto phone game on-screen controls; per-game layouts.

## Move windows and apps

- **Move windows:** hold Right Ctrl (Right Command on Mac), grab a window and drag it past the screen edge; it moves to the other computer and keeps working. Drop it on the way back and it returns.
- **Apps in windows:** open one app from the other computer in its own window with its own Dock/Start entry (not a full remote desktop).

## Protocol and performance

- **tdv1:** pointer deltas (`k.mm`), clicks, keys, wheel, gestures over the TLS WSS session (TCP). Simple, reliable, but suffers head-of-line blocking on busy Wi-Fi.
- **tdv2:** encrypted **UDP lane** from the Rust helper `tdfast`; moves are running totals, clicks/keys numbered and applied once in order. Falls back to tdv1 automatically. Input protocol is selectable in General › Advanced (UDP tdv2 / TCP tdv1).
- Quiet links: idle sessions ping every 5 minutes and close after 11 minutes of silence; Bluetooth never goes quiet.

## Pages and modules

- [[02 UI/Pages/cursor - Mouse]]
- [[02 UI/Pages/keyboard - Keyboard]]
- [[02 UI/Pages/remote - Remote]]
- [[02 UI/Pages/camera - Camera & Controller]]
- Source: `windows/ui-cursor.js`, `windows/ui-keyboard.js`, `windows/kvm.js`, `windows/remote-input.js`, `windows/native-screen.js`, `shared/kvm-geom.js`, `shared/kvm-map-ui.js`, `shared/cursor-portals.js`, `native/tdfast/`.

## Native TwinDesk v0.1 status

**Planned.** No pointer/keyboard transport or injection yet. The native app records the full setting surface in the page notes for the future port; phase 4 of [[04 Migration/Migration Roadmap]]. Real-time input should reuse the Rust `tdfast` lane rather than being rewritten in egui.
