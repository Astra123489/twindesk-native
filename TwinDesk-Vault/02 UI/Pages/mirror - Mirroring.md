---
type: "page"
id: "mirror"
title: "Mirroring"
group: "Devices"
source: "upstream/shared/ui-mirror.js#L27"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Mirroring (`mirror`)

> **Group:** Devices · **Source:** `upstream/shared/ui-mirror.js` line 27 · **Native status:** `partial`

## What it is

The phone’s screen in a window, with touch, mouse and keyboard.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Mirroring and Apps (Mac, PC and Linux), the phone's two pages that were on the Phone page:
> Mirroring: the phone's screen in a window, what's open here, and how phone windows look and
> behave (sound, picture, controls, keys).
> Apps: the phone's apps, each opened in a window of its own, and Install Apps (.apk files over ADB).
> Only while an Android phone is connected (an iPhone's or iPad's screen: shared/ui-ios-screen.js).
> Mirroring goes through ADB (wireless debugging) or Native (the phone shares its screen itself:
> shared/nativescreen.js); phone apps in windows need ADB.

## Registration facts

- shown for `['android']`

## Native TwinDesk status

**Partial** — Native Mirroring page: live ADB snapshot preview (~1 fps, Start/Stop), tap the preview to tap the phone, Back/Home/Recent/Power keys, swipes and typed text, plus an external scrcpy window button. Scrcpy server protocol v5.2 (bundled 734 KB server jar, Apache-2.0): hardware-encoded H.264 or H.265 (HEVC, decoded with the pure-Rust rusty_h265 decoder) from the phone's screen, camera (video_source=camera) or a new 1280x720 virtual display (new_display), device metadata, and real touch drag + two-finger pinch on the picture plus wheel scroll through scrcpy control messages (touch/scroll/keycode/text); a Launch app field sends the start-app control message so apps open on the virtual display (or the phone screen); a session pushes the server once, forwards a port and cleans up on stop. Phone audio is in as well: when enabled, the scrcpy audio socket streams Opus packets (48 kHz stereo) that are decoded here with libopus (audiopus crate) and played on this computer's default output device through cpal; the toggle is on the Mirroring page and the session status names the output device. In-app H.264 stream via Android's built-in screenrecord remains as a no-push fallback. Verified live on a Xiaomi Pad 6 (Android 14): H.264 500x800, H.265 500x800, camera 800x600, virtual display 800x450, 13 Opus packets in under 2 s.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-mirror.js` (93 unique). This is the closest static equivalent of walking the page.

- this Mac
- this computer
- this PC
- Wireless debugging isn’t set up
- Set Up
- Connecting to the phone’s wireless debugging…
- Mirroring
- The phone’s screen in a window, with touch, mouse and keyboard.
- Mirroring in Full (ADB) needs it. Set it up once on the Connection page, or choose Limited.
- Auto
- Full (ADB)
- Limited
- Show the screen through
- Show Phone Screen
- Phone screen
- Opens in its own window. Close it any time; the phone keeps running.
- Phone
- Which phone Show Phone Screen opens, and this page shows
- Open on {computer}
- Phone sound
- Data saver · 4 Mb/s
- Balanced · 8 Mb/s
- Sharp · 16 Mb/s
- Sharpest · 24 Mb/s
- Skip adbd
- Low latency
- Play phone sound here
- Android 11 or later
- Picture quality
- For the phone screen and app windows
- Over Wi-Fi, the picture, sound and input go straight to this computer, encrypted, instead of through wireless debugging. Falls back on its own if the phone can’t be reached
- The phone’s encoder sends each frame as soon as it’s ready. Some phones ignore it
- Side panel
- All the buttons down the right of each phone window: volume, rotate, screenshot and more. Off: Back, Home, Recents and Notifications in the title bar.
- {key} sends messages
- In WhatsApp, Instagram and Telegram. {shortcut} adds a new line.
- In every app
- {key} sends or searches in any app: comments, chats, search boxes. Needs TwinDesk’s Accessibility service on the phone.
- Arrow keys swipe
- Up and down through feeds and Shorts, left and right through pages. Off: arrows move the text cursor.
- Wake the phone when the cursor reaches it
- If it’s locked, its PIN pad opens too: type the PIN or password here and press {key}. It isn’t saved.
- Mouse hover
- Apps on the phone see the pointer pass over them, as with a mouse plugged in. Off: only clicks and drags reach the phone.
- Keep phone screen off while using apps
- Opening from sleep can briefly light the phone, and the phone may require an unlock.
- Rotate
- Rotate the phone screen
- Phone screen off
- Phone windows
- Mouse and keyboard
- Push the pointer past the screen edge to use the phone.
- Mouse Settings
- Touch ID
- Windows Hello
- Unlock with a fingerprint
- Unlock
- the phone
- Update TwinDesk on {phone} to share its screen without wireless debugging
- Auto: Limited until wireless debugging is set up
- Auto: Full (ADB), wireless debugging is ready
- Limited: {phone} shares its screen itself. Tap Start there each time. Touch and typing need the full app’s Accessibility; no dragging in steps, hover or pinch
- Full (ADB): through wireless debugging, with full touch, keys and sound
- (not set up yet)
- Screens need Wi-Fi: {phone} is connected through Bluetooth
- Set up Touch ID on this Mac first
- Set up Windows Hello on this PC first
- {how} opens the phone’s screen lock: with Unlock, or when the cursor reaches it
- Update TwinDesk on {phone}
- Confirm with {how}…
- On {phone}, open TwinDesk › General › Unlock and turn it on there
- On {phone}, open TwinDesk › General › Unlock and add this computer
- Turn on TwinDesk in Accessibility on {phone}
- Only on the same network, the USB cable or Bluetooth
- {how} unlocks {phone}. Both show the code {code}
- Turns the open phone screen window
- Show the phone screen first
- Needs Full (ADB)
- The phone’s own screen goes dark; it keeps showing here, and saves the battery
- Mirror
- Close
- Apps
- Phone apps
- Open any phone app in its own window.
- Phone apps in windows need it. Set it up once on the Connection page.
- Search apps
- Install Apps
- Install Android apps (.apk) from {computer} on the phone
- Installing {done} of {total}…
- Installing…
- Loading the phone’s apps…
- Open {app}
- info

## IPC / bridge calls used

`phoneApps`, `phoneCloseView`, `phoneInstallApps`, `phoneOpenApp`, `phonePick`, `phoneScreen`, `phoneScreenAct`, `setPhone`

## Source

- `upstream/shared/ui-mirror.js` (registration at line 27)

## Related

- [[02 UI/Pages/mirror - Mirroring|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
