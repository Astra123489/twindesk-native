---
type: "page"
id: "media"
title: "Photos"
group: "Devices"
source: "upstream/shared/ui-media.js#L16"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Photos (`media`)

> **Group:** Devices · **Source:** `upstream/shared/ui-media.js` line 16 · **Native status:** `partial`

## What it is

See your phone’s photos and videos and copy them here.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Photos page (Mac, PC and Linux): the phone's photos and videos, newest first, a page at a
> time; small pictures only for the tiles on screen; click one to see it big, or play it (a video: fetched whole
> first, shared/phoneout.js); drag one, or the ones selected, out of the window (UI.dragOut); Save copies the
> files here (into Downloads, as Send does); Remove deletes them from the phone (asks once more
> here; without All files access the phone shows Android's own confirmation too). On USB, Wi-Fi or Wi-Fi Direct; over Bluetooth it says
> so and loads nothing (thumbnails there slowed everything else down).
> The settings button opens Photo backup (shared/photo-backup.js on the app's side): the albums
> picked, copied into a folder here, all off until it's switched on.

## Registration facts

- shown for `['android', 'ios']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Photos page: browse phone photos and videos over ADB (folder bar defaulting to /sdcard/DCIM/Camera, Refresh, Up, photo/video counts), preview images as thumbnails, Copy to PC, Copy all new (skips files already in Received) and Open folder; copies land in the transfer list and activity log. In-app video playback, HEIC previews and automatic backup remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-media.js` (61 unique). This is the closest static equivalent of walking the page.

- Photos
- See your phone’s photos and videos and copy them here.
- All
- Videos
- Screenshots
- Select
- Save
- Remove
- Photo backup
- Albums
- Remove from the phone?
- Copy
- Copied
- Share
- Open
- Open with…
- Close
- Stop
- Play
- Fetching…
- This video can’t be played here. Open plays it in this computer’s own player.
- Update TwinDesk on the phone to play its videos.
- Back
- Videos too
- Remove here what’s removed on the phone
- Back up to {me}
- Copies the albums you pick into a folder on {me}, a folder for each album. New photos follow whenever the phone is connected over USB or Wi-Fi.
- Off: photos only.
- Moves {me}’s copy to the Recycle Bin. Only copies this backup made and that weren’t changed here.
- Moves {me}’s copy to the Trash. Only copies this backup made and that weren’t changed here.
- Show
- Change…
- Default
- Folder
- Back up now
- Status
- Saving
- No albums yet
- They show here once the phone is connected over USB or Wi-Fi.
- Switch on Photos at the top of this page first.
- Connect {phone} to set up Photo backup.
- Photo backup works over USB or Wi-Fi, not Bluetooth.
- Update TwinDesk on {phone} to use Photo backup.
- Off
- Pick the albums to back up below.
- Copying, {count} to go
- Looking for new photos…
- The folder can’t be written. Choose another one.
- Waiting for the phone
- Video
- Done
- Save {count} to {me}
- Saving {count} to {me}’s {folder}…
- Removing {count}…
- Open it in this computer’s app for pictures
- Actual size
- Zoom in
- Remove from the phone
- Tap the notification on the phone to remove {count} more
- {count} couldn’t be removed
- Save to {me}

## IPC / bridge calls used

`hub`

## Source

- `upstream/shared/ui-media.js` (registration at line 16)

## Related

- [[02 UI/Pages/media - Photos|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
