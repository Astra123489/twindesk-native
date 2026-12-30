# TwinDesk Native installer

`installer/` is a tiny Rust crate that builds a **per-user installer** (no administrator rights):

    cargo build --release --offline --manifest-path installer/Cargo.toml
    copy installer\target\release\twindesk-setup.exe dist\TwinDeskNative-Setup-<version>.exe

What it does when run:

- copies the embedded `twindesk-native.exe` (built first in `native/target/release`) to `%LOCALAPPDATA%\Programs\TwinDesk Native\`
- creates **Desktop** and **Start Menu** shortcuts (plus "Uninstall TwinDesk Native")
- registers an "Apps & features" uninstall entry under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\TwinDeskNative`
- launches the app unless `--no-launch` / `--silent` is passed

Flags: `--silent` (no message boxes, no launch), `--no-launch`, `--uninstall` (removes shortcuts, registry entry and files).
