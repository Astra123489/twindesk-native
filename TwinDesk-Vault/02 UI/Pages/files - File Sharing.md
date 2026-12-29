---
type: "page"
id: "files"
title: "File Sharing"
group: "Share"
source: "upstream/windows/ui-files.js#L8"
native_status: "partial"
tags: ["twindesk", "page", "share"]
---

# File Sharing (`files`)

> **Group:** Share · **Source:** `upstream/windows/ui-files.js` line 8 · **Native status:** `partial`

## What it is

Send files and folders between your devices, or share a folder.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Files tab: Send files (drop zone + Choose…) and copy/paste files with shortcuts,
> then two direction cards — files and the Mac's folder coming here, files and
> this PC's folder going to the Mac — then transfers. Drags across the edge,
> Monitor 2 drops, network drives in one switch each.

## Native TwinDesk status

**Partial** — Native file picker, drag-and-drop queue, chunked transfer to native peers, local receive-folder test copy, pause/cancel and transfer list. Flick quick-send with a native fly-across animation, Choose & Flick, Send folder (recursive, up to 200 files) and a two-way TwinDesk Drive sync (manifest exchange, missing/newer files pulled both ways, optional auto-sync on connect, conflict copies when both sides changed a file, deletions moved to .trash via tombstones, and a Shared folders list) exist; a persistent File Shelf queue (survives restarts) exists; an SMB share helper on the Files page (custom share name, create/remove `net share` commands, firewall rule for TCP 445, UNC path copy, Open in Explorer); SMB share manager (see above) plus edge-throw gesture, draggable shelf reordering, per-device shared folders, QR share and resume are not yet ported; the Explorer “Send with TwinDesk” context menu is installed from Settings → Maintenance. Page labels in all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-files.js` (75 unique). This is the closest static equivalent of walking the page.

- File Sharing
- Send files and folders between your devices, or share a folder.
- {Name}’s folder here
- Open
- Open {name}’s shared folder
- Open {device}’s shared folder
- {me}’s folder on {name}
- Choose…
- Share a folder with {name}
- Send files from {me} to {name}
- Send files to {name}
- Accept files from {name}
- Saved where received files go
- Drop files or folders here
- Cancel
- Pause
- Send files
- Copy and paste files
- Copy
- Paste
- Drag files across the screen edge
- Drag files between computers
- Encrypt file transfers
- Copy received files to clipboard
- Receive files from
- Show shared folders from
- Send to
- Send files to
- Open over the network (no copy)
- Share by QR code
- Send & receive
- Send
- Receive
- Recent
- File Shelf
- Clear
- Flick
- TwinDesk Drive
- Shared folders
- Settings
- Shortcuts
- Transfers
- Drop files here: they go when {device} connects
- Connect to send files
- They go to {device}’s Downloads
- They go to {device}’s Downloads, or the folder chosen there for received files
- · {index} of {count}
- To {device}
- Select files, press {copy}, then {paste} on {device}
- Pasting…
- {device} copied {items} · press {keys}
- {count} items
- Into the app in front (a chat, a mail…), or the File Explorer folder in front, else the Desktop
- Off: files cross the network unencrypted, so others on it can read them (changes are still caught). Turn it off on both computers; a phone follows its computer.
- Files are encrypted on the way, like everything else
- Turned off on {name}
- Drag through the screen edge and drop anywhere
- Drive {drive}
- Connecting…
- Over Bluetooth: Open connects it with Wi-Fi Direct
- Waiting for {name} to share one
- Setting up…
- Removing…
- On {name}
- Problem
- Shared
- Sending {file}{progress}
- ({index} of {count})
- {sent} of {size}{waiting}
- · {count} more waiting
- Nothing sent
- Esc cancels
- Received from {name}
- Not received
- Nothing received

## IPC / bridge calls used

`cancelDrop`, `chooseSendFiles`, `chooseShareFolder`, `clearFiles`, `openDrive`, `openMacDrive`, `pathsOf`, `pauseSend`, `sendFiles`, `setConsent`, `setFiles`, `setShareOn`, `showFileShelf`

## Source

- `upstream/windows/ui-files.js` (registration at line 8)

## Related

- [[02 UI/Pages/files - File Sharing|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
