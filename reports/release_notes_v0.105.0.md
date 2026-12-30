# TwinDesk Native v0.105.0

**Aether UI parity, Electron-style tray, taskbar icon, automatic updates from GitHub Releases, and the real TwinDesk for Android APKs.**

This is the first public GitHub release of TwinDesk Native: a low-RAM, single-process Rust/egui replacement for the Electron TwinDesk desktop app (installed Electron 3.5.1 baseline: 895.6 MB working set / 8 processes; native: ~74–82 MB / 1 process).

## Downloads

| Asset | Size | What it is |
|---|---:|---|
| `TwinDeskNative-Setup-0.105.0.exe` | 17.6 MB | **Windows 10/11 x64 installer** — per-user, no admin. Installs to `%LOCALAPPDATA%\Programs\TwinDesk Native`, creates Desktop + Start Menu shortcuts and an uninstall entry. |
| `twindesk-native-0.105.0-full-windows-x64.zip` | 7.4 MB | Portable full edition: exe, LICENSE, THIRD_PARTY_NOTICES, README, installer sources. Also the payload automatic updates download. |
| `twindesk-native-0.105.0-lite-windows-x64.zip` | 7.4 MB | Portable lite edition: single exe + VERSION.txt. |
| `TwinDesk-Android-3.6.3.apk` | 31.0 MB | **TwinDesk for Android (standard)** — the real Kotlin/Compose Android app for phones and tablets (Android 10+): discovery, pairing, clipboard, Drop, files, remote screen/control, mirroring, Deck, Media, Mesh and more. |
| `TwinDesk-Android-3.6.3-full.apk` | 31.1 MB | **TwinDesk for Android (full)** — same app with notification mirroring, Messages/SMS and mouse/keyboard control without ADB. |
| `TwinDeskCompanion-0.105.0.apk` | 17 KB | Optional lightweight companion for TwinDesk Native's TLS phone hub (notifications + SMS only). |
| `latest.json` | — | Ed25519-signed update manifest (version, URL, SHA-256). |
| `SHA256SUMS.txt` | — | Checksums for all assets. |

## Install

1. **Windows:** run `TwinDeskNative-Setup-0.105.0.exe`. No administrator rights are needed. After that, **updates install themselves**: on every launch the app reads the latest release manifest, verifies its Ed25519 signature, downloads the newer full zip, verifies SHA-256, swaps `twindesk-native.exe` and restarts. You can disable or repoint this in **Settings → Updates**.
2. **Android phone / tablet:** install `TwinDesk-Android-3.6.3.apk` (`adb install -r TwinDesk-Android-3.6.3.apk` or copy to the device and allow install from this source), then pair from the app's setup flow on the same LAN. That is the full **TwinDesk for Android** app (`com.twindesk.android`, version 3.6.3, minSdk 29), built from the vendored `upstream/android` Gradle/Kotlin sources (`python tools/build_android.py`) and signed with the Android debug key.
   - **Protocol note:** the Android app speaks TwinDesk's upstream LAN protocol (UDP 47801 + TLS 47800), so it pairs with the installed Electron TwinDesk desktop today. The Rust desktop's phone hub on port 47830 uses a different protocol and pairs with the optional `TwinDeskCompanion-0.105.0.apk`; to use the full Android app with TwinDesk Native, open **Android overview → Phone hub**, create a 6-digit code and enter `ip:47830` in TwinDesk Companion. On Xiaomi/MIUI tablets also allow autostart for notification forwarding.

## Highlights

### Aether UI parity — complete (7/7 UI items, 26 pts)
- **Variation A — Aether Dark (Electron-faithful)** applied across the whole app: OKLCH accent derivation (readable accent text, pastel primary with dark ink, switch fill, 20 % selection tint), accent-tinted 20 px cards, light + dark themes, six accent presets, default purple.
- **Shell:** 220 px sidebar with 26 px Electron glass-tile icons, 35 px/14 px nav rows, 18 px brand name + MESH pill, quiet RAM meter, no top bar, 28 px page padding / 864 px inner column, 24 px title + header search pill (`Ctrl K`).
- **Controls:** 28 px pill buttons (secondary / pastel primary / link / disabled), chips, round segmented controls, 38×22 switches, 5 px progress bars, neutral notes with round sign, Aether fields and focus rings.
- **Home:** Electron-style device card (painted monitor, status, pill actions, Address/Link/TwinDesk/Memory facts) and a 4-column quick-action tile grid.
- **Settings:** Electron General layout with 206 px in-page section nav and one open card — Appearance (default), Behaviour, Network, Language, Folders & data, Updates, Maintenance, App lock.
- **Core pages:** Connection section nav, File Sharing pill tabs (Send & receive / TwinDesk Drive / Shared folders / QR share / SMB), Drop chat layout, centred Clipboard/Notifications/Activity states.
- **Device pages:** Audio two-card layout, Camera/Controller tabs, Phone hero, Mirroring dark stage, empty states for Photos/Calls/Android overview/Messages.
- **Remaining pages:** About hero, Terminal console panes, Mesh/Mesh manager/ReZume/Roadmap/Diagnostics/Login & UAC/companion pages under the Aether shell.
- **Verification:** all 47 pages captured in EN and DE at 1200×800 (94 screenshots).

### Tray icon and dynamic context menu
- Electron's `tray.ico` / `tray-connected.ico`, tooltip `TwinDesk: Not connected` / `TwinDesk: Connected to <name>`, left-click restores the window.
- **Not connected:** status (+ pairing code), `Connect To ▸` (nearby devices, Connect by Address…, Look Again), `File Shelf`, `Open TwinDesk…`, `Quit TwinDesk`.
- **Connected:** Cursor Sharing, then `Mouse and Keyboard ▸`, `Screen ▸`, `Clipboard and Sound ▸`, `Files ▸`, `Connection ▸` (Disconnect, Connect To, Pairing Mode), plus File Shelf / Open / Quit. Every checkbox and action performs the real native operation.

### Taskbar icon
- The executable now embeds the **dark TwinDesk app mark** (`assets/icon.ico`, 16–256 px frames) as a Windows icon resource, so the taskbar, Alt-Tab and Explorer show TwinDesk instead of the generic Windows executable icon.

### Automatic updates from GitHub Releases
- New HTTPS client (rustls + webpki roots, redirect + chunked decoding) so the app fetches GitHub release assets directly.
- Default feed: `https://github.com/Astra123489/twindesk-native/releases/latest/download/latest.json`; manifests are Ed25519-signed and payloads SHA-256 verified.
- Startup check is on by default and automatically downloads and installs newer releases, then restarts. Existing profiles are migrated once to the GitHub feed + auto-update on.

### TwinDesk for Android
- `TwinDesk-Android-3.6.3.apk` (standard) and `TwinDesk-Android-3.6.3-full.apk` (full): real Kotlin/Compose TwinDesk Android app, built with Gradle 9.8.1 / AGP 9.4.1 from `upstream/android`, minSdk 29, targetSdk 36, signed with the Android debug key.
- `TwinDeskCompanion-0.105.0.apk` (minSdk 26, targetSdk 34) stays available as an optional 17 KB bridge to the Rust desktop's TLS phone hub (notification forwarding and SMS).

## Verification

- `cargo test`: **187 passed, 0 failed, 13 ignored live-device tests**, zero warnings.
- Honest progress: **34/43 punch-list items closed, 91 %**, Phase 2 at 100 % (done).
- Remaining 9 open items are blocked on hardware/drivers/a system service/a SIM phone/Bluetooth/Apple tooling (phone camera webcam driver, WinFsp live mount, remote login/UAC KVM service, real SMS delivery on a SIM phone, Bluetooth HFP, iOS signing/ANCS/iMessage/AirPlay).

## Notes and honest limits

- egui is not Chromium: layout, colours and states are matched by custom painting, not pixel-identical DOM/CSS.
- Some native-only content stays where Electron has no direct equivalent (Home has 18 quick actions instead of 4 tiles; Settings has no Permissions/Tutorial/Advanced sections; phone pages show empty states without an attached ADB device).
- Auto-update replaces `twindesk-native.exe` and restarts; the uninstaller entry/shortcuts are untouched. If the app is run from a location it cannot write to, the update reports an error instead of installing.
