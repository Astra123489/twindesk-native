# TwinDesk Native — build, tests and RAM benchmark

**Measured:** 2026-12-28, same PC as the Electron baseline (Windows 10 Pro 19045, Intel i5-10400, 16 GB, NVIDIA RTX 3050)  
**Version:** 0.104.0 · **Binary:** `native/target/release/twindesk-native.exe` — **17.2 MB** (single file, no runtime install)  
**Stack:** Rust 1.98.1, `eframe`/`egui` 0.38.1 (glow/OpenGL backend), no Chromium, no Node, no WebView2  
**Build profile:** `opt-level = "s"`, `lto = "thin"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`

## Idle memory (window open, Home page, no device connected)

Launched with `--exit-after 22 --profile bench-v02`, sampled with `Get-Process` (`WorkingSet64`, `PrivateMemorySize64`, `PeakWorkingSet64`).

| Time after launch | Working set (MB) | Private bytes (MB) | Peak WS (MB) | Processes |
|---|---:|---:|---:|---:|
| 5 s | 73.9 | 84.1 | 76.6 | 1 |
| 11 s | 73.1 | 84.2 | 76.6 | 1 |

**Settled idle: 74.4 MB working set / 84.2 MB private bytes / 1 process.** v0.2 measured 72.6 / 83.7; TLS support (rustls + ring) adds about 0.4 MB at idle. v0.42 measured 74.4 / 84.2 (+1.4 MB working set since v0.3 from the scrcpy/apps/plugin-store helpers, localisation tables and extra worker threads).

## Comparison with Electron

| Metric | Electron 3.5.1 | Native 0.2 | Change |
|---|---:|---:|---:|
| Working set | 895.6 MB | **74.4 MB** | **−91.7%** · **12.0× smaller** |
| Private bytes | 452.3 MB | **84.2 MB** | **−81.4%** · **5.4× smaller** |
| Processes | 8 | **1** | 8 → 1 |
| Executable | 245.8 MB (+47 MB app resources) | **17.2 MB** | ~26× smaller |
| Runtime | Chromium + Node | native Rust + OpenGL | no web runtime |

Working set includes GPU/OpenGL driver allocations charged to the process on this NVIDIA machine. Private bytes are the process's own committed memory.

## New in 0.2.0

- **Clipboard:** PNG image sync (up to 10 MB) in both directions, excluded-app filter (password managers by default), 16/64/256 KB text-size cap; history placeholders for images.
- **Home:** customizable card deck — reorder cards, hide/show, reset, `Ctrl+E` (persisted in `settings.json`).
- **Terminal:** run commands on the connected native peer (opt-in “Allow remote commands” on the target, off by default) alongside the local shell.

## Functional verification

- `cargo test --offline` → **16 passed, 0 failed**:
  - `hex_roundtrip`, `wire_roundtrip` (now covers `ClipImage`, `TerminalReq`, `TerminalRes`), `endpoints`, `unique_names`, `png_roundtrip`
  - `pinned_certificate_mismatch_is_rejected` — after pairing, tampering with the stored certificate fingerprint makes the reconnect fail.
  - `two_peers_pair_sync_clip_drop_and_file` — two real `NetHandle` peers on localhost: pair with a 6-digit code, verify mutual pairing, clipboard text, a Drop message, a 300 KB file (bytes verified), a clipboard PNG (decoded and checked), and a remote terminal command executed on the peer with output checked.
  - `wrong_pairing_code_is_rejected`.
- `--smoke` exits 0 after 4 rendered frames; `--screenshot` rendered all 13 pages.
- Live clipboard: `Set-Clipboard` text captured into `data.json` as `source: "This PC"`.

## What this benchmark does NOT cover

Native 0.2 is still a working core. Remote screen/input, phones, web, audio/camera, Mesh, plugins and other unported features are not active. When those are added, expect idle RAM to rise; the budget in `TwinDesk-Vault/05 Benchmarks/RAM Reduction Estimate.md` targets **< 100 MB idle** and **150–250 MB while streaming screen/audio**.

## Reproduce

```powershell
cd "G:\twindesk low ram\native"
cargo test --offline
cargo build --release --offline
.\target\release\twindesk-native.exe --exit-after 22 --profile bench-v02
# in another shell, 5–11 s after launch:
Get-Process twindesk-native | Select-Object WorkingSet64, PrivateMemorySize64, PeakWorkingSet64
```

> Localisation note (v0.13.0): script fallback fonts (Chinese/Japanese/Korean/Hindi) are loaded only when that language is selected, so the default English idle figures stay at 74.4 MB WS / 84.2 MB private. With a CJK font loaded the app shows roughly +15–20 MB while that language is active.
