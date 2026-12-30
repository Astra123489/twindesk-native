# TwinDesk Native v0.106.0

**The real TwinDesk for Android app now pairs directly with TwinDesk Native.**

v0.105.0 shipped the real Kotlin/Compose TwinDesk Android APKs alongside the desktop release, but they spoke upstream's LAN protocol while the Rust desktop spoke a different one. This release closes that gap: TwinDesk Native now implements the upstream discovery, WSS transport and SAS numeric pairing protocol, so the standard and full TwinDesk Android APKs can discover this PC, pair with it and exchange clipboard, notifications, Drop messages and phone info directly — no Electron desktop required.

## Downloads

| Asset | Size | What it is |
|---|---:|---|
| `TwinDeskNative-Setup-0.106.0.exe` | 17.5 MB | **Windows 10/11 x64 installer** — per-user, no admin. Existing 0.105.0 installs update automatically on launch. |
| `twindesk-native-0.106.0-full-windows-x64.zip` | 7.5 MB | Portable full edition; also the payload automatic updates download. |
| `twindesk-native-0.106.0-lite-windows-x64.zip` | 7.4 MB | Portable lite edition: single exe + VERSION.txt. |
| `TwinDesk-Android-3.6.3.apk` | 31.0 MB | **TwinDesk for Android (standard)** for phones and tablets (Android 10+). |
| `TwinDesk-Android-3.6.3-full.apk` | 31.1 MB | **TwinDesk for Android (full)** with notification mirroring, Messages/SMS and mouse/keyboard without ADB. |
| `TwinDeskCompanion-0.105.0.apk` | 17 KB | Optional lightweight bridge to the Rust phone hub on port 47830. |
| `latest.json` / `SHA256SUMS.txt` | — | Ed25519-signed update manifest and SHA-256 checksums. |

## Pair TwinDesk for Android with TwinDesk Native

1. Install `TwinDesk-Android-3.6.3.apk` (or `-full.apk`) on the phone or tablet and allow installation from this source.
2. On the PC, open **Connection → TwinDesk for Android** and keep the Android bridge on (on by default). The PC broadcasts upstream discovery beacons on UDP 47801 and listens for TLS WebSocket sessions on port 47840 (advertised in the beacon, so it does not conflict with Electron TwinDesk's 47800).
3. In the Android app's setup/nearby list, select this PC and compare the **6-digit SAS code** shown on both screens. Click **Allow** on the PC (or Deny).
4. Once connected: clipboard text syncs both ways, phone notifications appear in the PC's Notifications page and as Windows toasts, Drop messages sync with the native Drop chat, and phone model/battery are recorded in Activity. Paired devices are listed under **Connection → TwinDesk for Android** with a Forget button.

## What the bridge implements

- **UDP 47801 discovery** (`SO_REUSEADDR` on Windows so Electron and native can coexist): `beacon` (role `host`, 64-hex cert fingerprint, advertised WSS port) and `probe` → unicast beacon reply.
- **TLS WebSocket server** (rustls + RFC 6455 text JSON frames, masked client frames, ping/pong, continuation frames), reusing the installation's pinned-identity self-signed certificate.
- **SAS numeric pairing** (`pair.start` / `pair.nonce` / `pair.reveal` / `pair.confirm` / `pair.ok`) with commit verification and upstream's `sha256("macshare-sas-v1" || fp || nw || nm) % 1_000_000` code, plus persistent paired-device tokens (`upstream_paired.json`, SHA-256 token hashes).
- **Session**: `hello` / `welcome` with `rc:1`, `ping` / `pong`, `bye`, `clip.policy`, `notif.policy`, `hub.policy`, `clip`, `clip.request`, `clip.queue`, `notif`, `drop.hi`, `drop.msgs`, `drop.msg`, `drop.who`, `phone.info`; unknown upstream message types are ignored gracefully.

## Honest limits

- This first bridge covers discovery, pairing and the core clipboard / notification / Drop / phone-info surfaces. Upstream's larger features (file transfers, screen/mirroring streams, remote input, SMS/Calls/Photos hub, WebDAV folder share, Bluetooth LE, mesh) use additional upstream message families and are not implemented by the Rust bridge yet; they remain available in the Android app when paired with Electron TwinDesk.
- Protocol-level tests: 193 passed, 0 failed, 13 ignored live-device tests, zero warnings — including an end-to-end test that runs a real TLS WebSocket guest through SAS pairing, `hello`/`welcome`, clipboard delivery and ping/pong. Live pairing on a physical phone is not yet verified in this workspace.
- Auto-update verifies the Ed25519 manifest signature and the full zip's SHA-256 before replacing `twindesk-native.exe` and restarting.
