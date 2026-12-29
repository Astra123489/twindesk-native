---
type: benchmark
tags: ["twindesk", "benchmark", "ram", "estimate"]
---

# RAM Reduction Estimate

## Answer in one line

Replacing Electron's shell and Node control plane with a single native Rust/egui process cuts idle RAM from **~896 MB to ~74.4 MB working set** — about **−92% / 12.0× smaller** — and private memory from **~452 MB to ~84.2 MB** (**−81.4% / 5.4× smaller**), while collapsing 8 processes into 1.

## Measured (same PC, same idle state)

| Metric | Electron 3.5.1 | Native 0.1 | Reduction |
|---|---:|---:|---:|
| Working set | 895.6 MB | **74.4 MB** | **−91.7%** · **12.0×** |
| Private bytes | 452.3 MB | **84.2 MB** | **−81.4%** · **5.4×** |
| Processes | 8 | **1** | 8 → 1 |
| Executable | 245.8 MB | **7.3 MB** | ~47× |
| App resources | 47 MB unpacked | embedded | — |

Calculation: `1 − 74.4 / 895.6 = 91.8%`; `895.6 / 74.4 = 12.04×`; `1 − 84.2 / 452.3 = 81.4%`; `452.3 / 84.2 = 5.37×`.

> [!note] Why working-set reduction is larger than private-byte reduction
> The Electron total includes many small shared/runtime pages and GPU allocations; the native process's working set is dominated by its own OpenGL/NVIDIA driver allocations, which inflate private bytes relative to working set. Both metrics show a large win; private bytes is the more conservative number to quote.

## What it means in everyday terms

- Electron at idle costs roughly **0.9 GB of RAM** for a background service; native costs roughly **0.07 GB**.
- On a 16 GB PC that frees ~0.8 GB permanently — enough for a browser tab, a VM, or a game's texture budget.
- On an 8 GB laptop it is the difference between comfortable and swapping.
- Startup and binary size improve too (5 MB vs 246 MB exe; no Chromium/Node runtime to update).

## Option comparison (estimates, not measured here)

| Approach | Idle working set (typical) | UI fidelity | Verdict |
|---|---:|---|---|
| Electron (current) | 300–900 MB | — | measured 896 MB here |
| Tauri 2 + WebView2, existing HTML/CSS reused | 100–160 MB | Very high (pixel-close) | Good fallback if pixel parity becomes mandatory; still a webview, and Node main must be rewritten in Rust |
| Rust + egui (chosen) | 30–90 MB (74.4 MB measured here) | Close in structure/tone, not pixel-identical | Best RAM; clean-room UI |
| .NET WinUI 3 / WPF | 60–120 MB | Poor reuse | Heavier than egui, XAML rewrite |
| Raw Win32/GDI | 10–25 MB | Very poor reuse | Would need a full custom UI toolkit; not worth it |

> [!important] The escape hatch
> If you decide every screen must be pixel-identical to upstream, the same Rust core can sit behind a **Tauri/WebView2 front-end** that hosts the original HTML/CSS/JS. Expect ~100–160 MB idle — still a **5–9× reduction** from 896 MB, but ~2× more than the egui build.

## Budget for full parity (targets)

| Scenario | Target working set | Rationale |
|---|---:|---|
| Idle, window closed to tray | **< 45 MB** | UI textures/fonts released when hidden; only core + threads |
| Idle, window open | **< 100 MB** | Native core 74.4 MB + a few more service threads |
| Screen streaming 1080p60 + audio | **150–250 MB** | Hardware encode/decode surfaces + buffers; still far below Electron + its utility processes |
| Phone mirroring + files + clipboard | **120–200 MB** | ADB/scrcpy sidecar only while mirroring |

These are guardrails, not promises: each phase must measure and stay inside them before release (see [[04 Migration/Migration Roadmap]]).

## Caveats

- Measured on an NVIDIA RTX 3050 + Intel UHD 630 laptop/desktop; OpenGL driver memory affects working set. Results on other GPUs will vary by ±20–30 MB.
- Native v0.1 implements the core only. Full parity adds capture/encode/phone bridge threads and may raise idle RAM; the budget above accounts for that.
- Electron baseline is the installed **3.5.1**; upstream repo is 3.6.3. Newer Electron builds are unlikely to be lighter.

## Related

- [[05 Benchmarks/Electron Baseline]]
- [[05 Benchmarks/Native Benchmark]]
- [[04 Migration/Native Architecture (To-Be)]]
- [[Progress]]
