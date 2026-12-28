---
type: feature
tags: ["twindesk", "feature", "calls", "messages", "phone"]
---

# Calls & Messages

TwinDesk turns the computer into a speakerphone and messaging console for the phone.

## Android

- **Calls page** (`calls`): dial a number on a keypad, pick a SIM (Default SIM or specific), see matching contacts, answer/decline incoming calls in a small popup, call history, mute/keypad/speaker controls, end call. With Bluetooth the computer becomes the phone's headset.
- **Sound integration:** a call can pause what is playing on the computer and resume it when the call ends (Calls › Sound).
- **Messages page** (`messages`): read and reply to SMS and chat apps (WhatsApp, Instagram, Telegram), pictures, contact avatars, search, delete conversations, choose which chat apps appear, archive, mark read, group messages.
- **Call audio without Bluetooth** is supported via the call-sound helper.
- **Incoming call popup** (`callpop.js`, `callwin.js`) shows caller with Answer / Decline.
- **Phone hub** (`windows/phone-bridge.js`, `shared/ui-hub.js`, `shared/ui-calls.js`, `shared/ui-messages.js`): the computer asks the phone app for calls/messages state and sends actions (`api.hub({do: 'call', a: ...})`).

## iPhone / iPad

- **Two paths:**
  1. **Bluetooth only (ANCS, no app):** notifications, incoming calls, messages, music and battery on Windows/Linux/macOS. Calls and Messages pages show recent calls and texts and let you answer texts the iPhone sends itself.
  2. **With the TwinDesk app:** everything above plus files, photos, screen, clipboard, camera, sound and remote; both appear as one tile. “Connect full” adds the app features.
- ANCS mode is identified by `UI.ancsMode(state)`; pages `ios-calls`, `ios-messages`, `ancs-home` replace the Android variants. `ios-calls` and `ios-messages` are variants of `calls`/`messages` with `for: ['ios']`.
- iPhone Bluetooth link settings live in General › Network and Bluetooth (look for a lost link every few seconds, battery trade-off).

## Pages and modules

- [[02 UI/Pages/calls - Calls]]
- [[02 UI/Pages/ios-calls - Calls]]
- [[02 UI/Pages/messages - Messages]]
- [[02 UI/Pages/ios-messages - Messages]]
- [[02 UI/Pages/ancs-home - Home]]
- Source: `shared/ui-calls.js`, `shared/ui-messages.js`, `shared/ui-hub.js`, `shared/chats.js`, `shared/ancs*.js`, `windows/phone-bridge.js`, `windows/callaudio.js`, `windows/phoneview*.js`.

## Native TwinDesk v0.1 status

**Planned.** No telephony, SMS, ANCS or phone-hub bridge yet. The native **Drop** page covers text chat between native peers only. Full port needs Android ADB/Accessibility bridge, Bluetooth ANCS (Windows WinRT) and the phone protocol; phase 5 of [[04 Migration/Migration Roadmap]].
