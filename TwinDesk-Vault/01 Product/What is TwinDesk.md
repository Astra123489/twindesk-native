---
type: product
tags: ["twindesk", "product"]
---

# What is TwinDesk?

**TwinDesk turns every computer and phone you own into one desk.** It is an open-source, local-first alternative to Microsoft Phone Link, KDE Connect, Intel Unison and Synergy — with no account, no cloud and no telemetry.

> “All your computers and your phone/iPhone, working as one desk. Screens, apps, files, clipboard, calls, texts, notifications, mouse and keyboard, shared between Mac, Windows, Linux, Android, Web and iOS/iPadOS.” — upstream repository description

## The problem it solves

You own a work laptop, a gaming PC, maybe a Mac and a Linux box, plus a phone. Each is fine alone; together they mean two keyboards, files emailed to yourself, a phone you keep picking up and the same tab opened three times. TwinDesk pairs them directly so they behave like one machine.

## Platforms

| Platform | What it is | Notes |
|---|---|---|
| **Windows 10/11** | Electron desktop app + native helpers | The subject of this migration |
| **macOS 13+** | Electron desktop app + Swift helpers | Apple silicon and Intel |
| **Linux X11/Wayland** | Electron desktop app + helpers | Wayland needs portals/KWin pieces for some features |
| **Android 10+** | Native Kotlin app | A **full peer**, not a notification mirror |
| **iOS/iPadOS 16+** | Native Swift app (AltStore/sideload) | Also works over Bluetooth **without** the app (ANCS) |
| **Android TV** | Native app | Limited page set (`TV_PAGES`) |
| **Web** | `twindesk.local` browser client | No install; iPhone/iPad/any browser |

## Product pillars

- **Any combination** — two devices or a whole mesh; computers, phones, tablets, TV and browsers.
- **Anywhere** — same Wi-Fi, USB cable, Tailscale, Bluetooth, Wi-Fi Direct/hotspot, or no shared network.
- **Yours alone** — devices talk only to each other; TLS with pinned paired certificates; no account or cloud.
- **Built for speed** — Rust input lane (`tdfast`, UDP) and parallel file engine (`fx2`) beside the Electron shell.

## The experience in one paragraph

Push the pointer off the edge of one screen and keep working on the other. Copy on one, paste on the other (pictures too). Drag a file across the edge, throw it with **Flick**, or keep one folder identical everywhere with **TwinDesk Drive**. Open the other computer's apps in their own windows. Extend or mirror screens with low-latency H.264/H.265, use a tablet as a second display, answer phone calls and texts on the computer, use the phone as webcam/microphone/remote/gamepad, and hand off the browser tab or document with **ReZume**. Add features from the plugin store: Notchie, AI agents, command palette, key mapping, automations, LocalSend, crossing animations and themes.

## Editions

See [[01 Product/Editions]] — **Standard**, **Professional** (free; Login & UAC + biometric unlock + mesh managers) and **Portable** (single Windows .exe). All are GPL-3.0 and free; settings and pairings survive switching editions.

## Why it matters for the migration

TwinDesk's own docs already split work into a **Node/Electron control plane** and **native data-plane helpers** (Rust `tdfast`, C#/C++ capture, ADB, SSH, AirPlay, etc.). The migration therefore does not need to reinvent the hard real-time pieces from scratch: it replaces the Electron shell and Node control plane with a single native Rust process and reuses or ports the helpers behind a clean IPC boundary. See [[04 Migration/Native Architecture (To-Be)]].

## Related

- [[01 Product/Feature Map]]
- [[01 Product/Feature Inventory]]
- [[04 Migration/Electron Architecture (As-Is)]]
- [[03 Features/Security Privacy & Protocol]]
