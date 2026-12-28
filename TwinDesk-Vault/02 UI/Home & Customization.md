---
type: ui
tags: ["twindesk", "ui", "home", "customization"]
---

# Home & Customization

Home is the first page when nothing is connected (unless General › Startup › **Open TwinDesk to** is set to Connection). Once a device is connected, Home becomes that device's own **Overview**; the sidebar keeps a single Home entry at the top.

## Home as a card deck

Home is built with the same deck engine as the phone **Deck** (`shared/ui-carddeck.js`, `shared/ui-home.js`, `shared/ui-homegrid.js`, `shared/ui-live-cards.js`):

- **Customize Home** (link at the bottom or `Ctrl/Cmd+E`) enters edit mode: cards can be **moved and resized**.
- **Add card** opens a picker of:
  - **Connect cards:** This computer (desktop picture, name, where it can be found → General › Network and Bluetooth), Nearby devices, Paired devices, New devices, Pair a phone, TwinDesk Web devices.
  - **TwinDesk cards:** Explore, Share without connecting, Get started, switches for TwinDesk Web, Multi-device and AirPlay & SMB.
  - **Settings cards:** any card of General, TwinDesk Web, AirPlay & SMB or Multi-device, with a chosen subset and order of its settings (each card's `…` menu → *Edit settings*).
- Layout is stored per device kind; cards are responsive and can be rearranged without code.

## What Home shows with nothing connected

- **This computer:** name, desktop picture, network presence, discoverability.
- **Nearby devices / Paired devices / New devices:** computers and phones found by discovery, with Connect / Wake / Pair actions; away devices show last-seen time.
- **Pair a phone:** QR code for the TwinDesk Android/iOS app or iPhone camera; Bluetooth setup guide (5 steps) for app-less iPhone linking.
- **TwinDesk Web devices:** browsers paired/connected; “Manage TwinDesk Web”.
- **Explore TwinDesk:** illustrated feature tour by device kind (this is the `explore` page).
- **Share without connecting:** QR code / File Shelf entry points.
- **Get started / Show me around:** onboarding tour and setup checklist.
- **Clipboard history** and **Activity** cards (when available).

## What Home shows with a device connected

The connected device's page becomes Home, using the **device deck** (`shared/ui-device-parts.js`, `ui-device-pc.js`, `ui-device-android.js`, `ui-device-ios.js`, `ui-device-tv.js`):

- Device identity, link state and transport; **Quick actions** as tiles (customized in place): show screen, send files, lock, sleep, ring, clipboard, etc.
- Ring, Lock, Sleep, Wi-Fi Direct, Disconnect; Mesh manager power actions and Unlock when managed; Biometric unlock when locked.
- Bluetooth, Do Not Disturb, volume, what's playing; ReZume offer; per-feature summary cards for features that are on.
- A phone's Overview adds customizable **Shortcuts** and **Quick actions** (Wi-Fi, Bluetooth, DND, torch, ring mode, volume), battery, signal, network, storage, latest clipboard and most-used apps.
- iPhone-only Bluetooth mode uses `ancs-home`: battery, link, now playing, last calls/messages, and a card to install the app.

## Startup and module rules

- **General › Startup › Open TwinDesk to:** Home or Connection while nothing is connected (`td.home.start` in localStorage).
- **General › Plugins & Modules:** turning **Home** off removes Home; TwinDesk then opens to Connection. Home's `on` check is `TdModules.pageOff(..., 'home')`.
- A phone that opens TwinDesk can take the session; **Keep the connected device** (Connection) prevents that.
- **Connect to a paired phone when it's nearby** is off by default; a phone you disconnect stays disconnected.

## Native TwinDesk v0.2

Home is a **partial** port with a real **card deck**: six cards (This computer & live memory, Quick stats, Quick actions, Paired & nearby, Native coverage, Recent activity) can be **reordered** with ↑/↓ and **hidden/shown** in Customize Home (`Ctrl+E`); the layout persists in `settings.json`. Adding arbitrary upstream settings cards, resizing cards and per-device Home variants are **not yet ported** — tracked in [[04 Migration/Migration Roadmap]] phase 3.
