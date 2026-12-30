---
type: moc
tags: ["twindesk", "moc"]
---

# TwinDesk Native — Start Here

This vault is the complete working brief for moving **TwinDesk** off Electron without losing track of anything it does.

- **Upstream:** [InukaAsith/TwinDesk](https://github.com/InukaAsith/TwinDesk) · GPL-3.0 · Windows package `3.6.3` (clone in `upstream/`)
- **Installed reference build on this PC:** TwinDesk `3.5.1` (Electron `44.10.1`)
- **Native target:** Rust + `egui`/`eframe` (single process, no Chromium, no Node runtime) in `native/`
- **Vault generated:** 2026-12-28

> [!warning] Read this first — what “copied” means here
> **Everything is catalogued.** The vault inventories every page, every literal UI string, every setting and the cross-cutting behaviour of TwinDesk 3.6.3. **The native app is a working low-RAM core, not a finished 1:1 replacement.** No one can truthfully claim a 120,000-line, 6-platform Electron product has been fully re-implemented and verified in one pass. [[04 Migration/Parity Matrix]] marks each page `working`, `partial` or `planned`; nothing is hidden.

## The 60-second tour

> [!abstract] Live status card
> Open **[[Progress]]** for the migration dashboard: overall progress bar, current stage, per-phase bars and the **last refreshed** timestamp. Refresh it with `python tools/update_progress.py`.

1. **What TwinDesk is** → [[01 Product/What is TwinDesk]]
2. **Every feature, page by page** → [[01 Product/Feature Map]] · [[01 Product/Feature Inventory]]
3. **How the UI works** → [[02 UI/UI Shell & Navigation]] · [[02 UI/UI Components & Design Language]] · [[02 UI/Pages Index]] · [[02 UI/UI Parity - Electron Aether]]
4. **Deep feature behaviour** → [[03 Features/Screen Mirroring & Control]] · [[03 Features/Clipboard]] · [[03 Features/Files Flick & Drive]] · [[03 Features/Android Bridge]] · [[03 Features/iPhone & iPad]]
5. **The migration** → [[04 Migration/Electron Architecture (As-Is)]] · [[04 Migration/Native Architecture (To-Be)]] · [[04 Migration/Migration Roadmap]] · [[04 Migration/Risks & Open Questions]]
6. **The RAM story** → [[05 Benchmarks/Electron Baseline]] · [[05 Benchmarks/Native Benchmark]] · [[05 Benchmarks/RAM Reduction Estimate]]

## Source-of-truth numbers

| Metric | Value |
|---|---:|
| Canonical pages registered in the Windows renderer | **46** |
| Total `UI.tab()` registrations (incl. variants, TV/Web, templates) | 51 |
| Unique UI labels extracted from page modules | **3,319** |
| English translation keys (`shared/lang/en.js`) | **4,503** |
| Languages shipped | **18** (incl. Arabic, Persian, Hebrew RTL) |
| Windows renderer JS | 24,369 lines |
| Shared JS modules | 85,377 lines |
| Web client JS | 4,846 lines |
| Installed Electron build (idle, window open) | **895.6 MB** working set · 452.3 MB private · 8 processes |
| Native Rust build (idle, window open) | **74.4 MB** working set · 84.2 MB private · 1 process (**−91.7%** WS, **12.0×** smaller) |
| Migration progress | **91%** — 34 of 43 punch-list items closed (40 of 127 effort points open) · see [[Progress]] (last refreshed in the card) |
| GitHub release | **v0.106.0** published: [Astra123489/twindesk-native releases](https://github.com/Astra123489/twindesk-native/releases/tag/v0.106.0) — Windows installer, full/lite zips, **TwinDesk-Android-3.6.3.apk** (standard) + **TwinDesk-Android-3.6.3-full.apk** (full Kotlin/Compose TwinDesk for Android, built from `upstream/android` via `tools/build_android.py`), optional `TwinDeskCompanion-0.105.0.apk` for the Rust phone hub, signed `latest.json`; repo is public; auto-update on by default |
| Android bridge | `net/upstream.rs` speaks upstream TwinDesk's LAN protocol (UDP 47801 discovery, WSS 47840 with SAS numeric pairing, clipboard/notifications/Drop/phone-info); **Connection → TwinDesk for Android** approves/forgets paired devices. End-to-end TLS/WSS pairing test + live UDP beacon verified; 193 tests pass. |
| UI parity (Electron Aether) | **Complete — all 7 UI items closed (26 pts)**; Variation A applied across shell, controls, Home, Settings, core, device and remaining pages; 47 pages captured in EN + DE · see [[02 UI/UI Parity - Electron Aether]] |

## Map

- [[Canvases/TwinDesk Map.canvas|Open the visual map]]
- [[02 UI/Pages Index]]
- [[06 Reference/Source Map]]
- [[06 Reference/Glossary]]

## Provenance and licence

TwinDesk is **GPL-3.0**. The native app is a derivative work and is released under the same licence. The upstream `LICENSE` is copied to `06 Reference/Upstream LICENSE (GPL-3.0).txt`; the source clone lives in `upstream/`; the original copyright notice (`Copyright (C) 2026 inukaasith`) is preserved in new source files.

> [!note] How the page notes were produced
> `tools/extract_inventory.py` statically parses every `UI.tab({...})` registration, the module header comment, all `t()/tr()/I18n.t()` and UI-helper string literals, and all `api.*` calls. `tools/build_vault.py` turns that into the notes under `02 UI/Pages/`. Re-run both after updating `upstream/` to refresh the vault.
