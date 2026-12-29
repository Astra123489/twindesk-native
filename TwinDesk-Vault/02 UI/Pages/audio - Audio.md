---
type: "page"
id: "audio"
title: "Audio"
group: "Share"
source: "upstream/windows/ui-audio.js#L6"
native_status: "partial"
tags: ["twindesk", "page", "share"]
---

# Audio (`audio`)

> **Group:** Share · **Source:** `upstream/windows/ui-audio.js` line 6 · **Native status:** `partial`

## What it is

Hear one computer on the other.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Audio tab: sound both ways, each its own stream: play the Mac's sound (Mac → PC)
> and send this PC's sound (PC → Mac). Screen sound lives in Display.

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Audio page: plays a short test tone on this computer's default output to check the speakers; sound sharing between computers: captures what this computer is playing with WASAPI loopback, encodes it as Opus (48 kHz stereo, 20 ms frames, 96 kb/s) and streams it over the encrypted peer session (Wire::AudioFrame), and plays the other computer's shared sound on this computer's default output device through cpal, with two toggles, a mute toggle, a 0-100% volume slider, live packet counters and an error line on the Audio page. A third toggle shares the default microphone (cpal input, any format, mapped to stereo 48 kHz) as Opus over the same channel instead of the computer's sound. Shared sound has per-computer volume sliders (0% mutes that computer; combined with the global volume) for every computer whose sound was heard. Sending computer sound to the phone remains.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-audio.js` (11 unique). This is the closest static equivalent of walking the page.

- Audio
- Hear one computer on the other.
- Mute {me} while sending
- Play {name}’s sound on {me}
- Volume
- Share {me}’s sound with {name}
- Playing {device}
- Turned off on {device}
- Waiting for {device}
- Playing on {device}
- Connecting…

## IPC / bridge calls used

`setAudio`

## Source

- `upstream/windows/ui-audio.js` (registration at line 6)

## Related

- [[02 UI/Pages/audio - Audio|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
