---
type: reference
tags: ["twindesk", "settings", "ui"]
---

# Settings Reference

All desktop settings live in `settings.json` under the app's user-data folder (`%APPDATA%\MacShare` on Windows for the installed build) and are validated in `windows/settings.js` before use. The **General** page (`windows/ui-general.js`) is the main editor; feature pages own their own switches; Home can embed any General settings card.

## General page cards

| Card | Settings and behaviour |
|---|---|
| **Permissions** | **Firewall** status/check/Fix (warn badge when blocked); **Bluetooth** status; **Location** (needed to join Wi-Fi Direct on Windows) |
| **Startup** | **Start with Windows**; **Received files** folder (Change… / Downloads / Open); **Open TwinDesk to** Home or Connection while nothing is connected; **Connect to a paired phone when it's nearby** |
| **Security** | **Lock together / Lock this computer when the phone disconnects** (with a 15-second cancel window); proximity lock |
| **Privacy** | **Hide TwinDesk from screen shares**; lock-away options; no telemetry |
| **Appearance** | Theme/style (Aether, Simple, store themes), light/dark/system, accent colour, backdrop, tray icon, switching popup (Off / While connected / Always), phone wallpaper, media controls, keep display awake |
| **Language** | 18-language picker (live), RTL support |
| **Tutorial** | Replay the tour / welcome |
| **Network and Bluetooth** | **Bluetooth with phones**, **Bluetooth with computers**, **Turn off Bluetooth on Wi-Fi connections**, Bluetooth stability over battery, **Network fallback**, **Wake from the network / Let the other computer wake me**, Bluetooth setup guide (5 steps), Bluetooth role (Automatic / This computer hosts / The phone hosts), iPhone Bluetooth link behaviour |
| **Right-click menu** | What TwinDesk adds to Explorer's context menu: Send files to a device, Share by QR code, Import from phone, Capture from phone, Share folder, Windows 11 menu entries; **TwinDesk in Send to** |
| **Tailscale** | Connect through Tailscale; this computer on Tailscale; setup help |
| **This computer** | **Computer name**; **Mouse and keyboard helper** (install/status); **Virtual display driver** (for Extend); **Show the phone's wallpaper** |
| **Connections** | Prioritise performance over battery life (quiet-link pings); **Local API**; connection notifications |
| **Advanced** | **Input protocol** UDP `tdv2` / TCP `tdv1`; encoder choice; engines in use; debug card (Status, logs, screenshots and diagnostics of any device) |
| **Plugins & Modules** | One switch per feature; plugin store/open/install; off modules are not loaded at startup |

The page is assembled with `UI.sections([...])`; plugins can append their own cards (`shared/ui-plugins.js`). The **Debug** card links to the hidden `debug` page.

## Per-feature settings (owned by pages)

- **Clipboard:** on/off, instantly / when you switch, sync both ways, skip password managers, pictures, max text size (16–256 KB), recent count (10/20/50/100), queue while away, move copied item to top, excluded apps, never saved to disk, encrypted history retention.
- **File Sharing:** send/receive switches, accepted folder, share folder, copy/paste files shortcuts, drag across edge, Monitor 2 drops, network drives, encrypt transfers, File Shelf, Flick, TwinDesk Drive, shared folders, QR share.
- **Mouse:** screen layout, cursor lock, crossing key/hotkey, edge resistance, crossing cooldown, arrival guard, reverse scrolling, trackpad gestures, sync touchpads, shake strength, crossing animation, Bluetooth input option, pointer speed, Android control mode.
- **Keyboard:** keyboard switching, hotkey, swap Ctrl/Command, type-their-letters, key presets, modifier remapping, per-device shortcuts.
- **Notifications:** send/receive, style (native vs TwinDesk pop-ups), hide message text, per-app rules, OTP auto-copy, quiet schedule, disconnect alerts.
- **Audio:** play/send switches, volume, mute while sending, per-device selection.
- **Camera & Controller:** camera sharing permission, resolution, mirror, light/zoom, virtual webcam, controller sharing.
- **General network:** all Bluetooth/Wi-Fi Direct/hotspot/Tailscale/fallback roles described above.

## Where the native app stores settings

`%APPDATA%\TwinDeskNative\<profile>\settings.json` (profile defaults to `default`; override with `--profile`). Native v0.1 exposes a **subset** in Settings: theme, accent, start with Windows, received folder, discovery port, discovery on launch, clipboard sync, notifications, minimize on close, and reset. The rest is tracked in [[04 Migration/Parity Matrix]].

## Related

- [[02 UI/Pages/general - General]]
- [[02 UI/UI Shell & Navigation]]
- [[04 Migration/Native Architecture (To-Be)]]
