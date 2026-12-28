---
type: migration
tags: ["twindesk", "migration", "roadmap"]
---

# Migration Roadmap

This is a phased path from Electron to native Rust that never loses a feature *from the specification*. Each phase ends with a parity-matrix update and a RAM measurement.

## Phase 0 — Inventory & baseline (done)

- Clone upstream `InukaAsith/TwinDesk` (`upstream/`, Windows package 3.6.3).
- Extract every `UI.tab`, page header, UI label and IPC call into `vault_data/inventory.json`.
- Build this Obsidian vault (46 page notes, 3,319 UI strings, feature notes, parity matrix).
- Measure installed Electron 3.5.1 baseline: **895.6 MB WS / 452.3 MB private, 8 processes**.
- Deliverable: this vault + `reports/electron_baseline.md`.

## Phase 1 — Native shell & working core (done in v0.1)

- Single-process Rust/egui app: sidebar, themes, page headers, command palette, settings persistence.
- Working pages: Home, Connection (LAN discovery/pairing), Clipboard (text), File Sharing (native transfer), Drop (native chat), Notifications (in-app center), Screen (local capture), Terminal (local shell), Settings (subset), Explore, About.
- Native-to-native protocol v1, smoke/screenshot modes, unit tests.
- Deliverable: `native/` + `reports/native_benchmark.md`.

## Phase 2 — Desktop polish & background service

- Native tray icon (show/hide, quit, clipboard-sync toggle); start minimized to tray.
- Complete Settings surface (permissions, firewall check, network roles, appearance extras, language infrastructure).
- Auto-update channel; installer (MSI/NSIS); crash reporting (opt-in, local only).
- Accessibility pass: keyboard navigation, screen-reader labels, high contrast, RTL layout hooks.
- **Exit:** General page and About page reach `working`; tray lifecycle tested; idle RAM stays < 70 MB.

## Phase 3 — Desktop feature parity (no phones)

- Clipboard: images, password-manager/exclusion rules, size limits, encrypted history, queue-while-away.
- Files: Flick, File Shelf, Drive sync, shared folders, QR share, Explorer/Share integration, resume, optional encryption.
- Notifications: Windows toast mirroring (UserNotificationListener), rules, quiet hours, OTP copy.
- Home card deck (add/move/resize/settings cards) and per-device Home variants.
- Device Overview pages for computers; Activity timeline; Debug page.
- **Exit:** clipboard, files, notifications, home, activity, debug `working` between native computers.

## Phase 4 — Screen, input, terminal, ReZume

- Reuse `native/tdfast` for tdv2 UDP input; add tdv1 fallback; pointer/keyboard capture and injection on Windows.
- Screen capture (DXGI/WGC), hardware H.264/H.265 encode/decode, Receive/Share screen, custom virtual display via existing VDD.
- Remote terminal (SSH) and ReZume activity readers (UI Automation + Recent files).
- Security: TLS 1.3 pinned sessions, pairing identity checks, upgrade native protocol.
- **Exit:** two Windows PCs can share pointer, keyboard, clipboard, screen and terminal end-to-end without Electron.

## Phase 5 — Phones, web, audio, camera

- Android bridge: port `phone-bridge.js` protocol; ADB/scrcpy sidecar; calls, messages, mirroring, apps, photos, files, remote, Deck, camera/mic, unlock.
- iPhone: ANCS via WinRT; app protocol; signer reuse.
- TwinDesk Web server + static client; Mesh (N peers, map, managers); ReZume phone handoff; audio/camera/gamepad.
- **Exit:** Android/iPhone/Web parity rows move to `working`; upstream protocol compatibility tested against real TwinDesk apps.

## Phase 6 — Advanced & ecosystem

- AirPlay receiver, SMB share, Login & UAC service + Phone unlock (Professional edition), editions packaging.
- Plugin runtime + store; Local API/MCP/CLI; import of upstream settings and pairings; migration wizard.
- Full regression suite, performance budgets, security audit, signed releases.
- **Exit:** parity matrix has no `planned` rows; every page has tests against real peers.

## Cross-phase rules

1. **No feature is dropped silently.** If something is intentionally not ported, it gets a note in [[04 Migration/Risks & Open Questions]] and a line in the parity matrix.
2. **RAM budget is a test.** Each phase records idle and active working set; exceeding the budget in [[05 Benchmarks/RAM Reduction Estimate]] blocks release.
3. **Protocol changes are versioned.** Native peers advertise versions; upstream compatibility is a separate adapter, never a silent break.
4. **GPL-3.0 compliance.** Source, licence and notices ship with every binary; upstream copyright is preserved.

## Related

- [[04 Migration/Parity Matrix]]
- [[04 Migration/Risks & Open Questions]]
- [[05 Benchmarks/RAM Reduction Estimate]]
