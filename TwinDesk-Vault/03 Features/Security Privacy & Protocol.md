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

## Native TwinDesk v0.1 protocol (new, not upstream-compatible)

The native app deliberately defines a **new, simple, versioned protocol** for native↔native links so the prototype is testable end-to-end:

- **Discovery:** UDP broadcast on port `47800 + profile offset` (default 47800), JSON `TWINDESK_NATIVE_DISCOVER_V1`.
- **Session:** TCP `47801` (default), newline-delimited JSON frames.
- **Pairing:** peer enables pairing and gets a random 6-digit code; the other enters `address + code`; successful pair stores the peer id/name/address.
- **Messages:** `HELLO`, `PAIR_REQ`/`PAIR_OK`/`PAIR_ERR`, `PING`/`PONG`, `CLIP`, `DROP`, `FILE_START`/`FILE_CHUNK`/`FILE_END` (base64 chunks).
- **Limits:** text payload capped; file size capped in v0.1; no TLS yet — it is intended for **trusted LAN testing only**.

> [!danger] Do not treat the native protocol as production-secure
> It has no TLS, no certificate pinning and no authentication beyond the pairing code. It exists to prove the native architecture and measure RAM. Upstream's TLS/tdv2/fx2 design is the target for phase 4–5; see [[04 Migration/Native Architecture (To-Be)]] and [[04 Migration/Risks & Open Questions]].

## Related

- `docs/protocol.md`, `docs/mesh.md`, `docs/local-api.md`, `docs/plugins.md`, `PRIVACY.md`, `SECURITY.md`
- [[04 Migration/Electron Architecture (As-Is)]]
