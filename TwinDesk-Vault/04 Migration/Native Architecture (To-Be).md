---
type: migration
tags: ["twindesk", "migration", "rust", "architecture"]
---

# Native Architecture (To-Be)

The target is a **single native Rust process** with no Chromium and no Node runtime. v0.1 proves the architecture with a working core and a measured RAM baseline; later phases add the heavy subsystems behind the same boundaries.

## Why Rust + egui (and not Tauri/WebView2)

| Option | Idle RAM (typical) | UI reuse | Verdict |
|---|---:|---|---|
| Electron (current) | 300–900 MB | — | Too heavy for an always-on background service |
| Tauri 2 / WebView2 | 90–180 MB | Good (HTML/CSS reuse) | Good middle step, but still a Chromium-based webview and a large rewrite of the Node main process to Rust |
| .NET WinUI 3 / WPF | 60–120 MB | Poor reuse | Runtime + XAML rewrite; heavier than egui |
| Qt / C++ | 50–100 MB | Poor reuse | Big binary, licensing/ops complexity |
| **Rust + egui/eframe** | **20–60 MB** | Clean-room UI | **Chosen:** one process, native OpenGL, small binary, no web runtime |

The trade-off is explicit: the UI is rebuilt natively (so visual parity is “close, not pixel-identical”), while behaviour is specified by the vault and enforced by the parity matrix.

## v0.1 module layout (`native/`)

```
native/
  Cargo.toml            eframe 0.38 / egui 0.38, arboard, rfd, image, serde, tray-icon, windows-sys
  src/
    main.rs             CLI flags, profile dirs, window options, eframe boot, --smoke/--screenshot/--exit-after
    app.rs              TwinDeskApp: state, sidebar, top bar, page dispatch, command palette, timers
    theme.rs            dark/light palettes, accent, fonts (Segoe UI / Consolas), egui style, painting helpers
    model.rs            persisted settings, peers, clipboard, transfers, notifications, activity, messages
    store.rs            JSON load/save, atomic-ish writes, profile dirs, autostart
    net/
      discovery.rs      UDP broadcast announce/listen, peer table
      protocol.rs       newline-JSON frames, message enum, pairing + file chunk messages
      session.rs        TCP server + client, handshake, pairing, per-peer connection, event channel
    services/
      clipboard.rs      clipboard polling, history, echo guard, sync
      files.rs          file queue, chunked send/receive, local test copy, progress
      terminal.rs       local shell runner (cmd /C) with captured output
      platform.rs       Windows memory (GetProcessMemoryInfo), local IP, autostart, open folder
    pages/
      mod.rs            page registry + sidebar model
      home.rs, connection.rs, clipboard.rs, files.rs, drop.rs, notifications.rs,
      screen.rs, terminal.rs, general.rs, explore.rs, about.rs
    catalog.rs          embedded upstream page/feature inventory + parity status (generated)
    tests               protocol/settings/clipboard unit tests
```

## Threading and event flow

```
egui UI thread ── command channel ──► network worker (UDP discovery + TCP listener + peer thread)
      ▲                                      │
      └────────── event channel ◄────────────┘  (PeerFound, PeerGone, Connected, Clip, FileChunk, ...)
      │
      ├── clipboard poller thread (arboard, 500 ms) ──► UI + send CLIP
      ├── file worker (reads file, emits chunks)     ──► UI progress + send FILE_CHUNK
      └── terminal child process (stdout/stderr lines) ─► UI log
```

- The UI repaints on events plus a low-frequency timer (1 s) for clock/polling; there is no busy render loop at idle.
- No async runtime in v0.1: standard threads + `mpsc` keep the dependency graph and memory small. Tokio can be introduced later for TLS/HTTP without changing the UI.
- Long operations (file reads, terminal output) never block the UI thread.

## Native protocol (v0.1)

- **Discovery:** UDP broadcast, default port `47800`; JSON `{"magic":"TWINDESK_NATIVE_DISCOVER_V1","id","name","platform","tcp_port","pairing":bool}`.
- **Session:** TCP, default port `47801`; newline-delimited JSON.
- **Pairing:** one side opens “Allow pairing” → random 6-digit code; the other connects by `ip:port` and sends the code; both store a `Peer` record.
- **Messages:** `HELLO`, `PAIR_REQ`, `PAIR_OK`, `PAIR_ERR`, `PING`, `PONG`, `CLIP`, `DROP`, `FILE_START`, `FILE_CHUNK`, `FILE_END`.
- **Security:** none yet (plain TCP). Explicitly a **trusted-LAN prototype**; do not expose to untrusted networks.

## Target architecture for parity (phases 3–6)

| Concern | Target |
|---|---|
| Transport | TLS 1.3 (`rustls`) over TCP with pinned self-signed certs; reuse upstream pairing semantics; optional compatibility bridge for upstream peers |
| Input lane | Reuse/port `native/tdfast` (Rust, UDP) as a library or sidecar; keep tdv1 fallback |
| Files | `fx2`-style parallel HTTPS + resume; Flick/Shelf in egui drag layer; Drive sync engine ported from `shared/drive*.js` with property tests |
| Screen | Platform capture (DXGI Desktop Duplication / WGC) → hardware encode (Media Foundation / NVENC) → WebRTC-like transport → decode; virtual display driver reused |
| Phone bridges | Keep Android/iOS apps as peers; port `phone-bridge.js` protocol to Rust; ANCS via WinRT; ADB sidecar reused |
| Audio/camera | WASAPI capture/render, virtual camera driver (reuse `windows-helper/vcam`), gamepad via ViGEm |
| Web | Embedded HTTP/WS server (axum/hyper) + small static client; no Chromium in-process |
| Plugins | Capability-based WASM (wasmtime) or out-of-process plugins; store manifest compatible with upstream plugin metadata |
| UI | Continue egui for desktop; if pixel parity becomes mandatory, a Tauri/WebView2 shell can host the original renderer as an alternate front-end on top of the Rust core |

> [!important] Architectural escape hatch
> If exact pixel-for-pixel UI parity is a hard requirement, the **Rust core can be reused unchanged behind a Tauri/WebView2 front-end** that hosts the upstream HTML/CSS/JS. RAM would land around 100–160 MB instead of 25–60 MB, still a 5–8× reduction. v0.1 keeps the core UI-agnostic so this option stays open. See [[05 Benchmarks/RAM Reduction Estimate]].

## Packaging

- `cargo build --release` → one `twindesk-native.exe` (no runtime install, no Chromium, no Node).
- Optional MSI/NSIS installer later; per-user autostart via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- Data in `%APPDATA%\TwinDeskNative\<profile>\` (`settings.json`, `peers.json`, `clipboard.json`, `activity.json`, `messages.json`, `received/`).

## Related

- [[04 Migration/Electron Architecture (As-Is)]]
- [[04 Migration/Parity Matrix]]
- [[04 Migration/Migration Roadmap]]
- [[04 Migration/Risks & Open Questions]]
