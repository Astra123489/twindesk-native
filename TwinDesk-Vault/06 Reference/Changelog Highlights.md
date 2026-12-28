---
type: reference
tags: ["twindesk", "reference", "changelog"]
---

# Changelog Highlights

The upstream `CHANGELOG.md` is 158 KB and covers every release with links to illustrated release notes. This note records the themes of the recent 3.6.x line that matter most for the migration.

## 3.6.3 (current Windows package)

- Flick edge glow/bend animation on Android and iPhone; Flick starts as the photo reaches the edge.
- Every Flick animation has its own opening portal at the edge (plugin 1.2.0).
- iPhone/iPad save received pictures and videos to Photos (on by default).
- iPhone Duo and folding-phone layouts (Galaxy Z Fold etc.).
- Fixes: screen sharing to Android over Tailscale, Linux Wi-Fi names with backslashes, input methods started after TwinDesk, shared-folder creation messages, mesh manager biometric choice, iPhone history restart, Windows duplicate computer names in Send to, domain firewall check, Android address/beta ordering.

## 3.6.2

- Flick animation chosen on the computer plays on phones too; animations for dragged files; plugin pages as phone tabs; Modules tab in phone settings; iPhone Home connection animation; Customize Home only from link/`Ctrl+E`; new icons; simpler Flick drag.

## 3.6 line themes

- **Flick** matured into a first-class cross-device interaction with animations, shelf, phone and web support.
- **Plugin pages on phones and web**, plugin tabs, Notchie/AI agents/automations expansion.
- **Home customization** on all platforms and per-device arrangements.
- **TwinDesk Web** and iPhone/iPad no-install path strengthened.
- **Mesh** and **multi-device** refinements; **Professional** Full KVM/Login & UAC and biometric unlock.
- Performance work: tdv2/fx2, quiet links, fewer redraws on iPhone, hardware video.

## Installed build vs repository

| | Installed on this PC | Upstream clone |
|---|---|---|
| Version | 3.5.1 | 3.6.3 (`windows/package.json`) |
| Electron | 44.10.1 | `^44.10.1` |
| Source location | `C:\Program Files\TwinDesk\resources\app` (unpacked) | `upstream/` |

The vault and native catalog are built from the **repository 3.6.3**; the RAM baseline was measured on the **installed 3.5.1** because that is what is running on this PC. Newer versions are unlikely to use less RAM.

## Related

- [[05 Benchmarks/Electron Baseline]]
- [[06 Reference/Source Map]]
