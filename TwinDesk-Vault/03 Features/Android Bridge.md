---
type: feature
tags: ["twindesk", "feature", "android"]
---

# Android Bridge

Android is a **full peer**, not a notification mirror. The desktop talks to the TwinDesk Android app over the paired session, ADB (wireless debugging / USB) and Accessibility.

## Capabilities

- **Overview:** customizable Shortcuts (show screen, send files, notifications, apps), Quick actions (Wi-Fi, Bluetooth, DND, torch, ring mode, volume), battery, signal, network, storage, latest clipboard, most-used apps.
- **Calls & Messages** — see [[03 Features/Calls & Messages]].
- **Mirroring** (`mirror`): whole phone in a window with touch, mouse, keyboard and sound; choose which Mac display to mirror; install `.apk` files from the computer.
- **Phone apps in windows** (`papps`): each Android app in its own window, pinned to Dock/Start, real keyboard/mouse.
- **Photos** (`media`): browse by album, view large, open with…, save/remove one or many, photo backup of chosen albums (new photos follow).
- **Phone Files** (`pfiles`): browse full storage, save, upload, rename, delete, drag files onto the page; shared folders both ways.
- **Mount** (`mount`, macOS): phone appears in Finder like a drive through ADB (USB or wireless debugging).
- **Camera & microphone:** back/front camera in a window or as the **TwinDesk Camera** virtual webcam in any video call; 720p–4K, mirror, light, zoom, snapshot; phone as microphone.
- **Mouse & keyboard on the phone:** push the pointer past the edge onto the phone; type in any app with the real keyboard; the phone keyboard can act as a USB keyboard.
- **Remote / Deck / gamepad:** phone as touchpad, air mouse, presenter, on-screen Xbox-style gamepad, or real gamepad; Deck is a grid of buttons/pages; phone as second screen (Extend/Mirror).
- **Clipboard, notifications, media, sound, internet:** text/pictures both ways, notification replies, play/pause/skip/seek of phone media, phone sound on computer or computer sound on phone, phone internet for the computer.
- **Unlock the phone from the computer:** Windows Hello / Touch ID opens the Android lock screen and app lock; PIN/password/pattern is encrypted on the phone with a key wrapped to the computer's biometric key and never sent (`shared/phonekey.js`, `docs/phone-unlock.md`).
- **Phone to phone:** Android↔Android, iPhone↔iPhone, Android↔iPhone; pair phones like computers and share clipboard, notifications, files, photos, messages and screens; either can host.

## Connection modes

- Same Wi-Fi, USB cable (ADB), Bluetooth, Wi-Fi Direct, phone hotspot, Tailscale.
- Wireless debugging setup is guided from Connection (`ui-adb.js`, `ui-adbqr.js`, `ui-qrpair.js`).
- `ui-phone.js` (page `phone`, nav-hidden) is the connected-phone hub: screen in a window, apps in windows, wireless debugging setup, Disconnect.

## Pages and modules

- [[02 UI/Pages/android-overview - Overview]]
- [[02 UI/Pages/phone - Phone]]
- [[02 UI/Pages/mirror - Mirroring]]
- [[02 UI/Pages/papps - Apps]]
- [[02 UI/Pages/media - Photos]]
- [[02 UI/Pages/pfiles - Phone Files]]
- [[02 UI/Pages/mount - Mount]]
- [[02 UI/Pages/remote - Remote]]
- [[02 UI/Pages/deck - Deck]]
- [[02 UI/Pages/camera - Camera & Controller]]
- Source: `windows/phone-bridge.js`, `windows/phoneview*.js`, `windows/phone*.js`, `windows/adb.js`, `windows/scrcpy.js`, `windows/android-keys.js`, `shared/adb*.js`, `shared/android*.js`, `shared/phone*.js`, `shared/ui-device-android.js`, `shared/ui-android.js`, `shared/ui-adb.js`.
- Docs: `docs/android-peer.md`, `docs/phone-apps.md`, `docs/phone-unlock.md`, `docs/phone-hop.md`, `docs/pc-apps-on-phones.md`.

## Native TwinDesk v0.1 status

**Planned.** No ADB, Android app protocol, scrcpy, phone hub, media, files or unlock support yet. This is the largest single integration block in the migration (phase 5). The native LAN protocol is intentionally versioned separately (`TWINDESK_NATIVE_V1`) so the Android bridge can be added without breaking native peers.
