#!/usr/bin/env python3
"""Generate the Obsidian TwinDesk vault from vault_data/inventory.json."""
from __future__ import annotations
import json
import os
import re
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VAULT = os.path.join(ROOT, "TwinDesk-Vault")
INV = json.load(open(os.path.join(ROOT, "vault_data", "inventory.json"), encoding="utf-8"))

# Native TwinDesk v0.1 coverage. Keep in sync with native/src/parity.rs.
STATUS = {
    "ancs-home": ("partial", "Native iPhone home page: honest companion page — links to TwinDesk iPhone, Notifications and Calls plus a clear note that ANCS over Bluetooth (recent calls, latest messages, iPhone shortcuts) needs a paired iPhone and the iOS companion app."),
    "ios-papps": ("partial", "Native Share apps page: honest companion page — links to Start Apps, Phone Apps and TwinDesk iPhone and a clear note that opening this computer's apps on an iPhone/iPad, app selection and picture quality are not ported."),
    "ios-calls": ("partial", "Native iPhone calls page: honest companion page — links to Calls (Android over ADB) and TwinDesk iPhone; answering/placing calls with a paired iPhone over Bluetooth, ANCS call notifications and contact sync are not ported."),
    "ios-overview": ("partial", "Native iPhone overview page: QR code + copy/open URL to join an iPhone or iPad through TwinDesk Web, links to TwinDesk iPhone, Remote and TwinDesk Web; storage/battery/network readouts, latency, disconnect and the iOS companion app are not ported."),
    "android-overview": ("partial", "Native Android overview page: phone info over ADB (model/Android/battery), auto-rotate readout and toggle (settings put system accelerometer_rotation), screen brightness setter (0–255), screen off/lock (keyevent 26) and shortcuts to Wi-Fi, Bluetooth, mobile-data and main settings. Torch/DND/hotspot/battery-saver switches need secure-settings permission or the phone app."),
    "tv-overview": ("partial", "Native TV overview page: QR code + copy/open URL to open TwinDesk Web on a TV browser, links to TwinDesk Web, File Sharing and Drop; screen sharing to the TV, sending files to Downloads › TwinDesk, latency and disconnect are not ported."),
    "ios-mirror": ("partial", "Native iPhone mirroring page: honest companion page — links to Mirroring (Android over ADB), Remote and TwinDesk iPhone; mirroring the iPhone/iPad screen here, picture quality presets and sound are not ported."),
    "ios-messages": ("partial", "Native iPhone messages page: honest companion page — links to Messages (Android over ADB), Drop and TwinDesk iPhone; reading/sending SMS and iMessage through the iPhone, conversations and backups are not ported."),
    "audio": ("partial", "Native Audio page: plays a short test tone on this computer's default output to check the speakers; sound sharing between computers: captures what this computer is playing with WASAPI loopback, encodes it as Opus (48 kHz stereo, 20 ms frames, 96 kb/s) and streams it over the encrypted peer session (Wire::AudioFrame), and plays the other computer's shared sound on this computer's default output device through cpal, with two toggles, a mute toggle, a 0-100% volume slider, live packet counters and an error line on the Audio page. A third toggle shares the default microphone (cpal input, any format, mapped to stereo 48 kHz) as Opus over the same channel instead of the computer's sound. Shared sound has per-computer volume sliders (0% mutes that computer; combined with the global volume) for every computer whose sound was heard. Sending computer sound to the phone remains."),
    "calls": ("partial", "Native Calls page: reads the phone's call log over ADB (content query content://call_log/calls, incoming/outgoing/missed glyphs, duration, clear notice when Android denies access, empty log reads as empty rather than denied — verified live on a Xiaomi Pad 6 / Android 14) and opens the phone's dialer with a number prefilled (am start DIAL tel:). Answering/placing calls over Bluetooth, call notifications and contact sync remain."),
    "camera": ("partial", "Native Camera & Controller page: lists cameras on this computer (PowerShell Get-PnpDevice -Class Camera), Refresh, and opens the Windows Camera app; sharing this camera, viewing another device's camera and gamepad/controller mapping remain."),
    "fullkvm": ("partial", "Native Login & UAC page: shows whether this session runs as administrator (whoami /groups integrity level), locks this computer (LockWorkStation) and restarts elevated through UAC; typing at the Windows login screen, answering UAC prompts remotely and secure-desktop capture/input remain."),
    "biounlock": ("partial", "Native Phone unlock page: wakes the phone and sends the unlock swipe (ADB keyevent/swipe), types a digits-only PIN and presses Enter over ADB; biometric unlock from the PC, trusted-device keep-unlocked and remote lock remain."),
    "apps": ("partial", "Native Start Apps page: lists Start menu shortcuts from the all-users and per-user Start Menu Programs folders (recursive .lnk scan with uninstall/readme noise filtered, deduplicated by name), live search, count badge, Refresh, Open (launches through the shell) and Show in folder. Apps from the other computer in their own windows, app sharing and Start/taskbar pinning remain."),
    "mount": ("partial", "Native Mount page: mirror a phone folder over ADB into a local folder (per-file pull that overwrites earlier copies, Sync mirror now) and map a drive letter to the copy with subst (Map drive letter / Unmap drive, live mapped badge parsed from subst output, C refused). While the drive is mapped a background worker re-syncs every 15 s, pulling only files that are missing locally or have a different size, and the page shows how many files were updated. A true filesystem driver mount of phone storage remains."),
    "messages": ("partial", "Native Messages page: open the phone's SMS app with number and text prefilled (am start SENDTO + sms_body), read the phone's messages over ADB (content query content://sms, comma-safe body parsing, date/type fields) as a conversation list with newest-first threads, open a thread to read it in order (→ sent, ← received) and reply from the thread box; a clear notice appears when Android denies access and an empty inbox reads as empty rather than denied (verified live on a Xiaomi Pad 6 / Android 14; the 200-row cap is applied when parsing because Android 14's content query rejects --limit), plus a Drop shortcut. True in-app sending without the phone's messaging app, MMS and backups remain."),
    "media": ("partial", "Native Photos page: browse phone photos and videos over ADB (folder bar defaulting to /sdcard/DCIM/Camera, Refresh, Up, photo/video counts), preview images as thumbnails, Copy to PC, Copy all new (skips files already in Received) and Open folder; copies land in the transfer list and activity log. In-app video playback, HEIC previews and automatic backup remain."),
    "papps": ("partial", "Native Phone Apps page: list installed packages (adb pm list packages -3), search, launch on the phone, force-stop, uninstall with confirmation, and open the phone in an external scrcpy window; status line with results. Per-app isolated windows, app icons and app sharing with other computers remain."),
    "mirror": ("partial", "Native Mirroring page: live ADB snapshot preview (~1 fps, Start/Stop), tap the preview to tap the phone, Back/Home/Recent/Power keys, swipes and typed text, plus an external scrcpy window button. Scrcpy server protocol v5.2 (bundled 734 KB server jar, Apache-2.0): hardware-encoded H.264 or H.265 (HEVC, decoded with the pure-Rust rusty_h265 decoder) from the phone's screen, camera (video_source=camera) or a new 1280x720 virtual display (new_display), device metadata, and real touch drag + two-finger pinch on the picture plus wheel scroll through scrcpy control messages (touch/scroll/keycode/text); a Launch app field sends the start-app control message so apps open on the virtual display (or the phone screen); a session pushes the server once, forwards a port and cleans up on stop. Phone audio is in as well: when enabled, the scrcpy audio socket streams Opus packets (48 kHz stereo) that are decoded here with libopus (audiopus crate) and played on this computer's default output device through cpal; the toggle is on the Mirroring page and the session status names the output device. In-app H.264 stream via Android's built-in screenrecord remains as a no-push fallback. Verified live on a Xiaomi Pad 6 (Android 14): H.264 500x800, H.265 500x800, camera 800x600, virtual display 800x450, 13 Opus packets in under 2 s."),
    "remote": ("partial", "Native Remote page: scan a QR code (or copy/open the URL) to open TwinDesk Web on a phone and use its Touchpad + Remote control section as this computer's touchpad and keyboard — slide/tap/drag/right-click, on-screen keys, typed text and click-to-left-click on the live screen snapshot, with the remote-control permission hint and TwinDesk Web on/off state. The TwinDesk phone app remote, gamepad emulation (Xbox 360 / DualShock 4) and a dedicated phone-side remote page remain."),
    "meshmgr": ("partial", "Native Mesh manager page: this computer can opt in (off by default) to let paired computers connected over the encrypted peer session lock (LockWorkStation), sleep (SetSuspendState), restart or shut down it — every request is checked against the switch and announced in notifications and activity; the page lists connected computers with Lock / Sleep / Restart / Shut down / Restart as admin buttons (the last asks the remote computer to relaunch elevated, UAC prompt there), two-step confirmation, request ids and replies, plus recent mesh/connection events. Per-computer consent prompts, biometric unlock and remote wake remain."),
    "pfiles": ("working", "Native Phone Files page: two-pane two-way file manager — phone storage over ADB on the left (path bar, Browse/Up, new folder, inline rename, two-step delete, Copy to PC, Open folder, Send folder… into the current phone folder) and a folder on this computer on the right (path bar, Open/Up, new folder, inline rename, delete files with confirmation, Send to phone, Open folder). Copies are recorded in the transfer list and activity log. Page labels in all 18 languages."),
    "overview": ("working", "Native Overview page: this computer card (name, ip:port, profile), desk counters (paired, nearby, clipboard items, notifications, transfers, activity events), connected computers with live uptime, routed channel badges (files, terminal, input, Drive) and Disconnect, quick jumps to Files, Drop, Screen, Activity, Connection and Devices, and the six newest activity events with an Open Activity button. Page labels in all 18 languages."),
    "activity": ("working", "Native Activity page: one timeline of everything TwinDesk did on this profile (clipboard, files, Drop, notifications, phone, ReZume, screen, mesh, terminal, API, updates, security; newest first) with 9 kind filters, live text search, Copy list / Copy shown, CSV export and a two-step Clear activity. Page labels in all 18 languages."),
    "explore": ("working", "Catalog page implemented natively; content is generated from the upstream inventory. Page labels (badges, filters, status words, empty state, footer) translated into all 18 languages, and relative timestamps are localised everywhere in the app."),
    "about": ("working", "Native version, license, upstream commit, live RAM comparison and links."),
    "home": ("partial", "Native dashboard with a customizable card deck (reorder, hide/show; Ctrl+E), quick actions and live memory. Upstream add/resize cards and arbitrary embedded settings cards are not yet ported."),
    "connection": ("partial", "TLS-encrypted LAN sessions (rustls, self-signed cert, client-side pinning on reconnect), UDP discovery, connect-by-address, 6-digit pairing and paired devices work between native TwinDesk instances. Android/iOS, Bluetooth, Wi-Fi Direct, hotspot, QR and Tailscale are not yet ported. Page labels (protocol notice, this-computer card, pairing card, connect-by-address, nearby and paired lists) translated into all 18 languages."),
    "clipboard": ("partial", "Live text and PNG image capture/sync, history with pin/copy/delete/clear, max text size and excluded-app filter. Up to 5 recent images (PNG ≤ 2 MB each) are stored replayable; larger images are live-only. Clipboard text, Drop messages, notifications and ReZume offers are encrypted at rest with Windows DPAPI (toggle on the Clipboard page, `--set-encryption on|off` CLI). Per-app queueing and queue-while-away remain. Page labels (history toolbar, search, item badges, settings card) translated into all 18 languages."),
    "files": ("partial", "Native file picker, drag-and-drop queue, chunked transfer to native peers, local receive-folder test copy, pause/cancel and transfer list. Flick quick-send with a native fly-across animation, Choose & Flick, Send folder (recursive, up to 200 files) and a two-way TwinDesk Drive sync (manifest exchange, missing/newer files pulled both ways, optional auto-sync on connect, conflict copies when both sides changed a file, deletions moved to .trash via tombstones, and a Shared folders list) exist; a persistent File Shelf queue (survives restarts) exists; an SMB share helper on the Files page (custom share name, create/remove `net share` commands, firewall rule for TCP 445, UNC path copy, Open in Explorer); SMB share manager (see above) plus edge-throw gesture, draggable shelf reordering, per-device shared folders, QR share and resume are not yet ported; the Explorer “Send with TwinDesk” context menu is installed from Settings → Maintenance. Page labels in all 18 languages."),
    "drop": ("partial", "Text chat with connected native peers, persisted history, search, copy last/all/mine/received/summary/peer, export and clear; page labels (buttons, search, empty states, composer) translated into all 18 languages. Phone/web Drop targets are not yet ported."),
    "notifications": ("partial", "One inbox for this PC and connected computers: in-app inbox plus native Windows toast notifications for connected/disconnected, files, Drop, image clipboard, ReZume and update events (toggle in Settings, test button in Diagnostics). Notifications are shared across the mesh (Wire::Notify), tagged by source and filterable by device. Quiet hours pause toasts and mesh sharing; OTP codes in notification text get a one-click Copy button. Experimental phone notification mirroring over ADB (dumpsys parser) is available from the Phone page; per-app rules and reply actions are not yet ported. Page labels (toolbar, inbox, source filter, quiet hours, activity) translated into all 18 languages."),
    "terminal": ("partial", "Three modes: local shell, remote commands over the TLS peer session (opt-in on target), and SSH through the system OpenSSH client with saved host/user/port. SSH setup helper: client/sshd/port/key detection, ed25519 key generation + authorized_keys, copyable admin sshd commands, --ssh-setup CLI. Passwordless twindesk alias and an interactive PTY remain. Page labels (target selector, SSH panel, consent switch, output toolbar) translated into all 18 languages."),
    "keyboard": ("partial", "Native Keyboard page: virtual keyboard sending named keys (Esc, Tab, Enter, Backspace, Del, Ins, Home/End, PgUp/PgDn, arrows, Space, Win, PrtSc), F1–F12, a letter/digit grid with Ctrl/Shift/Alt modifiers building combos, and typed text to the routed input computer. Held-key shortcuts and IME/emoji input remain; keys and text can also travel over the opt-in tdv2 UDP input lane (Cursor & Input page)."),
    "cursor": ("partial", "Native Cursor & Input page: live pointer map (this PC + peers), Share pointer position, experimental handoff at screen edges, remote-control consent, input routing target and Control remote toggle. Opt-in tdv2 UDP input lane: token-authenticated JSON datagrams over UDP (default 47802) carrying move/click/drag/wheel/text/key events, with enable toggle, port, copy/rotate token, live received/accepted/rejected counters, test send to the routed peer, `--udp-input` and `--set-lane on|off` CLI and Local API `udp_lane` status; accepted events follow the input channel route and the receiving computer's remote-control consent. Drag gestures and full multi-device cursor sharing remain. Gamepad bridge: an Xbox-compatible controller (XInput) can be forwarded to the routed input computer over the tdv2 UDP lane — left stick moves the pointer, A/B click, X/Y press Enter/Esc, LB/RB and the right stick scroll; the card shows the controller slot, held buttons and live stick values. Edge handoff now prefers the tdv2 UDP lane when it is enabled and falls back to the TLS session."),
    "deck": ("partial", "Native Quick Deck page: big touch-friendly tiles for Send Drop, clipboard text, Share my screen toggle, Allow remote control toggle, Web access toggle, screen capture, Flick files and open Web in browser. Upstream Deck tiles, phone-as-second-screen and custom tile layouts remain."),
    "general": ("partial", "Theme, accent, UI scale (90–150%), language picker (all 18 upstream languages for navigation, page titles, page subtitles, Settings section titles, Home card headings, Keyboard, Cursor & Input, Deck and Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Mesh manager, Files, Phone, Phone Files, Photos, Phone Apps, Mirroring, Mount, Messages, Start Apps, Audio, Calls, Camera & Controller, Login & UAC, Phone unlock, iPhone/TV companion pages, Remote, About, Roadmap, Activity and Overview page labels (1393 in-page keys per language) plus localised relative timestamps, --lang override), update check + download with SHA-256 verification, Ed25519-signed manifests and auto-install (latest.json manifest, --check-update, --download-update, --gen-update-key, --sign-update, --install-update), start-with-Windows, received folder, discovery port, clipboard sync, notifications, reset, open data folder, maintenance (clear logs/history, reset Home/routing, copy profile summary, backup & restore profile, restart as administrator via UAC). App lock (PIN): 4–12 digit PIN stored as a salted SHA-256 hash, lock screen on start / after idle minutes / Ctrl+L / command palette / top-bar Lock button, `--set-pin <digits|off>` CLI, short cool-down after 5 wrong tries. Explorer “Send with TwinDesk” context menu (HKCU), `--send`/`--flick` CLI, `--firewall-cmd` firewall-rule helper and Local API `POST /v1/files/send` (queue files on the File Shelf or Flick them) work. Phone, Phone Files, Settings app-lock, Local API plugin-store, Mesh/Mesh-manager and connect/disconnect status lines and toasts are localised too (60 ui.st.* keys × 18 languages), as are the toasts of Connection, Drop, Clipboard, Terminal, ReZume, Quick Deck, Keyboard, Home, Cursor & Input, Mesh, Devices, TwinDesk Web, Notifications and Diagnostics (107 ui.toast.* keys). The Mirroring page adds H.265 (HEVC) via the pure-Rust rusty_h265 decoder, phone camera streaming and a 1280x720 virtual display on top of scrcpy 5.2. The Audio page adds sound sharing between computers (WASAPI loopback -> Opus -> TLS -> cpal) with mute and a volume slider. The web companion streams H.264 live video to the browser via WebCodecs (/screen.h264), and the Mirroring page can launch apps on the virtual display (scrcpy start_app). Plugins can run sandboxed JavaScript actions (Boa engine), and the Mesh manager can ask a remote computer to restart as administrator (UAC). Sound sharing can also send the microphone instead of the system sound (with per-computer volume sliders for received sound), the mapped mount drive auto-syncs every 15 s, and plugin store indexes can be Ed25519-signed (verified when a store public key is set; --sign-store signs an index). Plugins can also run sandboxed JavaScript (.js) actions in the pure-Rust Boa engine (log()/notify() only, loop and recursion limits). Many upstream settings (permissions, Bluetooth roles, helper/VDD installers, Tailscale, encoder) are not yet ported."),
    "mac-pc": ("partial", "Native Screen page shows the remote computer's preview frames (PNG over TLS, ~1 fps), captures this computer locally (GDI), and supports opt-in remote mouse clicks/drag/wheel/text injection, hover pointer moves and key combos (Enter, Esc, Tab, arrows, Ctrl+A/C/V, Alt+Tab, F-keys). An H.264 stream (OpenH264 decoder, up to 10 fps, H.264/PNG badge in the remote viewer) is in; H.265, virtual display and in-app phone mirroring are not yet ported. Page labels (capture card, remote screen card, controls, catalogue) translated into all 18 languages."),
    "rezume": ("partial", "Native ReZume page: explicit handoff of a copied http/https link, an existing file path, or the foreground window title; last offer stored, Open here (links/files), Copy, Dismiss, opt-in; Auto-offer copied links & files sends http/https links and existing file paths automatically when enabled and connected. Page labels (handoff cards, kind badges, offer actions, Share button) translated into all 18 languages. Active browser-tab capture: a 3-second countdown button reads the foreground browser's address bar (Ctrl+L / Ctrl+C, clipboard restored, Esc) in Chrome, Edge, Firefox/Zen, Brave, Vivaldi and Opera and offers the URL as a link (a side-effect-free OmniboxView fast path is tried first). Reading arbitrary apps/documents via UI Automation and mesh partner selection remain."),
    "web": ("partial", "Native TwinDesk Web page: opt-in local HTTPS (self-signed) + access-token protected status page, Drop form, Send clipboard text form, Received-files download, browser upload (8 MB), screen snapshot with ~1 fps refresh and an H.264 live video card (/screen.h264 streams length-prefixed Annex-B access units from OpenH264 at 10 fps 960x540 ~800 kb/s, keyframe every 2 s; the page decodes them with WebCodecs VideoDecoder into a canvas; Chrome/Edge), remote control (/api/input), named full/read-only browser tokens with last-used tracking, JSON APIs (status, health, files, activity, clipboard, peers, routes) + POST /api/notify, access token in the URL/QR (401 otherwise; small sign-in form). Full per-browser pairing, image clipboard, Deck and plugins are not yet ported. Page labels (access card, named browser tokens, Works today / Not yet ported lists, try-it note) translated into all 18 languages."),
    "airplay": ("partial", "SMB share helper on the Files page: custom share name (1–32 letters, digits, - _ . , validated), read-only `net share` create/remove commands, firewall rule command (TCP 445, private), UNC path copy and Open in Explorer. The app never runs the admin commands. An AirPlay receiver and in-app SMB share management remain."),
    "phone": ("partial", "Native Phone page: Android ADB groundwork — locates adb, lists USB/wireless-debugging devices, pairs with a pairing code (adb pair), connects by ip:port, shows manufacturer/model/Android/SDK/battery and captures single-frame snapshots and an opt-in live preview (~1 fps via adb screencap), and browses phone storage, pulls files into Received, uploads files to the current folder and deletes with a two-step confirmation (adb ls/pull/push/rm with safety checks). Unlock swipe, app list/launch/force-stop/guarded uninstall (pm list packages -3 / monkey / am force-stop / uninstall), open-link, guarded reboot, notification mirroring and an external scrcpy launcher are included; new folder, rename and send-folder from the computer are included; TwinDesk Android app pairing, calls, texts, in-app live mirroring, camera and app bridge remain. Live-verified on a Xiaomi Pad 6 (Android 14): device info, screencap, /sdcard listing (symlinked folders are followed and hidden .trashed-* entries skipped), push/pull/rename/remove, folder send, app list/launch/force-stop, notifications, SMS and call-log queries. Page labels in all 18 languages."),
    "multi": ("partial", "Native Mesh page: multi-device topology overview (this computer, active peer, paired/nearby counts) with multiple simultaneous TLS sessions (Mesh-lite), broadcast clipboard/images/Drop/screen frames/ReZume, per-peer Disconnect, a per-channel routing table (files, remote terminal, remote input, Drive; Auto/global/primary fallback) an opt-in shared pointer map (cursor positions broadcast over the mesh with a live map) and experimental pointer edge handoff (push against the left/right edge to send the remote pointer to the opposite side), plus the full Mesh feature catalogue. Page labels in all 18 languages. Mesh managers and drag-and-drop handoff are not yet ported."),
    "iossign": ("partial", "Native TwinDesk iPhone page: QR code to open the built-in Web companion on iPhone/iPad, the three upstream iPhone paths with honest status, and the missing-feature list; page labels (QR card, path cards, not-yet list, badges) translated into all 18 languages. ANCS, the iOS app bridge and Apple-ID signing/installing are not yet ported."),
    "debug": ("partial", "Native Diagnostics page: version, ports, data paths, live memory, recent events and one-click copy of a diagnostics report; page labels (toolbar, System / Network / Live memory / Recent events cards, state words) translated into all 18 languages. Remote device logs/screenshots remain."),
    "pc-mac": ("partial", "Native Screen page captures this computer, shares downscaled PNG preview frames (~1 fps) over TLS, and can allow the connected peer to control mouse (click, drag, wheel, pointer move) and keyboard (typed text + key combos) (opt-in). An opt-in H.264 stream (OpenH264 encoder, up to 10 fps at 960×540, ~800 kb/s, 2-second keyframe interval, over the existing TLS session) is in; H.265, 4K, virtual display and in-app phone mirroring are not yet ported. Page labels (capture card, remote screen card, controls, catalogue) translated into all 18 languages."),
}
DEFAULT_STATUS = ("planned", "Not yet ported to the native app. Behaviour and UI are fully catalogued here for the migration.")

GROUP_ORDER = ["Start", "Devices", "Screen & Input", "Share", "Multi-device", "System"]


def slug_title(t: str) -> str:
    t = re.sub(r'[\\/:*?"<>|#^\[\]]', "-", t).strip()
    return re.sub(r"\s+", " ", t) or "Untitled"


def page_filename(p: dict) -> str:
    return f"{p['id']} - {slug_title(p['title'])}"


def page_link(p: dict, table: bool = False) -> str:
    link = f"[[02 UI/Pages/{page_filename(p)}|{p['title']}]]"
    return link.replace("|", "\\|") if table else link


def frontmatter(d: dict) -> str:
    lines = ["---"]
    for k, v in d.items():
        if isinstance(v, list):
            lines.append(f"{k}: [{', '.join(json.dumps(x, ensure_ascii=False) for x in v)}]")
        else:
            lines.append(f"{k}: {json.dumps(v, ensure_ascii=False)}")
    return "\n".join(lines + ["---", ""])


def yaml_safe(s: str) -> str:
    return s.replace('"', "'").replace("\n", " ")


def build_pages():
    pages_dir = os.path.join(VAULT, "02 UI", "Pages")
    os.makedirs(pages_dir, exist_ok=True)
    for p in INV["pages"]:
        st, note = STATUS.get(p["id"], DEFAULT_STATUS)
        fm = frontmatter({
            "type": "page", "id": p["id"], "title": p["title"], "group": p["group"],
            "source": f"upstream/{p['file']}#L{p['line']}", "native_status": st,
            "tags": ["twindesk", "page", p["group"].lower().replace(" & ", "-").replace(" ", "-")],
        })
        desc = p["desc"] or "(no page description in source)"
        out = [fm, f"# {p['title']} (`{p['id']}`)", "",
               f"> **Group:** {p['group']} · **Source:** `upstream/{p['file']}` line {p['line']} · **Native status:** `{st}`", "",
               "## What it is", "", desc, ""]
        if p["header"]:
            out += ["## Behaviour notes from the source", "", "> [!note] Extracted from the module header in the upstream repository.", ""]
            for ln in p["header"].splitlines():
                out.append(f"> {ln}")
            out.append("")
        if p["heading"] != p["title"]:
            out += ["## Heading", "", p["heading"], ""]
        flags = []
        if p["variant_of"]:
            flags.append(f"variant of `{p['variant_of']}`")
        if p["for"]:
            flags.append(f"shown for `{p['for']}`")
        if p["has_master"]:
            flags.append("has a page-level on/off switch (`master`)")
        if flags:
            out += ["## Registration facts", ""] + [f"- {f}" for f in flags] + [""]
        out += ["## Native TwinDesk status", "", f"**{st.title()}** — {note}", "",
                "See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].", ""]
        out += ["## UI controls, settings and messages", "",
                f"Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `{p['file']}` ({len(p['labels'])} unique). This is the closest static equivalent of walking the page.", ""]
        if p["labels"]:
            out += [f"- {lbl}" for lbl in p["labels"]]
        else:
            out.append("- No literal UI strings found (page is built from shared helpers or dynamic data).")
        out += ["", "## IPC / bridge calls used", ""]
        if p["api"]:
            out += ["`" + "`, `".join(p["api"]) + "`", ""]
        else:
            out += ["None captured statically (page is driven by shared UI modules or direct DOM state).", ""]
        out += ["## Source", "", f"- `upstream/{p['file']}` (registration at line {p['line']})", "",
                "## Related", "", f"- [[02 UI/Pages/{page_filename(p)}|Self]]", "- [[02 UI/UI Shell & Navigation]]", "- [[01 Product/Feature Inventory]]", ""]
        open(os.path.join(pages_dir, page_filename(p) + ".md"), "w", encoding="utf-8").write("\n".join(out))


def build_index():
    by_group = {g: [] for g in GROUP_ORDER}
    for p in INV["pages"]:
        by_group.setdefault(p["group"], []).append(p)
    out = ["---", 'type: index', 'tags: ["twindesk", "ui", "index"]', "---", "",
           "# UI Pages Index", "",
           f"All {len(INV['pages'])} canonical page registrations found in the Windows renderer, grouped as in TwinDesk's sidebar.", "",
           "> [!info] Generated from `UI.tab({...})` registrations. Each note lists the page's header comments, every UI label and the IPC calls used.", ""]
    for g in GROUP_ORDER:
        ps = by_group.get(g, [])
        if not ps:
            continue
        out += [f"## {g} ({len(ps)})", "", "| Page | ID | Native | Controls captured | Source |", "|---|---|---|---|---|"]
        for p in ps:
            st, _ = STATUS.get(p["id"], DEFAULT_STATUS)
            out.append(f"| {page_link(p, table=True)} | `{p['id']}` | `{st}` | {len(p['labels'])} | `{p['file']}:{p['line']}` |")
        out.append("")
    open(os.path.join(VAULT, "02 UI", "Pages Index.md"), "w", encoding="utf-8").write("\n".join(out))


def build_product_indexes():
    pdir = os.path.join(VAULT, "01 Product")
    os.makedirs(pdir, exist_ok=True)
    by_group = {g: [] for g in GROUP_ORDER}
    for p in INV["pages"]:
        by_group.setdefault(p["group"], []).append(p)

    def purpose(p):
        if p["desc"]:
            return p["desc"]
        if p["header"]:
            return p["header"].splitlines()[0]
        return "—"

    # Feature Map: one line per page.
    out = ["---", 'type: index', 'tags: ["twindesk", "features", "map"]', "---", "",
           "# Feature Map", "",
           "Every canonical page in the Windows app, grouped by sidebar area. Each links to its full UI/behaviour note.", ""]
    for g in GROUP_ORDER:
        ps = by_group.get(g, [])
        if not ps:
            continue
        out += [f"## {g}", ""]
        for p in ps:
            out.append(f"- {page_link(p)} (`{p['id']}`) — {purpose(p)}")
        out.append("")
    out += ["## Feature areas", "",
            "- [[03 Features/Screen Mirroring & Control]]", "- [[03 Features/Mouse Keyboard & Cursor Sharing]]",
            "- [[03 Features/Clipboard]]", "- [[03 Features/Files Flick & Drive]]", "- [[03 Features/Notifications]]",
            "- [[03 Features/Calls & Messages]]", "- [[03 Features/Android Bridge]]", "- [[03 Features/iPhone & iPad]]",
            "- [[03 Features/TwinDesk Web]]", "- [[03 Features/Mesh Multi-Device]]", "- [[03 Features/ReZume]]",
            "- [[03 Features/Camera Audio & Gamepad]]", "- [[03 Features/Remote Deck & Phone as Second Screen]]",
            "- [[03 Features/AirPlay SMB & Login UAC]]", "- [[03 Features/Plugins & Extensibility]]",
            "- [[03 Features/Security Privacy & Protocol]]", ""]
    open(os.path.join(pdir, "Feature Map.md"), "w", encoding="utf-8").write("\n".join(out))

    # Feature Inventory: status table.
    out = ["---", 'type: index', 'tags: ["twindesk", "features", "inventory", "parity"]', "---", "",
           "# Feature Inventory", "",
           f"Complete inventory of the **{len(INV['pages'])} canonical page registrations** found in the Windows renderer. "
           f"Static extraction also captured **{INV['counts']['ui_label_strings']} unique UI strings**, "
           f"**{INV['counts']['i18n_keys_en']} English translation keys**, and **{INV['counts']['languages']} languages**.", "",
           "> [!important] Scope of the inventory",
           "> Pages are only the visible surface. Each page note lists every label, setting, button and IPC call found in its module; the feature notes cover behaviour that spans several modules (protocol, crypto, Android/iOS bridges, plugins, etc.).", "",
           "## Page inventory and native status", "",
           "| # | Page | ID | Group | What it does | UI strings | Native v0.1 |", "|---:|---|---|---|---|---:|---|"]
    i = 0
    for g in GROUP_ORDER:
        for p in by_group.get(g, []):
            i += 1
            st, _ = STATUS.get(p["id"], DEFAULT_STATUS)
            pur = purpose(p).replace("|", "\\|")
            out.append(f"| {i} | {page_link(p, table=True)} | `{p['id']}` | {p['group']} | {pur} | {len(p['labels'])} | `{st}` |")
    counts = {"working": 0, "partial": 0, "planned": 0}
    for p in INV["pages"]:
        counts[STATUS.get(p["id"], DEFAULT_STATUS)[0]] += 1
    out += ["", "## Native coverage at a glance", "",
            f"- **Working native equivalents:** {counts['working']} / {len(INV['pages'])}",
            f"- **Partial native equivalents:** {counts['partial']} / {len(INV['pages'])}",
            f"- **Planned (catalogued, not yet ported):** {counts['planned']} / {len(INV['pages'])}", "",
            "> [!warning] Honest parity statement",
            "> The native app is a working low-RAM core, **not a complete 1:1 replacement** for TwinDesk 3.6.3. Everything is catalogued, but phone bridges, remote screen/input transport, audio, camera, Mesh, plugins and OS integrations still need to be ported. See [[04 Migration/Parity Matrix]].", ""]
    open(os.path.join(pdir, "Feature Inventory.md"), "w", encoding="utf-8").write("\n".join(out))


PHASE = {
    "explore": "1", "about": "1", "home": "3", "connection": "3", "clipboard": "3", "files": "3",
    "drop": "3", "notifications": "3", "terminal": "4", "general": "2", "mac-pc": "4", "pc-mac": "4",
    "cursor": "4", "keyboard": "4", "apps": "4", "camera": "5", "overview": "3", "android-overview": "5",
    "ios-overview": "5", "tv-overview": "5", "ancs-home": "5", "calls": "5", "ios-calls": "5",
    "messages": "5", "ios-messages": "5", "media": "5", "papps": "5", "ios-papps": "5", "mirror": "5",
    "ios-mirror": "5", "pfiles": "5", "mount": "5", "remote": "5", "deck": "5", "rezume": "5",
    "audio": "5", "activity": "3", "multi": "6", "meshmgr": "6", "web": "6", "airplay": "6",
    "iossign": "6", "fullkvm": "6", "biounlock": "6", "debug": "3",
}


def build_parity():
    mdir = os.path.join(VAULT, "04 Migration")
    os.makedirs(mdir, exist_ok=True)
    counts = {"working": 0, "partial": 0, "planned": 0}
    for p in INV["pages"]:
        counts[STATUS.get(p["id"], DEFAULT_STATUS)[0]] += 1
    out = ["---", 'type: migration', 'tags: ["twindesk", "migration", "parity"]', "---", "",
           "# Parity Matrix", "",
           "> [!warning] The honest scoreboard",
           f"> Native TwinDesk v0.1 has **{counts['working']} working**, **{counts['partial']} partial** and **{counts['planned']} planned** page equivalents out of **{len(INV['pages'])}**. "
           "The vault catalogues everything; the binary does not yet implement everything. This table is the contract for closing the gap.", "",
           "## Page parity", "",
           "| Page | ID | Native | What exists in native v0.1 / what is missing | Phase |", "|---|---|---|---|---:|---|"]
    for p in INV["pages"]:
        st, note = STATUS.get(p["id"], DEFAULT_STATUS)
        note = note.replace("|", "\\|")
        out.append(f"| {page_link(p, table=True)} | `{p['id']}` | `{st}` | {note} | {PHASE.get(p['id'], '6')} |")
    out += ["", "## Subsystem parity", "",
            "| Subsystem | Upstream | Native v0.1 | Status | Phase |", "|---|---|---|---|---:|---|",
            "| App shell & navigation | Electron BrowserWindow + HTML/CSS/JS | Rust + egui single window, sidebar, pages, palette | `partial` | 1 |",
            "| Theming & i18n | Aether/Simple + store themes, 18 languages | Dark/light + accent; English only | `partial` | 2 |",
            "| Settings persistence | `settings.json` validated | `settings.json` per profile (subset) | `partial` | 2 |",
            "| Tray / background service | Electron Tray + hide-to-tray | Close-to-tray optional (window stays alive); native tray icon | `partial` | 2 |",
            "| Auto-update | Updater + release channels | Not yet | `planned` | 6 |",
            "| Discovery | UDP 47801 + mDNS/Tailscale/BLE | UDP broadcast `TWINDESK_NATIVE_DISCOVER_V1` | `partial` | 3 |",
            "| Pairing & identity | 6-digit code + pinned cert | 6-digit code, persistent device id; no cert pinning | `partial` | 3 |",
            "| Transport security | TLS/WSS pinned, tdv2 UDP lane | Plain TCP JSON (trusted LAN only) | `planned` | 4 |",
            "| Clipboard | Text + images, filters, encrypted history | Text, history, pin, sync to native peer | `partial` | 3 |",
            "| Files | fx2 parallel/resume, Flick, Drive, shared folders | Chunked native transfer, queue, pause, local copy | `partial` | 3 |",
            "| Notifications | OS toast + phone mirror + rules | In-app event center | `partial` | 3 |",
            "| Screen / input | H.264/H.265, virtual display, tdv2, phone mirror | Local monitor capture only | `partial` | 4 |",
            "| Android bridge | Full peer, ADB, calls, SMS, apps, camera | None | `planned` | 5 |",
            "| iPhone / iPad | ANCS, app, signer | None | `planned` | 5 |",
            "| TwinDesk Web | `twindesk.local` browser client | None | `planned` | 5 |",
            "| Mesh | N-device mesh, managers | Single peer | `planned` | 6 |",
            "| Audio / camera / gamepad | Both-way sound, mic, virtual webcam | None | `planned` | 5 |",
            "| ReZume | Cross-platform activity handoff | None | `planned` | 5 |",
            "| AirPlay / SMB | AirPlay receiver, SMB share | None | `planned` | 6 |",
            "| Login & UAC / Phone unlock | Professional service + biometric | None | `planned` | 6 |",
            "| Plugins | JS plugin store + phone pages | Manifest discovery in `<profile>/plugins/*.json`, example manifest, enable/disable/delete, declarative sandboxed actions (`open_url`, `copy_text`, `drop_text`, `notify`) runnable from the Local API page, and a plugin store index (load JSON index from URL/file, install manifests disabled by default); no script/JS execution yet | `partial` | 6 |",
            "| Local API / MCP / CLI | HTTP API, MCP server, CLI plugin | Loopback-only JSON API (`/v1/status`, `/v1/peers`, `/v1/files`, `/v1/activity`, `/v1/plugins`, `/v1/routes`, `POST /v1/drop`, `POST /v1/clipboard`, `POST /v1/notify`, `POST /v1/input`) with bearer token, `--api` CLI client and a `--mcp` stdio MCP server exposing 10 tools (incl. `twindesk_input`); plugin CLI and broader write tools remain | `partial` | 6 |",
            "", "## Definition of done for parity", "",
            "A page is only `working` when: (1) every control in its vault page note exists, (2) the behaviour in its feature note works against a real peer, (3) regressions are covered by tests, and (4) it has been measured not to regress idle RAM above the budget in [[05 Benchmarks/RAM Reduction Estimate]].", "",
            "## Related", "", "- [[04 Migration/Migration Roadmap]]", "- [[04 Migration/Risks & Open Questions]]", "- [[01 Product/Feature Inventory]]", ""]
    open(os.path.join(mdir, "Parity Matrix.md"), "w", encoding="utf-8").write("\n".join(out))


def build_canvas():
    cdir = os.path.join(VAULT, "Canvases")
    os.makedirs(cdir, exist_ok=True)
    # A compact map of the project: product -> UI/features -> migration -> benchmarks.
    nodes, edges = [], []

    def add(id, text, x, y, w=340, h=120, color=None, file=None):
        n = {"id": id, "type": "file" if file else "text", "x": x, "y": y, "width": w, "height": h}
        if file:
            n["file"] = file
        else:
            n["text"] = text
        if color:
            n["color"] = color
        nodes.append(n)

    def edge(a, b, label="", color=None):
        e = {"id": f"e{a}{b}", "fromNode": a, "fromSide": "right", "toNode": b, "toSide": "left"}
        if label:
            e["label"] = label
        if color:
            e["color"] = color
        edges.append(e)

    add("start", "# TwinDesk Native\nStart here: [[00 Start Here]]\nLive status: [[Progress]]\nUpstream 3.6.3 → native Rust 0.1", 0, 0, 360, 160, "4")
    add("product", "## Product\n[[01 Product/What is TwinDesk]]\n[[01 Product/Feature Map]]\n[[01 Product/Feature Inventory]]", 0, 220, 360, 180, "5")
    add("ui", "## UI\n[[02 UI/UI Shell & Navigation]]\n[[02 UI/UI Components & Design Language]]\n[[02 UI/Pages Index]]", 440, 220, 360, 180, "5")
    add("features", "## Features\n[[03 Features/Screen Mirroring & Control]]\n[[03 Features/Clipboard]]\n[[03 Features/Files Flick & Drive]]\n[[03 Features/Android Bridge]]\n[[03 Features/iPhone & iPad]]", 880, 220, 380, 220, "5")
    add("arch", "## Migration\n[[04 Migration/Electron Architecture (As-Is)]]\n[[04 Migration/Native Architecture (To-Be)]]\n[[04 Migration/Parity Matrix]]\n[[04 Migration/Migration Roadmap]]", 440, 520, 380, 200, "2")
    add("bench", "## Benchmarks\n[[05 Benchmarks/Electron Baseline]]\n[[05 Benchmarks/Native Benchmark]]\n[[05 Benchmarks/RAM Reduction Estimate]]", 880, 520, 360, 160, "3")
    add("risk", "## Guardrails\n[[04 Migration/Risks & Open Questions]]\n[[03 Features/Security Privacy & Protocol]]\n[[06 Reference/Source Map]]", 0, 520, 360, 160, "1")
    edge("start", "product")
    edge("start", "ui")
    edge("ui", "features")
    edge("product", "arch")
    edge("arch", "bench")
    edge("arch", "risk")
    edge("ui", "arch")
    json.dump({"nodes": nodes, "edges": edges}, open(os.path.join(cdir, "TwinDesk Map.canvas"), "w", encoding="utf-8"), ensure_ascii=False, indent=2)


def build_obsidian():
    od = os.path.join(VAULT, ".obsidian")
    os.makedirs(od, exist_ok=True)
    app = {"alwaysUpdateLinks": True, "newLinkFormat": "relative", "useMarkdownLinks": False,
           "attachmentFolderPath": "99 Attachments", "showInlineTitle": False, "promptDelete": True}
    appearance = {"accentColor": "#0a84ff", "theme": "obsidian", "baseFontSize": 16}
    core = {"file-explorer": True, "global-search": True, "switcher": True, "graph": True, "backlink": True,
            "canvas": True, "outgoing-link": True, "tag-pane": True, "page-preview": True,
            "templates": True, "command-palette": True, "outline": True, "word-count": True}
    for name, obj in (("app.json", app), ("appearance.json", appearance), ("core-plugins.json", core)):
        json.dump(obj, open(os.path.join(od, name), "w", encoding="utf-8"), indent=2)
    open(os.path.join(od, "graph.json"), "w", encoding="utf-8").write(json.dumps({
        "collapse-filter": False, "search": "tag:#twindesk", "showTags": True, "showAttachments": False,
        "hideUnresolved": True, "showOrphans": True, "collapse-color-groups": True, "colorGroups": [],
        "collapse-display": True, "showArrow": True, "textFadeMultiplier": 0, "nodeSizeMultiplier": 1,
        "lineSizeMultiplier": 1, "collapse-forces": True, "centerStrength": 0.518713248970312,
        "repelStrength": 10, "linkStrength": 1, "linkDistance": 180, "scale": 1, "close": False,
    }, indent=2))


def main():
    os.makedirs(VAULT, exist_ok=True)
    build_pages()
    build_index()
    build_product_indexes()
    build_parity()
    build_canvas()
    build_obsidian()
    # Copy upstream licence + icon for provenance.
    ref = os.path.join(VAULT, "06 Reference")
    os.makedirs(ref, exist_ok=True)
    for src, dst in ((os.path.join(ROOT, "upstream", "LICENSE"), os.path.join(ref, "Upstream LICENSE (GPL-3.0).txt")),):
        if os.path.exists(src):
            shutil.copyfile(src, dst)
    print("vault generated at", VAULT)
    print("pages:", len(INV["pages"]), "labels:", INV["counts"]["ui_label_strings"])


if __name__ == "__main__":
    main()
