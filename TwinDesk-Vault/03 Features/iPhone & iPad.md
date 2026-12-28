---
type: feature
tags: ["twindesk", "feature", "iphone", "ios"]
---

# iPhone & iPad

Three ways to connect an iPhone/iPad, together or on their own:

| Path | What you get | Install |
|---|---|---|
| **Bluetooth (ANCS)** | Calls, messages, notifications, music, battery on the computer | Nothing — pair once |
| **The app** | Everything: screen, files, photos, clipboard, camera, sound, remote | AltStore/SideStore or IPA sideload |
| **TwinDesk Web** | Computer's screen, files, clipboard and remote in Safari (`twindesk.local`) | Nothing |

## Bluetooth / ANCS path

- Notifications, incoming calls, now playing and battery are relayed over Bluetooth Low Energy using Apple Notification Center Service.
- Windows/Linux also get Calls and Messages pages: answer/decline, past calls and contacts, read and answer texts the iPhone sends itself.
- Off until paired from Connection's guide (QR or Bluetooth settings); permissions are chosen on the iPhone per computer.
- “Connect full” upgrades the tile to the app session, adding files, photos and screen.
- Modules: `shared/ancs.js`, `ancsapp.js`, `ancscall.js`, `ancsfeed.js`, `ancsmanager.js`, `ancstext.js`, `ancsbook.js`, `shared/ui-ancs-home.js`, `ui-calls.js` (ios variant), `ui-messages.js` (ios variant).

## TwinDesk iPhone app

- **Screens:** computer screen on iPhone/iPad mirrored or extended; touch, touchpad mode, Apple Pencil pen with pressure/tilt/eraser; Share Screen sends the iPhone screen to the computer.
- **Files & photos:** files both ways, “Send to Computer” share sheet, computer's folder in Files, Flick, photos/videos newest first.
- **Sound, camera, remote:** computer sound on iPhone; iPhone camera/mic on computer; Remote touchpad/keyboard/gamepad/voice typing; Media = computer's Now Playing on the Lock Screen.
- **Rest:** clipboard both ways, computer notifications, Shortcuts/Back Tap (send clipboard/files, show/lock screen, play/pause), Wi-Fi/USB/Bluetooth with session moving to Bluetooth off-screen.
- **UI:** tab bar on iPhone (Liquid Glass on iOS 26), two-column sidebar on iPad, drag and drop, keyboard shortcuts.
- **Installing:** `iossign` page (`shared/ui-ios-sign.js`) signs, installs and refreshes the app with the user's own Apple ID; `ios-control` and `ios-signer` helpers ship in the Windows app.

## Pages and modules

- [[02 UI/Pages/ios-overview - Overview]]
- [[02 UI/Pages/ancs-home - Home]]
- [[02 UI/Pages/ios-calls - Calls]]
- [[02 UI/Pages/ios-messages - Messages]]
- [[02 UI/Pages/ios-mirror - Mirroring]]
- [[02 UI/Pages/ios-papps - Apps]]
- [[02 UI/Pages/iossign - TwinDesk iPhone]]
- Source: `shared/ancs*.js`, `shared/ui-iphone.js`, `shared/ui-device-ios.js`, `shared/ui-ios-screen.js`, `shared/ui-ios-sign.js`, `shared/ui-apps-share.js`, `ios/`, `ios-control/`, `ios-signer/`.

## Native TwinDesk v0.1 status

**Planned.** No ANCS/BLE or iPhone app protocol yet. Web path is covered by [[03 Features/TwinDesk Web]]. Phase 5–6 of [[04 Migration/Migration Roadmap]].
