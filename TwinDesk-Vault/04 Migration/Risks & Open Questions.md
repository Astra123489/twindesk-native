---
type: migration
tags: ["twindesk", "migration", "risks"]
---

# Risks & Open Questions

## Top risks

| Risk | Why it matters | Mitigation |
|---|---|---|
| **Scope** | Upstream is 120k+ lines across 6 platforms; phone apps and protocols are not in this repo alone | Phased parity matrix; port against real peers; never mark `working` without end-to-end tests |
| **Visual parity** | egui is not Chromium; CSS glass/blur, animations, complex layouts differ | Vault records every label/control; keep Tauri/WebView2 escape hatch over the same Rust core if pixel parity becomes mandatory |
| **Protocol incompatibility** | Native v1 is not upstream TLS/tdv2/fx2, so it cannot talk to installed TwinDesk 3.5/3.6 yet | Treat native protocol as prototype; phase 4 adds TLS + upstream adapter; never expose plain-TCP mode by default |
| **Security** | Plain TCP + 6-digit code is not safe on untrusted networks; file chunks unauthenticated | Trusted-LAN warning in UI; phase 4 TLS/pinning; security review before any public release |
| **Screen/input performance** | Real-time input and 4K video are latency-sensitive; a naive Rust loop would be worse than Electron | Reuse `native/tdfast` and platform capture; measure p95 latency and frame pacing |
| **Phone bridges** | Android/iOS apps are separate codebases; ADB/Accessibility/ANCS behaviour varies by vendor/OS | Keep existing phone apps; port host side incrementally; device matrix tests |
| **Windows privileges** | Login & UAC and virtual display need services/drivers; bugs can lock users out | Port last, separate service, explicit consent, kill-switch, no changes to drivers without user action |
| **Plugin ecosystem** | Upstream plugins are JS/HTML injected into the renderer; egui cannot run them | Capability-based WASM/out-of-process plugin host; compatibility layer for store manifests |
| **Licensing** | TwinDesk is GPL-3.0; derivative must stay GPL-3.0 and ship source/notices | Licence copied to vault; source in repo; preserve headers; publish native source with binaries |
| **Regressions while porting** | 46 pages and hundreds of settings; easy to miss an edge case | Each page note lists every extracted label/IPC call; parity checklist is generated; tests per page |

## Open questions for the owner

1. **UI fidelity vs RAM:** Is “close native redesign” acceptable, or must every screen be pixel-identical? (Pixel parity ⇒ Tauri/WebView2 front-end, ~100–160 MB; native egui ⇒ ~25–60 MB.)
2. **Upstream compatibility:** Must the native app interoperate with existing TwinDesk 3.5/3.6 installs and phone apps from day one? If yes, phase 4 protocol work becomes the critical path.
3. **Platform priority:** Windows first (assumed from this PC), then macOS/Linux, or all three in parallel?
4. **Edition priority:** Standard first (assumed); Professional/Login & UAC later.
5. **Plugin compatibility:** Must existing store plugins run unchanged, or is a new native plugin API acceptable?
6. **Installer/signing:** Do you have a code-signing certificate for release builds?

## What is explicitly NOT done in v0.1

- No phone connectivity (Android/iOS/ANCS), no Web client, no Mesh, no audio/camera/gamepad, no AirPlay/SMB, no Login & UAC/Phone unlock, no plugins, no auto-update, no TLS.
- Clipboard images, Flick/Drive/File Shelf, remote screen streaming, remote terminal, ReZume, Home card deck, full Settings and localization are not yet implemented.
- The native app has **not** been tested against real TwinDesk peers; it has only been tested native↔native on one machine.

## Related

- [[04 Migration/Parity Matrix]]
- [[04 Migration/Migration Roadmap]]
- [[03 Features/Security Privacy & Protocol]]
