# Versioning policy

TwinDesk Native uses `0.MINOR.PATCH` while it is pre-1.0 (parity incomplete). Versions are bumped **only for shipped releases that matter**, not for every small edit.

## Bump rules

| Bump | When | Examples |
|---|---|---|
| **MAJOR** (`1.0.0`, `2.0.0`) | Breaking compatibility or a product milestone | `1.0.0` only when the parity matrix has no `planned` pages and the core flows are verified against real peers |
| **MINOR** (`0.8.0`, `0.9.0`) | A meaningful feature batch or new capability/protocol/page | TLS transport (`0.3.0`), Web companion (`0.4.0`), two-way Drive sync (`0.6.0`), simultaneous Mesh, scrcpy mirroring, ANCS |
| **PATCH** (`0.7.3`) | Fixes, small UX improvements, maintenance, docs; several small items may be batched into one patch | search filters, extra buttons, quick actions, Web counters |

## Current line

- **0.88.1** — patch release (Batch CW: scrcpy handshake fixed and verified on a real Xiaomi Pad 6 / Android 14 — dummy byte → control socket → device name → codec metadata order, handshake retry because adb forward accepts before the device socket listens, server stderr drained and reported on failure, full cleanup on error; two `#[ignore]` live-device smoke tests (`scrcpy_live_device_smoke`, `phone_stream_live_device_smoke`); 151 tests + 2 live tests).
- **0.91.0** — current minor release (Batch DB: sound sharing between computers — captures what this computer is playing with WASAPI loopback (`wasapi` crate, 48 kHz stereo float32 via autoconvert), encodes it as Opus (96 kb/s, 20 ms frames, `audiopus`) in a dedicated thread and streams it over the encrypted peer session as `Wire::AudioFrame`; the receiving side decodes the packets and plays them through `cpal` on its default output device; new Sound sharing card on the Audio page with two toggles (share this computer's sound / play the other computer's sound), live packet counters and error line; 9 new labels × 18 languages (1270 keys); 158 tests + 7 live-device tests).
- **0.89.2** — patch release (Batch CZ: localisation sweep — inline status lines and toasts of the Phone, Phone Files, Settings app-lock, Local API plugin store, Mesh / Mesh manager and connect/disconnect flows are translated into all 18 languages: 60 new `ui.st.*` keys (1255 in-page keys × 18), a `trf()` placeholder helper plus `t()` / `tf()` on the app, updated Settings → Language subtitle; 154 tests + 4 live-device tests).
- **0.89.0** — minor release (Batch CX: phone audio — when scrcpy mirroring runs with audio enabled, the scrcpy audio socket streams Opus packets (48 kHz stereo) that are decoded here with libopus (`audiopus`) and played on this computer's default output device through `cpal`; toggle on the Mirroring page, session status shows the output device, live-verified on a Xiaomi Pad 6 / Android 14 (13 Opus packets in under 2 s, sink `CABLE Input (VB-Audio Virtual Cable) 48000 Hz 2 ch`); `native/.cargo/config.toml` sets `CMAKE_POLICY_VERSION_MINIMUM=3.5` so libopus builds with CMake 4.x; 2 new labels × 18 languages; 154 tests + 3 live-device tests).
- **0.90.0** — minor release (Batch DA: scrcpy server upgraded 2.7 → 5.2 (734 KB bundled jar) with the v5.x protocol (4-byte codec id then 12-byte session metadata after the device name; frame-header flags are now bit 62 = config and bit 61 = key frame), **H.265 / HEVC** mirroring decoded by the pure-Rust `rusty_h265` decoder (new `services/h265.rs`, Apache-2.0, no C), **phone camera** as a video source (`video_source=camera`) and a **1280×720 virtual display** (`new_display`), all on the Mirroring page with an H.265 toggle; live-verified on a Xiaomi Pad 6 (Android 14): H.265 500×800 12 frames, camera 800×600 8 frames, virtual display 800×450 10 frames, audio 11 Opus packets, control messages accepted; 6 new labels × 18 languages (1261 keys); 155 tests + 7 live-device tests).
- **0.89.1** — patch release (Batch CY: ADB live-verification pass on a Xiaomi Pad 6 / Android 14 — `list_dir` now appends a trailing slash so symlinked folders like `/sdcard` list their contents instead of a single `/sdcard -> …` line, hidden entries such as `.trashed-*` photos are skipped, the SMS query no longer passes `--limit` (Android 14's `content query` prints its usage text instead) and the 200-row cap moved into the parser, empty SMS/call-log output (`No result found.`) now reads as "No messages/calls" instead of "access denied", `content query` usage errors surface verbatim; new ignored live test `adb_live_device_pass` covering device info, screencap, listing, push/pull/rename/remove, folder send, mount pull, app list/launch/force-stop, notifications, SMS and call-log queries; 2 new labels × 18 languages; 154 tests + 4 live-device tests).
- **0.88.0** — Batch CV: scrcpy server protocol v2.7 — bundled 70 KB server pushed over ADB, adb forward tunnel, hardware-encoded H.264 video stream into OpenH264, scrcpy control socket with touch/scroll/keycode/text messages, real touch drag + two-finger pinch + wheel scroll on the Mirroring page; 4 new labels × 18 languages; 151 tests).
- **0.87.0** — Batch CU: in-app H.264 phone mirroring — Android `screenrecord --output-format=h264` over ADB, Annex-B access-unit splitter, OpenH264 decoder into a live texture on the Mirroring page with auto-restart and tap-to-tap; 4 new labels × 18 languages; 148 tests).
- **0.86.0** — Batch CT: H.264 screen streaming with the OpenH264 crate (bundled source, zero frame delay): opt-in 10 fps 960×540 ~800 kb/s stream over the existing TLS session, encoder worker, decoder on the receiving side into the remote viewer, H.264/PNG badge, new `Wire::VideoFrame`; 143 tests).
- **0.85.1** — Batch CS: accessibility pass — keyboard focus rings on custom buttons/toggles, Space/Enter activation, larger-buttons-and-hit-targets setting in Settings; status lines of the newest pages localised; 9 new labels × 18 languages; 139 tests).
- **0.85.0** — Batch CR: in-app SMS conversations with reply, XInput gamepad forwarding over the tdv2 UDP lane, built-in SMB share manager, manifest script plugins with two-step confirmation, edge handoff over the UDP lane; 5 new labels × 18 languages; 139 tests).
- **0.84.0** — Batch CQ: Android overview page (ADB phone info, auto-rotate, brightness, lock, settings shortcuts) and seven companion pages for iPhone and TV (overview pages with TwinDesk Web QR/URL + links, honest ANCS/calls/apps/mirroring/messages pages); the last eight `planned` catalogued pages now have native pages — page parity 5 working / 41 partial / 0 planned; 43 new labels × 18 languages; 130 tests).
- **0.83.0** — Batch CP: Audio, Calls, Camera & Controller, Login & UAC and Phone unlock pages — test tone, ADB call log + dialer shortcut, camera list + Camera app, integrity readout + lock + restart elevated, wake/swipe/PIN unlock; five catalogued pages planned → partial; 61 new labels × 18 languages; 129 tests).
- **0.82.0** — Batch CO: Mount, Messages and Start Apps pages — ADB mirror folder + `subst` drive letter mapping, open the phone's SMS app prefilled + read the inbox over ADB, Start menu shortcut launcher with search; three catalogued pages planned → partial; 44 new labels × 18 languages; 125 tests).
- **0.81.0** — Batch CN: Photos, Phone Apps and Mirroring pages (ADB photo/video browse + thumbnail preview + Copy to PC / Copy all new, phone app list/search/launch/stop/uninstall + scrcpy window, live snapshot mirroring with tap/keys/swipes/text + scrcpy window; 31 new labels × 18 languages; 121 tests).
- **Next expected minor:** `0.8.0` for the first substantive Batch D/E item (e.g., simultaneous multi-peer Mesh or real Android scrcpy/ANCS bridge). Small fixes ship as patch releases (e.g. `0.7.3`) only when batched.
- **1.0.0** — reserved for complete parity: no `planned` rows in `TwinDesk-Vault/04 Migration/Parity Matrix.md`, plus end-to-end verification against real devices.

## Rules of thumb

1. If the release only fixes or polishes existing features → **PATCH**.
2. If it adds a capability a user would notice as a new feature area, or changes the protocol/storage in a compatible way → **MINOR**.
3. If it breaks stored data or protocol compatibility, or reaches full parity → **MAJOR**.
4. Don't bump the version for docs-only or vault-only commits; bump when a new binary is built and pushed.
5. Batch small changes: one version per meaningful release, not one per change.

## Where the version lives

- `native/Cargo.toml` (`version`)
- `native/src/pages/roadmap.rs` (`vX.Y.Z · NATIVE CORE` badge and phase notes)
- `reports/*.md`, `README.md`, `TwinDesk-Vault/00 Start Here.md`, `Progress.md`
- Keep them in sync with `tools/update_progress.py` and the build/push batch.
