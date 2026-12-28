---
type: feature
tags: ["twindesk", "feature", "files", "flick", "drive"]
---

# Files, Flick, Drive & Shared Folders

TwinDesk moves files in many ways: drag across the screen edge, copy/paste shortcuts, share sheet, Explorer “Send to”, QR code without TwinDesk, a synchronized Drive folder, and shared network folders.

## Ways to send

| Method | Behaviour |
|---|---|
| **Drag across edge** | Drag files over the edge of the screen and drop them on the other side; lands where dropped (Downloads on Android) |
| **Flick** | Throw a file at the edge (or pull it off a phone screen); it flies across and lands on the other side, animated on both screens |
| **Copy/paste files** | `Ctrl+Alt+C` / `Ctrl+Alt+V` on Windows/Linux (`⌃⌥C/V` on Mac) into a folder or the app in front |
| **Send files** | Drop zone + Choose…; sends to the other device's Downloads or chosen received folder |
| **File Shelf** | Shake a file while dragging to park it on a shelf under the pointer |
| **Share by QR code** | File/folder/text to any phone or computer on the network without TwinDesk installed |
| **Send to / Share menu** | Explorer “Send to”, macOS Share menu; Android share sheet “Send to computer” |
| **TwinDesk Drive** | One folder kept identical on all computers with no cloud; full local copy, offline edits, conflict copies, deletions to Trash/Recycle Bin |
| **Shared folders** | Up to 10 folders shared with chosen devices; appears as a network drive / in Files; per-folder device lists |
| **Network drives** | Mount remote shared folders in Explorer |

## Transfers

- **fx** (old): one HTTPS stream on the session port, or `file.chunk` on the session.
- **fx2** (2.5+): dedicated utility process and HTTPS server, parallel ranges, hashed while streaming, resume from bytes already received.
- One transfer list supports **pause, retry, reorder, cancel**, progress and history.
- **Encryption on the wire** by default; an option allows unencrypted LAN transfers on both sides (not recommended).
- Large files continue after interruption; partial data is reused.
- Files arrive in the **Received files** folder (configurable in General › Startup), or are pasted into the app in front.

## Flick specifics

- Pull away threshold: 80 px; throw must reach the border within 1.5 seconds; only the border counts.
- Held at the edge, files are half on each screen with a light and softened screen edge; pulling back cancels.
- **Bend and glow** default animation, or None; the plugin adds nine more (Tide, Aurora, Petals, Constellation, Confetti, Sound bars, Frost, Fireflies…).
- Settings: “Allow flicking to this device”, “Flick animations”, “Save files to” (Android); on computers Flick and File Shelf are modules that can be switched off.
- `files.flickOpen` (off): a flick lands in the folder in front or is pasted into the app in front.
- Batch IDs start with `flick-`; progress is shown on both sides.

## TwinDesk Drive specifics

- Default folder `~/TwinDesk Drive`; each device keeps a full copy and swaps changes when connected.
- Folder watcher, index and timers only exist while Drive or a shared folder is on (`shared/drive-host.js`, `shared/drive.js`, `shared/drive-link.js`).
- Conflict edits keep both copies; deleted files go to Trash/Recycle Bin.
- Android/iPhone/iPad sync on their Files page; older phone apps can browse shared folders read-only.
- Shared folders: `{id, name, path, devices}`; empty path means `~/TwinDesk Folders/`; up to 10; invitations can be declined.

## Pages and modules

- [[02 UI/Pages/files - File Sharing]]
- [[02 UI/Pages/pfiles - Phone Files]]
- [[02 UI/Pages/mount - Mount]]
- [[02 UI/Pages/drop - Drop]]
- Source: `windows/ui-files.js`, `windows/filedrop.js`, `windows/filerecv.js`, `windows/dragrecv.js`, `windows/fclip.js`, `windows/fetchfile.js`, `windows/smb.js`, `shared/flick*.js`, `shared/drive*.js`, `shared/ui-drive.js`, `shared/ui-shelf.js`, `shared/ui-qrshare.js`.
- Docs: `docs/flick.md`, `docs/drive.md`.

## Native TwinDesk v0.1 status

**Partial — working native transfer.**
- File picker + drag-and-drop queue; chunked transfer to a connected native peer; local “send to this PC” copy into the Received folder for testing; pause/cancel; progress and persisted transfer list; open Received folder.
- Not yet: Flick, Drive, shared folders, File Shelf, QR share, Explorer integration, resume, encryption layer, images/clipboard files, network drives. Phase 3 of [[04 Migration/Migration Roadmap]].
