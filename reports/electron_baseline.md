# TwinDesk Electron baseline — RAM measurement

**Measured:** 2026-12-28, this PC (Windows 10 Pro 19045, Intel Core i5-10400 6C/12T, 16 GB RAM, NVIDIA RTX 3050)  
**Build:** installed TwinDesk **3.5.1** (`C:\Program Files\TwinDesk\TwinDesk.exe`, Electron **44.10.1**, Chrome 152, Node 24.22.1)  
**State:** idle, main window open, no device connected, no transfer or screen share running  
**Method:** launched with `--disable-gpu --no-sandbox` (the environment's GPU process crashed without it), waited 5–15 s, then summed `WorkingSet64` and `PrivateMemorySize64` for every `TwinDesk.exe` process via PowerShell `Get-Process`.

> The installed build is 3.5.1; the upstream clone is 3.6.3. The baseline is the app actually installed on this PC. Newer versions are not expected to use less RAM.

## Process tree (settled sample, ~15 s after launch)

| Process | Working set (MB) | Private bytes (MB) |
|---|---:|---:|
| main (Node/Electron control plane) | 293.7 | 264.7 |
| renderer (main UI) | 145.2 | 75.8 |
| utility process #1 | 88.6 | 25.0 |
| utility process #2 | 86.8 | 15.7 |
| utility process #3 | 78.9 | 11.0 |
| renderer #2 | 77.1 | 30.5 |
| GPU process | 68.1 | 16.2 |
| utility process #4 | 57.2 | 13.4 |
| **Total (8 processes)** | **895.6** | **452.3** |

A second sample 10 s later: **874.5 MB** working set / **444.0 MB** private. Idle working set is therefore ~875–896 MB.

## Why it is this large

- Electron ships Chromium + Node; every renderer/utility process carries its own V8 isolate and runtime.
- The **main process alone is ~294 MB** before the visible UI, because `windows/main.js` and dozens of shared modules load at startup.
- Chromium's GPU process, two renderers and four utility processes (fx2 file server, audio/media, etc.) add the rest.
- This is structural, not a leak: the app stays around this level while idle in the tray/window.

## Source

- Raw run: `reports/electron_baseline.md` (this file)
- Vault note: `TwinDesk-Vault/05 Benchmarks/Electron Baseline.md`
- Baseline JSON-friendly figures are embedded in `native/src/app.rs` (`ELECTRON_BASELINE_WS_MB = 895.6`, `ELECTRON_BASELINE_PRIVATE_MB = 452.3`, `ELECTRON_PROCESSES = 8`).
