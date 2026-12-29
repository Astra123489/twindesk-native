---
type: "page"
id: "cursor"
title: "Mouse"
group: "Screen & Input"
source: "upstream/windows/ui-cursor.js#L7"
native_status: "partial"
tags: ["twindesk", "page", "screen-input"]
---

# Mouse (`cursor`)

> **Group:** Screen & Input · **Source:** `upstream/windows/ui-cursor.js` line 7 · **Native status:** `partial`

## What it is

Move the pointer off the edge of the screen to go to the other computer.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Cursor tab: share the pointer across the screen edge. Two direction cards, the
> crossing map (shared/kvm-map-ui.js: drag the other computer where it is; either side can change it)
> and the live state below. Behaviour: kvm.js and windows-helper.

## Registration facts

- shown for `['computer', 'android', 'tv']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Cursor & Input page: live pointer map (this PC + peers), Share pointer position, experimental handoff at screen edges, remote-control consent, input routing target and Control remote toggle. Opt-in tdv2 UDP input lane: token-authenticated JSON datagrams over UDP (default 47802) carrying move/click/drag/wheel/text/key events, with enable toggle, port, copy/rotate token, live received/accepted/rejected counters, test send to the routed peer, `--udp-input` and `--set-lane on|off` CLI and Local API `udp_lane` status; accepted events follow the input channel route and the receiving computer's remote-control consent. Drag gestures and full multi-device cursor sharing remain. Gamepad bridge: an Xbox-compatible controller (XInput) can be forwarded to the routed input computer over the tdv2 UDP lane — left stick moves the pointer, A/B click, X/Y press Enter/Esc, LB/RB and the right stick scroll; the card shows the controller slot, held buttons and live stick values. Edge handoff now prefers the tdv2 UDP lane when it is enabled and falls back to the TLS session.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-cursor.js` (59 unique). This is the closest static equivalent of walking the page.

- Reverse scrolling
- Trackpad gestures
- Pinch to zoom, swipe between desktops, Task View / Mission Control, back and forward — done the native way on {name}. The same on both
- Sync touchpads
- On: every computer’s mouse and trackpad move the one pointer, wherever it is. Off: using a computer’s own trackpad takes its pointer back. The same on both
- Shake to bring the pointer back
- While you use another computer, shake this computer’s mouse or trackpad left and right: the pointer comes back here
- Gentle
- Normal
- Firm
- Shake strength
- Gentle: a short, light shake is enough. Firm: only a long, hard one, so it never happens by chance
- Crossing animation
- A short glow where the pointer leaves or arrives. For this computer only
- Over Bluetooth
- When {name} isn’t on this network and you’re connected through Bluetooth (slower). Off: nothing crosses until you’re on Wi-Fi again. The same on both
- Mouse and keyboard over Bluetooth?
- The pointer and keys go over Bluetooth; screens, files and the clipboard stay on Wi-Fi. For crowded Wi-Fi, where the pointer stutters or lags in bursts.
- Turn it on on both computers, with Bluetooth with computers on (General). The session connects again through Bluetooth to start it.
- Turn on
- Mouse and keyboard over Bluetooth
- None
- Auto
- Full (ADB)
- Limited (Accessibility)
- Control the phone with
- Wireless Debugging
- Phone
- Use {name}’s mouse and keyboard on {me}
- Push the pointer past the edge there
- Pointer speed here
- Use {me}’s mouse and keyboard on {name}
- Push the pointer past the edge
- Edge resistance
- Push a little further to cross
- Crossing cooldown
- After you arrive, wait this long before crossing back out the same edge (0 = off)
- Arrival guard
- Ignore accidental flicks off the edge you just came through (0 = off)
- Hotkey
- Double-tap to turn cursor sharing on or off
- Sharing
- Right now
- Screen
- Where the other computer is
- Look and feel
- Feel
- More
- Not on the same network
- Crowded Wi-Fi
- On: the pointer and keys go over Bluetooth whenever the session has it, the rest over Wi-Fi. Needs it on both computers
- For crowded Wi-Fi where the pointer stutters. Off: everything goes over Wi-Fi
- Auto: Full (ADB), wireless debugging is ready
- Auto: Limited until wireless debugging is set up
- Limited: TwinDesk on the phone taps and types (its Accessibility service). Works over Wi-Fi, Wi-Fi Direct and Bluetooth, no developer options
- Full (ADB): full control through wireless debugging
- ADB: full control through wireless debugging (not set up yet)
- Mouse
- Move the pointer off the edge of the screen to go to the other computer.

## IPC / bridge calls used

`identifyDisplays`, `moveKvm`, `setKeys`, `setKvm`, `setNet`, `setPhone`

## Source

- `upstream/windows/ui-cursor.js` (registration at line 7)

## Related

- [[02 UI/Pages/cursor - Mouse|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
