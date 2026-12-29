---
type: benchmark
tags: ["twindesk", "benchmark", "native", "ram"]
---

# Native Benchmark

**Date:** 2026-12-28 · **Version:** 0.23.0 · **Binary:** `native/target/release/twindesk-native.exe` (5.2 MB) · **Stack:** Rust 1.98.1 + eframe/egui 0.38.1 (glow), release `opt-level="s"`, `lto="thin"`, stripped.

**Machine:** same as [[05 Benchmarks/Electron Baseline]] (i5-10400, 16 GB, RTX 3050, Windows 10 Pro 19045).

## Idle result (window open, Home page, no device connected)

| Time after launch | Working set (MB) | Private bytes (MB) | Peak WS (MB) | Processes |
|---|---:|---:|---:|---:|
| 5 s | 73.0 | 83.6 | 75.5 | 1 |
| 11 s | 73.1 | 83.6 | 75.5 | 1 |

**Settled idle: 73.0 MB working set · 83.6 MB private bytes · 1 process.** v0.1 measured 72.5 / 83.8, so the new clipboard filters, image pipeline and remote-terminal support added no measurable idle cost.

> [!note] In-app number vs external number
> The Home card showed 56 MB on its first frames, before OpenGL/NVIDIA driver buffers finished growing. External `Get-Process` sampling (73.0 MB) is authoritative. Working set includes GPU driver allocations; private bytes are the process's own committed memory.

## New in 0.2.0

- **Clipboard:** PNG image sync (up to 10 MB) both ways, excluded-app filter (password managers by default), 16/64/256 KB text-size cap; image history entries are placeholders.
- **Home:** customizable card deck — reorder, hide/show, reset, `Ctrl+E`, persisted in `settings.json`.
- **Terminal:** remote commands over the peer session (opt-in on the target, off by default) in addition to the local shell.

## Functional checks

- `cargo test --offline`: **16 passed** — hex/wire/endpoint/unique-path units, PNG round-trip, real two-peer pairing + clipboard text + PNG + Drop + 300 KB file transfer (bytes verified) + remote terminal command, wrong-code rejection.
- `--smoke`: exits 0 after 4 rendered frames.
- `--screenshot`: all 13 pages rendered to `screenshots/` (1200×800).
- Live clipboard: text set with `Set-Clipboard` appeared in `data.json` within one poll interval (500 ms).
- Screen page: GDI capture of the 1920×1080 primary display in 36 ms, preview downscaled to 1280×720.

## Executable & runtime

| | Electron 3.5.1 | Native 0.2 |
|---|---:|---:|
| Executable | 245.8 MB | **5.2 MB** |
| App resources | 47 MB unpacked | embedded |
| Runtime dependencies | Chromium, Node, V8 | Windows + OpenGL driver |
| Processes | 8 | **1** |

## Caveats

- Measured on an NVIDIA discrete GPU; OpenGL driver memory contributes to working set. Integrated-GPU machines may differ.
- This binary implements the **native core** only; unported features (screen streaming, audio, phones, web) are not running. Adding them will increase RAM; budget in [[05 Benchmarks/RAM Reduction Estimate]].
- Raw report: `reports/native_benchmark.md`.

## Related

- [[05 Benchmarks/Electron Baseline]]
- [[05 Benchmarks/RAM Reduction Estimate]]
- [[04 Migration/Native Architecture (To-Be)]]

> Localisation note (v0.13.0): script fallback fonts (Chinese/Japanese/Korean/Hindi) are loaded only when that language is selected, so the default English idle figures stay at 73.0 MB WS / 83.6 MB private. With a CJK font loaded the app shows roughly +15–20 MB while that language is active.
