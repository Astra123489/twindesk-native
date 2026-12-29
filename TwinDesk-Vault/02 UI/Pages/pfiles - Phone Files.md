---
type: "page"
id: "pfiles"
title: "Phone Files"
group: "Devices"
source: "upstream/shared/ui-pfiles.js#L16"
native_status: "working"
tags: ["twindesk", "page", "devices"]
---

# Phone Files (`pfiles`)

> **Group:** Devices · **Source:** `upstream/shared/ui-pfiles.js` line 16 · **Native status:** `working`

## What it is

Browse the phone’s storage and copy files both ways. No wireless debugging needed.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Phone Files page (Mac, PC and Linux): the phone's storage, folder by folder, through TwinDesk on
> the phone with All files access (Hub.kt, FsBrowse.kt there), so no ADB: Mount is the drive in the
> file manager, through ADB. Open a folder, Save files and folders here (into Downloads, as Send
> does), Upload into the folder that's open (or drop files on it), drag a file or folder out of the window
> (UI.dragOut), New folder, Rename, Delete.
> On USB, Wi-Fi or Wi-Fi Direct; over Bluetooth it says so, with Connect with Wi-Fi Direct.
> Shared folders (shared/foldershare.js), both ways: the folder the phone shares opens here in the
> file manager, and a folder here shows in the phone's Files app.

## Registration facts

- shown for `['android', 'ios']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Working** — Native Phone Files page: two-pane two-way file manager — phone storage over ADB on the left (path bar, Browse/Up, new folder, inline rename, two-step delete, Copy to PC, Open folder, Send folder… into the current phone folder) and a folder on this computer on the right (path bar, Open/Up, new folder, inline rename, delete files with confirmation, Send to phone, Open folder). Copies are recorded in the transfer list and activity log. Page labels in all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-pfiles.js` (51 unique). This is the closest static equivalent of walking the page.

- Phone Files
- Browse the phone’s storage and copy files both ways. No wireless debugging needed.
- Up
- Refresh
- Hidden
- Show files whose names start with a dot
- New Folder
- Upload…
- Save
- Rename
- Delete
- All
- Done
- Folder name
- Create
- Cancel
- Explorer
- the file manager
- Open
- Eject
- Open the phone’s shared folder when it shares one
- The phone’s shared folder
- Choose…
- Default
- Share a folder with the phone
- Shared folders
- Saving
- Choose files on the phone, then Import. They go into this folder.
- Back
- {phone}’s shared folder
- Show in {manager}
- Files
- Opening…
- Connecting with Wi-Fi Direct…
- “{folder}”: Open connects with Wi-Fi Direct and shows it in {manager}
- None shared: on {phone}, TwinDesk › File access › Share a folder
- “{folder}”: Open shows it in {manager}
- Share a folder with {phone}
- Couldn’t share: {error}
- Choose {file}
- Folder
- New name
- Storage
- Loading…
- This folder is empty
- {count} chosen
- Import to {folder}
- Save to {me}
- {free} free of {total}
- Take photos with the phone’s camera. Each one comes into this folder.
- Upload from {me}…

## IPC / bridge calls used

`hub`, `importCancel`, `pathsOf`

## Source

- `upstream/shared/ui-pfiles.js` (registration at line 16)

## Related

- [[02 UI/Pages/pfiles - Phone Files|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
