#!/usr/bin/env python3
"""Generate native/src/catalog.rs from the vault inventory."""
import json, os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INV = json.load(open(os.path.join(ROOT, "vault_data", "inventory.json"), encoding="utf-8"))

STATUS = {
    "meshmgr": ("partial", "Native Mesh manager page: this computer can opt in (off by default) to let paired computers connected over the encrypted peer session lock (LockWorkStation), sleep (SetSuspendState), restart or shut down it — every request is checked against the switch and announced in notifications and activity; the page lists connected computers with Lock / Sleep / Restart / Shut down buttons, two-step confirmation, request ids and replies, plus recent mesh/connection events. Per-computer consent prompts, biometric unlock and remote wake remain."),
    "pfiles": ("working", "Native Phone Files page: two-pane two-way file manager — phone storage over ADB on the left (path bar, Browse/Up, new folder, inline rename, two-step delete, Copy to PC, Open folder, Send folder… into the current phone folder) and a folder on this computer on the right (path bar, Open/Up, new folder, inline rename, delete files with confirmation, Send to phone, Open folder). Copies are recorded in the transfer list and activity log. Page labels in all 18 languages."),
    "overview": ("working", "Native Overview page: this computer card (name, ip:port, profile), desk counters (paired, nearby, clipboard items, notifications, transfers, activity events), connected computers with live uptime, routed channel badges (files, terminal, input, Drive) and Disconnect, quick jumps to Files, Drop, Screen, Activity, Connection and Devices, and the six newest activity events with an Open Activity button. Page labels in all 18 languages."),
    "activity": ("working", "Native Activity page: one timeline of everything TwinDesk did on this profile (clipboard, files, Drop, notifications, phone, ReZume, screen, mesh, terminal, API, updates, security; newest first) with 9 kind filters, live text search, Copy list / Copy shown, CSV export and a two-step Clear activity. Page labels in all 18 languages."),
    "explore": ("working", "Catalog page implemented natively; content is generated from the upstream inventory. Page labels (badges, filters, status words, empty state, footer) translated into all 18 languages, and relative timestamps are localised everywhere in the app."),
    "about": ("working", "Native version, license, upstream commit, live RAM comparison and links."),
    "home": ("partial", "Native dashboard with a customizable card deck (reorder, hide/show; Ctrl+E), quick actions and live memory. Upstream add/resize cards and arbitrary embedded settings cards are not yet ported."),
    "connection": ("partial", "TLS-encrypted LAN sessions (rustls, self-signed cert, client-side pinning on reconnect), UDP discovery, connect-by-address, 6-digit pairing and paired devices work between native TwinDesk instances. Android/iOS, Bluetooth, Wi-Fi Direct, hotspot, QR and Tailscale are not yet ported. Page labels (protocol notice, this-computer card, pairing card, connect-by-address, nearby and paired lists) translated into all 18 languages."),
    "clipboard": ("partial", "Live text and PNG image capture/sync, history with pin/copy/delete/clear, max text size and excluded-app filter. Up to 5 recent images (PNG ≤ 2 MB each) are stored replayable; larger images are live-only. Clipboard text, Drop messages, notifications and ReZume offers are encrypted at rest with Windows DPAPI (toggle on the Clipboard page, `--set-encryption on|off` CLI). Per-app queueing and queue-while-away remain. Page labels (history toolbar, search, item badges, settings card) translated into all 18 languages."),
    "files": ("partial", "Native file picker, drag-and-drop queue, chunked transfer to native peers, local receive-folder test copy, pause/cancel and transfer list. Flick quick-send with a native fly-across animation, Choose & Flick, Send folder (recursive, up to 200 files) and a two-way TwinDesk Drive sync (manifest exchange, missing/newer files pulled both ways, optional auto-sync on connect, conflict copies when both sides changed a file, deletions moved to .trash via tombstones, and a Shared folders list) exist; a persistent File Shelf queue (survives restarts) exists; an SMB share helper on the Files page (custom share name, create/remove `net share` commands, firewall rule for TCP 445, UNC path copy, Open in Explorer); edge-throw gesture, draggable shelf reordering, per-device shared folders, QR share and resume are not yet ported; the Explorer “Send with TwinDesk” context menu is installed from Settings → Maintenance. Page labels in all 18 languages."),
    "drop": ("partial", "Text chat with connected native peers, persisted history, search, copy last/all/mine/received/summary/peer, export and clear; page labels (buttons, search, empty states, composer) translated into all 18 languages. Phone/web Drop targets are not yet ported."),
    "notifications": ("partial", "One inbox for this PC and connected computers: in-app inbox plus native Windows toast notifications for connected/disconnected, files, Drop, image clipboard, ReZume and update events (toggle in Settings, test button in Diagnostics). Notifications are shared across the mesh (Wire::Notify), tagged by source and filterable by device. Quiet hours pause toasts and mesh sharing; OTP codes in notification text get a one-click Copy button. Experimental phone notification mirroring over ADB (dumpsys parser) is available from the Phone page; per-app rules and reply actions are not yet ported. Page labels (toolbar, inbox, source filter, quiet hours, activity) translated into all 18 languages."),
    "terminal": ("partial", "Three modes: local shell, remote commands over the TLS peer session (opt-in on target), and SSH through the system OpenSSH client with saved host/user/port. SSH setup helper: client/sshd/port/key detection, ed25519 key generation + authorized_keys, copyable admin sshd commands, --ssh-setup CLI. Passwordless twindesk alias and an interactive PTY remain. Page labels (target selector, SSH panel, consent switch, output toolbar) translated into all 18 languages."),
    "keyboard": ("partial", "Native Keyboard page: virtual keyboard sending named keys (Esc, Tab, Enter, Backspace, Del, Ins, Home/End, PgUp/PgDn, arrows, Space, Win, PrtSc), F1–F12, a letter/digit grid with Ctrl/Shift/Alt modifiers building combos, and typed text to the routed input computer. Held-key shortcuts and IME/emoji input remain; keys and text can also travel over the opt-in tdv2 UDP input lane (Cursor & Input page)."),
    "cursor": ("partial", "Native Cursor & Input page: live pointer map (this PC + peers), Share pointer position, experimental handoff at screen edges, remote-control consent, input routing target and Control remote toggle. Opt-in tdv2 UDP input lane: token-authenticated JSON datagrams over UDP (default 47802) carrying move/click/drag/wheel/text/key events, with enable toggle, port, copy/rotate token, live received/accepted/rejected counters, test send to the routed peer, `--udp-input` and `--set-lane on|off` CLI and Local API `udp_lane` status; accepted events follow the input channel route and the receiving computer's remote-control consent. Drag gestures and full multi-device cursor sharing remain."),
    "deck": ("partial", "Native Quick Deck page: big touch-friendly tiles for Send Drop, clipboard text, Share my screen toggle, Allow remote control toggle, Web access toggle, screen capture, Flick files and open Web in browser. Upstream Deck tiles, phone-as-second-screen and custom tile layouts remain."),
    "general": ("partial", "Theme, accent, UI scale (90–150%), language picker (all 18 upstream languages for navigation, page titles, page subtitles, Settings section titles, Home card headings, Keyboard, Cursor & Input, Deck and Drop, ReZume (incl. browser-tab capture), Diagnostics, TwinDesk iPhone, Notifications, Screen, Explore, Devices, Connection, Clipboard, Local API, TwinDesk Web, Terminal, Mesh, Mesh manager, Files, Phone, Phone Files, About, Roadmap, Activity and Overview page labels (971 in-page keys per language) plus localised relative timestamps, --lang override), update check + download with SHA-256 verification, Ed25519-signed manifests and auto-install (latest.json manifest, --check-update, --download-update, --gen-update-key, --sign-update, --install-update), start-with-Windows, received folder, discovery port, clipboard sync, notifications, reset, open data folder, maintenance (clear logs/history, reset Home/routing, copy profile summary, backup & restore profile, restart as administrator via UAC). App lock (PIN): 4–12 digit PIN stored as a salted SHA-256 hash, lock screen on start / after idle minutes / Ctrl+L / command palette / top-bar Lock button, `--set-pin <digits|off>` CLI, short cool-down after 5 wrong tries. Explorer “Send with TwinDesk” context menu (HKCU), `--send`/`--flick` CLI, `--firewall-cmd` firewall-rule helper and Local API `POST /v1/files/send` (queue files on the File Shelf or Flick them) work. Many upstream settings (permissions, Bluetooth roles, helper/VDD installers, Tailscale, encoder) are not yet ported."),
    "mac-pc": ("partial", "Native Screen page shows the remote computer's preview frames (PNG over TLS, ~1 fps), captures this computer locally (GDI), and supports opt-in remote mouse clicks/drag/wheel/text injection, hover pointer moves and key combos (Enter, Esc, Tab, arrows, Ctrl+A/C/V, Alt+Tab, F-keys). H.264/H.265, virtual display and phone mirroring are not yet ported. Page labels (capture card, remote screen card, controls, catalogue) translated into all 18 languages."),
    "rezume": ("partial", "Native ReZume page: explicit handoff of a copied http/https link, an existing file path, or the foreground window title; last offer stored, Open here (links/files), Copy, Dismiss, opt-in; Auto-offer copied links & files sends http/https links and existing file paths automatically when enabled and connected. Page labels (handoff cards, kind badges, offer actions, Share button) translated into all 18 languages. Active browser-tab capture: a 3-second countdown button reads the foreground browser's address bar (Ctrl+L / Ctrl+C, clipboard restored, Esc) in Chrome, Edge, Firefox/Zen, Brave, Vivaldi and Opera and offers the URL as a link (a side-effect-free OmniboxView fast path is tried first). Reading arbitrary apps/documents via UI Automation and mesh partner selection remain."),
    "web": ("partial", "Native TwinDesk Web (basic): opt-in local HTTP server with a live status page, JSON APIs (/api/status, /api/health, /api/files, /api/activity, /api/clipboard, /api/peers, /api/routes) and POST /api/notify (browser notifications into this PC's inbox + toast), a Drop form, a Send clipboard text form (sets this PC's clipboard + syncs to peer) and Received-files download + browser file upload (multipart, ≤ 8 MB) into Received + a token-protected /screen.png snapshot of the primary display, remote control from the page via POST /api/input (click snapshot, touchpad slide/tap/drag/right-click, keys, typed text) and live ~1 fps screen refresh, named per-browser tokens (add / copy URL / revoke, full or read-only permissions, last-used tracking), request counters and nosniff/no-referrer headers. Served over HTTPS with the app's self-signed certificate by default (toggle web_https, restart) and protected by an auto-generated access token in the URL/QR (401 otherwise; small sign-in form). Full per-browser pairing, screen, image clipboard, remote, Deck and plugins are not yet ported. Page labels (access card, named browser tokens, Works today / Not yet ported lists, try-it note) translated into all 18 languages."),
    "airplay": ("partial", "SMB share helper on the Files page: custom share name (1–32 letters, digits, - _ . , validated), read-only `net share` create/remove commands, firewall rule command (TCP 445, private), UNC path copy and Open in Explorer. The app never runs the admin commands. An AirPlay receiver and in-app SMB share management remain."),
    "phone": ("partial", "Native Phone page: Android ADB groundwork — locates adb, lists USB/wireless-debugging devices, pairs with a pairing code (adb pair), connects by ip:port, shows manufacturer/model/Android/SDK/battery and captures single-frame snapshots and an opt-in live preview (~1 fps via adb screencap), and browses phone storage, pulls files into Received, uploads files to the current folder and deletes with a two-step confirmation (adb ls/pull/push/rm with safety checks). Unlock swipe, app list/launch/force-stop/guarded uninstall (pm list packages -3 / monkey / am force-stop / uninstall), open-link, guarded reboot, notification mirroring and an external scrcpy launcher are included; new folder, rename and send-folder from the computer are included; TwinDesk Android app pairing, calls, texts, in-app live mirroring, camera and app bridge remain. Page labels in all 18 languages."),
    "multi": ("partial", "Native Mesh page: multi-device topology overview (this computer, active peer, paired/nearby counts) with multiple simultaneous TLS sessions (Mesh-lite), broadcast clipboard/images/Drop/screen frames/ReZume, per-peer Disconnect, a per-channel routing table (files, remote terminal, remote input, Drive; Auto/global/primary fallback) an opt-in shared pointer map (cursor positions broadcast over the mesh with a live map) and experimental pointer edge handoff (push against the left/right edge to send the remote pointer to the opposite side), plus the full Mesh feature catalogue. Page labels in all 18 languages. Mesh managers and drag-and-drop handoff are not yet ported."),
    "iossign": ("partial", "Native TwinDesk iPhone page: QR code to open the built-in Web companion on iPhone/iPad, the three upstream iPhone paths with honest status, and the missing-feature list; page labels (QR card, path cards, not-yet list, badges) translated into all 18 languages. ANCS, the iOS app bridge and Apple-ID signing/installing are not yet ported."),
    "debug": ("partial", "Native Diagnostics page: version, ports, data paths, live memory, recent events and one-click copy of a diagnostics report; page labels (toolbar, System / Network / Live memory / Recent events cards, state words) translated into all 18 languages. Remote device logs/screenshots remain."),
    "pc-mac": ("partial", "Native Screen page captures this computer, shares downscaled PNG preview frames (~1 fps) over TLS, and can allow the connected peer to control mouse (click, drag, wheel, pointer move) and keyboard (typed text + key combos) (opt-in). H.264/H.265, 4K, virtual display and phone mirroring are not yet ported. Page labels (capture card, remote screen card, controls, catalogue) translated into all 18 languages."),
}
DEFAULT = ("planned", "Not yet ported to the native app. Behaviour and UI are fully catalogued here for the migration.")

PHASE = {
    "explore": 1, "about": 1, "home": 3, "connection": 3, "clipboard": 3, "files": 3, "drop": 3,
    "notifications": 3, "terminal": 4, "general": 2, "mac-pc": 4, "pc-mac": 4, "cursor": 4,
    "keyboard": 4, "apps": 4, "camera": 5, "overview": 3, "android-overview": 5, "ios-overview": 5,
    "tv-overview": 5, "ancs-home": 5, "calls": 5, "ios-calls": 5, "messages": 5, "ios-messages": 5,
    "media": 5, "papps": 5, "ios-papps": 5, "mirror": 5, "ios-mirror": 5, "pfiles": 5, "mount": 5,
    "remote": 5, "deck": 5, "rezume": 5, "audio": 5, "activity": 3, "multi": 6, "meshmgr": 6,
    "web": 6, "airplay": 6, "iossign": 6, "fullkvm": 6, "biounlock": 6, "debug": 3,
}


def rs(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def main():
    lines = [
        "// TwinDesk Native — GPL-3.0. Generated from vault_data/inventory.json by tools/sync_native_catalog.py.",
        "// Upstream TwinDesk (C) 2026 inukaasith, GPL-3.0.",
        "",
        "#[derive(Clone, Copy, Debug)]",
        "pub struct CatalogPage {",
        "    pub id: &'static str,",
        "    pub title: &'static str,",
        "    pub group: &'static str,",
        "    pub desc: &'static str,",
        "    pub status: &'static str,",
        "    pub note: &'static str,",
        "    pub source: &'static str,",
        "    pub labels: u32,",
        "    pub phase: u8,",
        "}",
        "",
        "pub static PAGES: &[CatalogPage] = &[",
    ]
    for p in INV["pages"]:
        st, note = STATUS.get(p["id"], DEFAULT)
        lines.append(
            "    CatalogPage { id: %s, title: %s, group: %s, desc: %s, status: %s, note: %s, source: %s, labels: %d, phase: %d },"
            % (rs(p["id"]), rs(p["title"]), rs(p["group"]), rs(p["desc"]), rs(st), rs(note),
               rs(f"upstream/{p['file']}:{p['line']}"), len(p["labels"]), PHASE.get(p["id"], 6))
        )
    lines += ["];", ""]
    out = os.path.join(ROOT, "native", "src", "catalog.rs")
    open(out, "w", encoding="utf-8").write("\n".join(lines))
    print("wrote", out, "pages", len(INV["pages"]))


if __name__ == "__main__":
    main()
