---
type: "page"
id: "general"
title: "General"
group: "System"
source: "upstream/windows/ui-general.js#L8"
native_status: "partial"
tags: ["twindesk", "page", "system"]
---

# General (`general`)

> **Group:** System · **Source:** `upstream/windows/ui-general.js` line 8 · **Native status:** `partial`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> General tab, in sections: Startup (start with Windows, received files), Appearance (the switching
> popup, the phone's wallpaper, media controls), Overview (what it shows), Network and Bluetooth,
> Permissions (firewall self-check + Fix, Bluetooth, Location) and This computer (its name, the
> helper, the virtual display driver for Extend).

## Native TwinDesk status

**Partial** — Theme, accent, UI scale (90–150%), language picker (all 18 upstream languages for navigation, page titles, page subtitles, Settings section titles, Home card headings, Keyboard, Cursor & Input, Deck and Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Mesh manager, Files, Phone, Phone Files, Photos, Phone Apps, Mirroring, Mount, Messages, Start Apps, Audio, Calls, Camera & Controller, Login & UAC, Phone unlock, iPhone/TV companion pages, Remote, About, Roadmap, Activity and Overview page labels (1393 in-page keys per language) plus localised relative timestamps, --lang override), update check + download with SHA-256 verification, Ed25519-signed manifests and auto-install (latest.json manifest, --check-update, --download-update, --gen-update-key, --sign-update, --install-update), start-with-Windows, received folder, discovery port, clipboard sync, notifications, reset, open data folder, maintenance (clear logs/history, reset Home/routing, copy profile summary, backup & restore profile, restart as administrator via UAC). App lock (PIN): 4–12 digit PIN stored as a salted SHA-256 hash, lock screen on start / after idle minutes / Ctrl+L / command palette / top-bar Lock button, `--set-pin <digits|off>` CLI, short cool-down after 5 wrong tries. Explorer “Send with TwinDesk” context menu (HKCU), `--send`/`--flick` CLI, `--firewall-cmd` firewall-rule helper and Local API `POST /v1/files/send` (queue files on the File Shelf or Flick them) work. Phone, Phone Files, Settings app-lock, Local API plugin-store, Mesh/Mesh-manager and connect/disconnect status lines and toasts are localised too (60 ui.st.* keys × 18 languages), as are the toasts of Connection, Drop, Clipboard, Terminal, ReZume, Quick Deck, Keyboard, Home, Cursor & Input, Mesh, Devices, TwinDesk Web, Notifications and Diagnostics (107 ui.toast.* keys). The Mirroring page adds H.265 (HEVC) via the pure-Rust rusty_h265 decoder, phone camera streaming and a 1280x720 virtual display on top of scrcpy 5.2. The Audio page adds sound sharing between computers (WASAPI loopback -> Opus -> TLS -> cpal) with mute and a volume slider. The web companion streams H.264 live video to the browser via WebCodecs (/screen.h264), and the Mirroring page can launch apps on the virtual display (scrcpy start_app). Plugins can run sandboxed JavaScript actions (Boa engine), and the Mesh manager can ask a remote computer to restart as administrator (UAC). Sound sharing can also send the microphone instead of the system sound (with per-computer volume sliders for received sound), the mapped mount drive auto-syncs every 15 s, and plugin store indexes can be Ed25519-signed (verified when a store public key is set; --sign-store signs an index). Plugins can also run sandboxed JavaScript (.js) actions in the pure-Rust Boa engine (log()/notify() only, loop and recursion limits). Many upstream settings (permissions, Bluetooth roles, helper/VDD installers, Tailscale, encoder) are not yet ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-general.js` (141 unique). This is the closest static equivalent of walking the page.

- General
- Start with Windows
- Change…
- Downloads
- Open
- Received files
- Show a popup when switching
- Off
- While connected
- Always
- Keep the display awake
- Lock this computer when the phone disconnects
- If the last paired phone disconnects unexpectedly, you have 15 seconds to cancel.
- Hide TwinDesk from screen shares
- Lock together
- Check again
- Fix
- Firewall
- Wake from the network
- Let the other computer wake {me}
- TwinDesk in the right-click menu
- On files and folders in File Explorer. Choose what it has:
- Send files to a device
- Share by QR code
- In Windows 11’s menu
- Import from phone
- On folders
- Capture from phone
- Share folder
- TwinDesk in Send to
- Mouse and keyboard helper
- Install
- Virtual display driver
- Bluetooth with phones
- Bluetooth with computers
- Automatic
- This computer hosts
- The phone hosts
- iPhone Bluetooth link
- Default (use the setting above)
- This iPhone’s Bluetooth link
- Connect through Tailscale
- This computer on Tailscale
- How to set it up
- Network fallback
- Turn off Bluetooth on Wi-Fi connections
- Bluetooth stability over battery
- An iPhone’s lost Bluetooth link is looked for every few seconds, here and on the iPhone. Uses more of its battery.
- Bluetooth
- For a phone or computer that isn’t on this network
- Location
- To join a phone’s or computer’s Wi-Fi Direct (Windows shows Wi-Fi networks only with it)
- Computer name
- How other computers see this one
- Show the phone’s wallpaper
- On its tile and Overview. TwinDesk on the phone reads it once wireless debugging is set up
- Restart
- UDP (tdv2)
- TCP (tdv1)
- Input protocol
- UDP moves the pointer faster. TCP works on networks that block UDP. Applies after a restart
- Hardware encoder
- Shares the screen and app windows with the graphics card. Off: in software (OpenH264), for a picture that stalls or goes black. Applies after a restart
- Prioritize performance over battery life
- Local API
- Task alerts
- Copy
- On
- Debug
- Status, logs, screenshots and diagnostics of any device
- Permissions
- Startup
- TwinDesk waits in the tray
- This computer locks when another connected computer locks, and the other way round. On each computer
- Security
- Privacy
- Screenshots, recordings and screen shares from this computer leave out every TwinDesk window, phone windows too. TwinDesk’s own Share screen leaves them out as well.
- Appearance
- When the mouse and keyboard move between devices
- Language
- Some pages are still in English. Changing the language restarts TwinDesk.
- Tutorial
- Tour of TwinDesk
- How to install TwinDesk on your other device, connect it, and what each page does.
- Show the tour
- What’s new
- What came in this version.
- Show
- Network and Bluetooth
- Right-click menu
- Tailscale
- This computer
- Connections
- Advanced
- Turned off by itself: the hardware encoder stopped sending. Software encoding (OpenH264) is in use
- Turned off by itself: the hardware encoder stopped sending. Restart to use the software encoder (OpenH264)
- Automatic screen locking is unavailable on this desktop.
- Put {cmd} before a command in a terminal, and the phone tells you when it ends. Turn on Task alerts in the phone’s Notifications
- For your own scripts here: its address and key are in {file}, and the key changes each time it starts
- Lets your own scripts on this computer send files and set the clipboard. Nothing from a browser
- Files sent to {me} from another computer or a phone, and what’s saved from a phone’s Files and Photos
- {folder} isn’t there now: Downloads meanwhile. {description}
- {folder} · {description}
- Checking…
- OK
- Needs a fix
- Changing…
- No network adapter here can wake {me}
- Its network adapter wakes {me} on a magic packet. Asks for administrator rights to change it
- Right-click files › Send to › {device} (TwinDesk)
- Shows up once a computer is paired
- Starting…
- Not running
- Running
- Installing…
- Removing…
- Installed
- Not installed
- Adds the extra screen for Share screen › Extend
- Needed for Share screen › Extend. Asks for administrator rights once
- Bluetooth is off in Windows settings
- This PC’s Bluetooth can’t do it (needs Bluetooth LE)
- Only phones on this network or a USB cable connect
- A phone nearby connects through Bluetooth; files and screens switch to Wi-Fi Direct for a moment
- This computer keeps hosting over Bluetooth; it won’t fall back to the phone, so the iPhone stays on one steady link
- The phone advertises and this computer connects to it; use this only if this computer’s Bluetooth can’t host
- Automatic: this computer hosts when its Bluetooth can, and the phone hosts otherwise
- For {name} only. Default follows the setting above
- this iPhone
- When the Wi-Fi drops, the phone makes a Wi-Fi Direct link and this computer joins it, so screens, sound and files go on. Back on the usual Wi-Fi when the phone sees it again
- Off: when the Wi-Fi drops, the session goes on through Bluetooth only
- Off: only this network, Bluetooth and the cable
- When the other device isn’t on this network, TwinDesk tries its Tailscale address
- Not on Tailscale now
- Bluetooth stays on beside the Wi-Fi, the way back if it drops
- Off now: the session is on the same Wi-Fi. Bluetooth comes back when it ends
- On the same Wi-Fi network (not Wi-Fi Direct), Bluetooth goes off until the session ends. With a computer, phones can’t find this one meanwhile
- Only computers on this network connect
- A computer nearby connects through Bluetooth; files and screens switch to Wi-Fi Direct for a moment
- Not supported
- Unknown

## IPC / bridge calls used

`checkFirewall`, `chooseReceivedFolder`, `copyText`, `fixFirewall`, `installVdd`, `netLocation`, `openBluetoothSettings`, `openReceivedFolder`, `relaunch`, `resetReceivedFolder`, `setApp`, `setEncoder`, `setLanguage`, `setLook`, `setMenu`, `setNet`, `setPhone`, `setProximityLock`, `setStartup`, `setWake`

## Source

- `upstream/windows/ui-general.js` (registration at line 8)

## Related

- [[02 UI/Pages/general - General|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
