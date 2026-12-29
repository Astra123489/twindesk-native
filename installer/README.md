# TwinDesk Native — installer & packaging

The native app ships as a single ~6 MB executable; there is no Electron runtime, no Node
and no background service to register.

## Build a release

```text
cd native
cargo build --release --offline
cd ..
python tools/package_release.py --notes "Short release notes"
```

`tools/package_release.py` writes to `dist/` (ignored by git):

| Output | What it is |
|---|---|
| `dist/twindesk-native-<version>/` | Portable folder: `twindesk-native.exe`, `LICENSE`, `THIRD_PARTY_NOTICES`, `README.md`, `VERSION.txt` |
| `dist/twindesk-native-<version>-windows-x64.zip` | The same folder zipped for sharing |
| `dist/latest.json` | Update manifest (`version`, `url`, `notes`, `published`) read by **Settings → Updates** and `--check-update` |

## Install per user

```text
powershell -ExecutionPolicy Bypass -File installer\install.ps1
powershell -ExecutionPolicy Bypass -File installer\install.ps1 -Autostart
powershell -ExecutionPolicy Bypass -File installer\install.ps1 -Uninstall
```

- Copies the exe into `%LOCALAPPDATA%\Programs\TwinDeskNative`.
- Adds a Start Menu shortcut; `-Autostart` adds an `HKCU\...\Run` entry with `--hidden`.
- `-Uninstall` removes the shortcut, autostart entry and program folder; profile data in
  `%APPDATA%\TwinDeskNative` is kept.
- The binary is **unsigned**, so SmartScreen shows "More info → Run anyway" on first launch.

## Update check

Point **Settings → Updates → Update manifest URL** at a `latest.json` (an `http://` URL on
your LAN, a `file://` URL or a local path) and press **Check now**, or run:

```text
twindesk-native.exe --check-update http://192.168.1.10:8000/latest.json
```

Exit codes: `0` up to date, `3` newer version available, `1` error. HTTPS URLs are not
fetched in-app yet — the release URL opens in the default browser. Silent download/install,
signed manifests and delta updates are not implemented.
