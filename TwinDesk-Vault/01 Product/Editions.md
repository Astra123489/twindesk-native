---
type: product
tags: ["twindesk", "product", "editions"]
---

# Editions

Every edition is free and open source (GPL-3.0). There is no account and nothing to pay. Installing one over another keeps pairings and settings.

| Edition | Platform | What it adds |
|---|---|---|
| **TwinDesk (Standard)** | Windows, macOS, Linux, phones, web | Everything between computers and phones in normal user sessions |
| **TwinDesk Professional** | Windows, Linux | System service so mouse/keyboard reach the secure desktop: **Login & UAC**, Ctrl+Alt+Del, admin windows, lock/login screen, polkit, login screen after restart. Also **Biometric unlock** (phone fingerprint/Face ID, Touch ID, Windows Hello) and **Mesh managers** |
| **TwinDesk Portable** | Windows | One `.exe`, no install. As administrator also does firewall, folder sharing and Wake-on-LAN. Drivers, Login & UAC and call sound need the installed app |

## How editions appear in the UI

- **About › Editions** (`shared/ui-editions.js`) lists every edition for the platform, which one is running, and that all are free.
- A **PRO pill** appears next to the app name in Professional.
- The **Login & UAC** (`fullkvm`) and **Phone unlock** (`biounlock`) pages exist in every build. In Standard they show the same controls disabled plus a card offering the free Professional build; the module can be switched off in General › Plugins & Modules.
- The updater keeps each installation on its own edition.

## Full KVM internals

- `shared/fullkvm/` and platform `fullkvm/` folders are absent from Standard builds.
- Windows helper runs as the signed-in user; the secure desktop (`winsta0\Winlogon`) cannot be opened by a normal user process, hence the service.
- Full KVM's preload exposes `window.tdFullKvm`; Standard has no preload/service/agent.
- See `docs/full-kvm.md` and [[03 Features/AirPlay SMB & Login UAC]].

## Native migration note

Editions are a **packaging + privilege boundary**, not a UI fork. Native TwinDesk should ship Standard first; Professional becomes an optional Windows service (`twindesk-svc`) plus the Login & UAC / Phone unlock pages. See [[04 Migration/Migration Roadmap]] phase 6.
