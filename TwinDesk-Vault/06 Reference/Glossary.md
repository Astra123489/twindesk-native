---
type: reference
tags: ["twindesk", "reference", "glossary"]
---

# Glossary

| Term | Meaning |
|---|---|
| **TwinDesk** | Upstream local-first cross-device app; GPL-3.0; Electron desktop shells + native phone apps |
| **TwinDesk Native** | This migration: single-process Rust + egui app in `native/` |
| **Aether / Simple** | Built-in visual themes; Aether is the default, both have light/dark |
| **tdv1 / tdv2** | Input protocols: tdv1 = TCP JSON deltas; tdv2 = encrypted UDP lane (`tdfast`, Rust) |
| **fx / fx2** | File protocols: fx = single HTTPS stream / `file.chunk`; fx2 = dedicated process, parallel ranges, hashed, resumable |
| **WSS session** | TLS WebSocket session on TCP 47800, pinned to paired device certificate |
| **ANCS** | Apple Notification Center Service — iPhone notifications/calls/battery over Bluetooth LE without an app |
| **ADB** | Android Debug Bridge — USB/wireless debugging transport used for mirroring, apps, files, mount |
| **ANCS mode** | iPhone-only Bluetooth session; swaps in `ancs-home`, `ios-calls`, `ios-messages` |
| **Mesh** | Multi-device mode: N devices connected directly, shared map, clipboard, notifications, managers |
| **Mesh manager** | A device accepted to lock/sleep/restart/shutdown others (each with on-device consent) |
| **ReZume** | Hand off the active browser tab, document, video or phone app to another device |
| **Flick** | Throw a file/photo at the screen edge; it flies to the next screen with animation |
| **File Shelf** | Temporary shelf under the pointer for files in transit |
| **TwinDesk Drive** | Local-first synchronized folder (no cloud) with conflict copies and Trash deletions |
| **Shared folders** | Up to 10 folders exposed to chosen devices (network drive/Files) |
| **Deck** | Grid of buttons/spaces/pages on phone/web controlling the computer; same engine powers Home |
| **Home** | Customizable card deck shown with nothing connected; becomes device Overview when connected |
| **Overview** | Connected device's home page: quick actions, status, feature summaries |
| **Connection** | Start page for pairing/discovery/addresses; formerly Overview |
| **Notchie** | Plugin: dynamic island/notch with music, dock, devices, notes, etc. |
| **Full KVM** | Professional service reaching secure desktop (UAC, lock/login, Ctrl+Alt+Del) |
| **Biometric unlock / Phone unlock** | Unlock a computer with phone fingerprint/Face ID or unlock an Android phone with Windows Hello/Touch ID |
| **iossign** | Page that signs/installs/refreshes the iPhone app using the user's Apple ID |
| **Module** | Built-in feature that can be switched off in General › Plugins & Modules |
| **Plugin** | External feature pack from the store (pages, cards, animations, themes) |
| **tdfast** | Rust helper binary implementing the tdv2 UDP input lane |
| **Hostpair** | Host-side pairing flow (code confirmation, identity exchange) |
| **Capabilities** | Negotiated feature flags in `hello`/`welcome` so old peers ignore unknown fields |

## Related

- [[01 Product/What is TwinDesk]]
- [[03 Features/Security Privacy & Protocol]]
- [[06 Reference/Source Map]]
