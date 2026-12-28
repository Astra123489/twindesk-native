---
type: feature
tags: ["twindesk", "feature", "security", "protocol", "privacy"]
---

# Security, Privacy & Protocol

## Privacy model

- **No account, no cloud, no telemetry.** Devices talk only to each other.
- Links are **TLS sessions (WSS over TCP 47800)** pinned to the paired device's certificate, whether they run over LAN, USB (ADB), Tailscale or Bluetooth LE.
- Discovery uses **UDP 47801**.
- File transfers are encrypted on the wire by default (opt-out exists on both sides).
- Clipboard history is never saved to disk by default; optional persistent history is encrypted.
- Phone unlock keeps the PIN/password/pattern encrypted on the phone with a key wrapped to the computer's biometric key; the secret is never sent.
- Plugins declare capabilities before install.

## Protocols

| Layer | Details |
|---|---|
| **Session** | TLS/WSS on TCP 47800. Guest sends `hello`, host answers `welcome`; unknown fields ignored. JSON control messages (`shared/protocol.js`). |
| **Discovery** | UDP 47801 broadcast/multicast; device identity + capabilities. |
| **Input tdv1** | Pointer deltas `k.mm`, clicks/keys/wheel/gestures on the TLS session (TCP). |
| **Input tdv2** | Encrypted UDP lane from Rust `tdfast`; running totals, ordered numbered clicks/keys; fallback to tdv1. |
| **Files fx** | HTTPS stream on session port or `file.chunk` messages. |
| **Files fx2** | Separate utility process + HTTPS server, parallel ranges, hashed streaming, resumable. |
| **Quiet links** | 1 s pings normally; `idle {on}` lets unused sessions ping every 5 min and close after 11 min; Bluetooth never quiet. |
| **Relay** | Optional relay path (`relay/`) for no-shared-network scenarios; still end-to-end between devices. |
| **Pairing** | 6-digit code confirmation + certificate pinning; identity changes are detected and warned (`identity_changed`). |

## Local API and MCP

- **Local API** (General › Connections) exposes a local HTTP/WebSocket interface for scripts; documented in `docs/local-api.md`.
- **MCP server** (`tools/twindesk-mcp/`, `.mcp.json`) exposes TwinDesk tools to AI agents with permission prompts.
- **AI agents plugin** builds on this with Off/Ask/Allow per capability and a preview of the exact text/file sent.

## Code safety practices in upstream

- Renderer has `contextIsolation: true`, `sandbox: true`, `nodeIntegration` off and a strict CSP (`default-src 'self'`).
- Preload scripts expose narrow APIs (`preload-app.js`, `preload-phoneview.js`, etc.).
- Helper installers are explicit PowerShell scripts (`windows/scripts/*.ps1`), many requiring elevation.
- Unit tests cover identity, firewall, clipboard, files, KVM input, monitor, lifecycle and more (`windows/test/*.test.js`).

## Native TwinDesk protocol (v1 — TLS as of 0.3.0, not upstream-compatible)

The native app uses its own versioned protocol for native↔native links; it is **not** upstream's tdv1/tdv2/fx2 and cannot talk to Electron/phone peers yet.

- **TLS transport (v0.3.0):** every session runs over TLS 1.2/1.3 via `rustls` + `ring`. Each installation generates a self-signed certificate (`tls-cert.der`, `tls-key.der` in the profile folder). On first successful connection the client stores the SHA-256 fingerprint of the server certificate in the paired-peer record (`cert_fp`) and **rejects any later certificate mismatch** (covered by `pinned_certificate_mismatch_is_rejected`). The server still identifies peers by device ID + pairing code; client certificates are not required yet.
- **Discovery:** UDP broadcast on port `47800` (JSON `TWINDESK_NATIVE_DISCOVER_V1`).
- **Session:** TLS over TCP `47801`, newline-delimited JSON frames.
- **Pairing:** peer enables pairing and gets a random 6-digit code; the other enters `address + code`; successful pairing stores peer id/name/address/cert fingerprint.
- **Messages:** `HELLO`, `PAIR_REQ`/`PAIR_OK`/`PAIR_ERR`, `PING`/`PONG`, `CLIP`, `CLIP_IMAGE`, `DROP`, `FILE_START`/`FILE_CHUNK`/`FILE_END`, `TERMINAL_REQ`/`TERMINAL_RES`.
- **Limits:** text capped by setting; images ≤ 10 MB; output 200 KB per command; terminal remote opt-in.

> [!warning] Still a prototype
> TLS encrypts the link and pins the server certificate after first use, but there are no client certificates, no upstream-compatible handshake and no third-party security audit. Treat it as trusted-LAN software until phase 4/5 adds mutual authentication and upstream compatibility. See [[04 Migration/Risks & Open Questions]].

## Related

- `docs/protocol.md`, `docs/mesh.md`, `docs/local-api.md`, `docs/plugins.md`, `PRIVACY.md`, `SECURITY.md`
- [[04 Migration/Electron Architecture (As-Is)]]
