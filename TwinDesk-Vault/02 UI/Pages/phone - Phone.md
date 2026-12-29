---
type: "page"
id: "phone"
title: "Phone"
group: "Devices"
source: "upstream/windows/ui-phone.js#L7"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Phone (`phone`)

> **Group:** Devices · **Source:** `upstream/windows/ui-phone.js` line 7 · **Native status:** `partial`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Phone page (opened from the phone tile above Overview): the connected phone, its screen in a
> window, its apps in windows of their own, wireless debugging setup, and Disconnect. Port of
> mac/ui-phone.js.

## Native TwinDesk status

**Partial** — Native Phone page: Android ADB groundwork — locates adb, lists USB/wireless-debugging devices, pairs with a pairing code (adb pair), connects by ip:port, shows manufacturer/model/Android/SDK/battery and captures single-frame snapshots and an opt-in live preview (~1 fps via adb screencap), and browses phone storage, pulls files into Received, uploads files to the current folder and deletes with a two-step confirmation (adb ls/pull/push/rm with safety checks). Unlock swipe, app list/launch/force-stop/guarded uninstall (pm list packages -3 / monkey / am force-stop / uninstall), open-link, guarded reboot, notification mirroring and an external scrcpy launcher are included; new folder, rename and send-folder from the computer are included; TwinDesk Android app pairing, calls, texts, in-app live mirroring, camera and app bridge remain. Live-verified on a Xiaomi Pad 6 (Android 14): device info, screencap, /sdcard listing (symlinked folders are followed and hidden .trashed-* entries skipped), push/pull/rename/remove, folder send, app list/launch/force-stop, notifications, SMS and call-log queries. Page labels in all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-phone.js` (89 unique). This is the closest static equivalent of walking the page.

- Phone
- Show Phone Screen
- Disconnect
- Connect with Wi-Fi Direct
- Connect with hotspot
- Wireless debugging: full control
- Accessibility
- TwinDesk on the phone taps and types itself, over Wi-Fi, Wi-Fi Direct or Bluetooth. No developer options
- Mouse and keyboard
- Wireless debugging
- Try Again
- Pairing code
- Address:port (optional)
- Pairing address
- Pair
- Or type it on the phone, in TwinDesk’s notification
- Show me how
- On the phone: Settings › About phone › Software information › tap Build number 7 times. Developer options appear.
- Settings › Developer options: turn on USB debugging.
- On the same page, turn on Wireless debugging. The phone has to be on a Wi-Fi network (a direct Wi-Fi link alone isn’t enough).
- Tap Wireless debugging › Pair device with pairing code, and type the code here, or in TwinDesk’s notification on the phone.
- That’s all: after pairing once, TwinDesk turns wireless debugging on by itself.
- Install
- Notifications from the phone
- Screen, mouse and keyboard
- Search apps
- Apps
- Open on this PC
- Phone sound
- Data saver (4 Mb/s)
- Balanced (8 Mb/s)
- Sharp (16 Mb/s)
- Sharpest (24 Mb/s)
- Wallpaper
- Default
- Enter sends messages
- Arrow keys swipe
- Type as a hardware keyboard
- Title bar
- Side panel
- Bottom bar
- Window controls
- Settings
- Phone sound in the screen window
- Android 11 or later
- Picture
- For the screen window and app windows
- App size
- How big an app looks in its own window. Smaller fits more, as on a tablet. For the next app you open
- In WhatsApp, Instagram and Telegram, in a phone window or with this keyboard on the phone. Shift+Enter: a new line
- In a phone window: up and down through feeds, Reels and Shorts, left and right through pages. Off: they move the cursor
- Show the phone’s wallpaper here
- Lets TwinDesk on the phone read it (set up over wireless debugging)
- Push the pointer off the edge of the screen to use the phone. Double-tap the hotkey to come back.
- Cursor Settings
- Ready
- Connecting…
- Pair once
- Off
- Missing
- Problem
- Click the phone above Overview to connect it.
- No phone connected. Open TwinDesk on the phone and pair it from Overview › Nearby.
- USB cable
- Connected
- Back to Bluetooth
- Hide
- Touch blocked
- Wireless debugging is off on the phone. The screen and ADB control need it; Accessibility doesn’t.
- The phone’s screen, touch, mouse and keyboard, and its clipboard in the background
- TwinDesk pairs with the phone’s wireless debugging once. After that the phone’s screen, apps, mouse and keyboard work without this step.
- This build of TwinDesk doesn’t carry the Android app.
- The TwinDesk you downloaded can’t read the phone’s notifications (Play Protect blocks downloaded apps that can). Install the full app over it: its settings and pairing stay.
- Needs wireless debugging.
- Automatic: ADB, wireless debugging is ready
- Automatic: Accessibility until wireless debugging is ready
- TwinDesk on the phone taps and types itself. The phone asks once to allow it in Accessibility
- Apps open in their own windows once wireless debugging is set up.
- Loading the phone’s apps…
- Open {app} in a window (right-click to pin it to Start)
- Phone screen
- Mirror
- Close
- info
- ADB
- 123456
- 85%
- 75%
- 66%

## IPC / bridge calls used

`disconnectPhone`, `netWifi`, `phoneAppMenu`, `phoneCloseView`, `phoneInstallFull`, `phoneOpenApp`, `phonePair`, `phoneRetry`, `phoneScreen`, `setPhone`

## Source

- `upstream/windows/ui-phone.js` (registration at line 7)

## Related

- [[02 UI/Pages/phone - Phone|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
