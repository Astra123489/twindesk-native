---
type: "page"
id: "keyboard"
title: "Keyboard"
group: "Screen & Input"
source: "upstream/windows/ui-keyboard.js#L7"
native_status: "partial"
tags: ["twindesk", "page", "screen-input"]
---

# Keyboard (`keyboard`)

> **Group:** Screen & Input · **Source:** `upstream/windows/ui-keyboard.js` line 7 · **Native status:** `partial`

## What it is

Type on whichever computer the pointer is on.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Keyboard tab: typing follows the pointer. The Hotkey card (double-tap = mouse and keyboard back
> here; keyboard-only switching), then two direction cards; the directions are the
> same switches as on the Cursor tab. Behaviour: kvm.js and windows-helper.

## Registration facts

- shown for `['computer', 'android', 'tv']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Keyboard page: virtual keyboard sending named keys (Esc, Tab, Enter, Backspace, Del, Ins, Home/End, PgUp/PgDn, arrows, Space, Win, PrtSc), F1–F12, a letter/digit grid with Ctrl/Shift/Alt modifiers building combos, and typed text to the routed input computer. Held-key shortcuts and IME/emoji input remain; keys and text can also travel over the opt-in tdv2 UDP input lane (Cursor & Input page).

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-keyboard.js` (19 unique). This is the closest static equivalent of walking the page.

- Switch the keyboard with the mouse sharing shortcut
- Swap Ctrl and Command
- ⌘ works as Ctrl
- So ⌘C copies here
- Always type the other keyboard’s letters
- Off: when this PC has that language too, its own language switch decides
- Shortcuts on {name}
- Ctrl works as ⌘, so Ctrl+C copies there
- Type on {me} with {name}’s keyboard
- Type on {name} with {me}’s keyboard
- Keyboard switching
- Right now
- Devices
- Only while mouse sharing is off
- Double-tap the shortcut to type on {device} and back
- Hotkey on {device}
- Set in TwinDesk on {device}
- Keyboard
- Type on whichever computer the pointer is on.

## IPC / bridge calls used

`setConsent`, `setKeys`, `setKvm`

## Source

- `upstream/windows/ui-keyboard.js` (registration at line 7)

## Related

- [[02 UI/Pages/keyboard - Keyboard|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
