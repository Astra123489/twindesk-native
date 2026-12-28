---
type: benchmark
tags: ["twindesk", "benchmark", "electron", "ram"]
---

# Electron Baseline

**Date:** 2026-12-28 · **Build:** installed TwinDesk 3.5.1 (Electron 44.10.1) · **State:** idle, main window open, no device connected.

**Machine:** Windows 10 Pro 19045 · Intel Core i5-10400 (6 cores / 12 threads) · 16 GB RAM · NVIDIA GeForce RTX 3050 + Intel UHD 630.

## Method

- Launched `C:\Program Files\TwinDesk\TwinDesk.exe --disable-gpu --no-sandbox` (without `--disable-gpu`, the GPU process crashed repeatedly in this session; with it the app ran normally).
- Waited for startup to settle, then summed `WorkingSet64` and `PrivateMemorySize64` over every `TwinDesk.exe` process with PowerShell `Get-Process`.
- Two samples: ~5 s (874.5 MB WS / 444.0 MB private) and ~15 s (895.6 MB WS / 452.3 MB private). The settled sample is used as the baseline.

## Process breakdown (settled)

| Process | Working set (MB) | Private bytes (MB) |
|---|---:|---:|
| main | 293.7 | 264.7 |
| renderer (main UI) | 145.2 | 75.8 |
| utility #1 | 88.6 | 25.0 |
| utility #2 | 86.8 | 15.7 |
| utility #3 | 78.9 | 11.0 |
| renderer #2 | 77.1 | 30.5 |
| gpu-process | 68.1 | 16.2 |
| utility #4 | 57.2 | 13.4 |
| **Total** | **895.6** | **452.3** |

**8 processes.** Executable: 245.8 MB + 47 MB unpacked app resources.

## Interpretation

- The Electron **main process alone** (~294 MB) is four times the entire native app.
- Every Chromium renderer/utility process adds a V8 isolate and runtime overhead; the GPU process adds more.
- This is the cost of the framework, not a bug or leak: it is present at idle with no features active.
- Raw report: `reports/electron_baseline.md`.

## Related

- [[05 Benchmarks/Native Benchmark]]
- [[05 Benchmarks/RAM Reduction Estimate]]
- [[04 Migration/Electron Architecture (As-Is)]]
