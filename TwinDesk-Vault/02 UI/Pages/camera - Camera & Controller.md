---
type: "page"
id: "camera"
title: "Camera & Controller"
group: "Screen & Input"
source: "upstream/shared/ui-camera.js#L86"
native_status: "partial"
tags: ["twindesk", "page", "screen-input"]
---

# Camera & Controller (`camera`)

> **Group:** Screen & Input · **Source:** `upstream/shared/ui-camera.js` line 86 · **Native status:** `partial`

## What it is

The other device’s camera here, and as a camera other apps can pick. A controller shared between computers.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Camera tab (Mac, PC and Linux): its switch at the top turns Camera on (off: nothing of it is
> loaded or runs, and nothing is shared); Start runs the other device's camera here. A
> phone's, back or front, through wireless debugging (phoneview.js openCamera, Android 12 or later;
> the phone's own Camera page starts it too); the other computer's, which it shares only with
> "Let … see this camera" on there (camshare.js). Its picture shows on the page (turned with
> Rotate), in a window with Window (or a click on the picture), and with Virtual camera on, in a
> camera every app here can pick ("TwinDesk Camera", shared/vcam.js), installed the first time
> it's turned on. This computer's own camera goes to the other one the same way.
> Multi-device: the camera that shows here is picked at the top (Receive: the devices sharing one, the
> sidebar's device first), whatever the sidebar selects; this computer's camera goes to every computer picked
> under Share this camera, several at once, while another one's shows here. Phones only send: a phone is
> never offered this computer's camera.

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Camera & Controller page: lists cameras on this computer (PowerShell Get-PnpDevice -Class Camera), Refresh, and opens the Windows Camera app; sharing this camera, viewing another device's camera and gamepad/controller mapping remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-camera.js` (81 unique). This is the closest static equivalent of walking the page.

- Not connected
- Needs wireless debugging: set it up on the Phone page
- No device shares its camera with this one yet
- Through Bluetooth a camera can’t go across: connect over Wi-Fi or a cable
- Turn on “Let {me} see this camera” on {name} first
- Camera & Controller
- The other device’s camera here, and as a camera other apps can pick. A controller shared between computers.
- Open it in a window
- camera.back
- camera.front
- Rotate
- A quarter turn clockwise: here, in its window and in the virtual camera
- Window
- Start
- Camera on {name}
- Mirror
- Flipped left to right, as in a mirror: here, in its window and in the virtual camera
- Quality
- The phone picks its nearest size. Higher needs a good connection
- Light
- Zoom out
- Zoom in
- Snapshot
- Save the picture as it shows here
- Light and zoom
- Receive a camera from
- The devices sharing their camera with this one
- Virtual camera
- Remove
- Send to
- The camera other apps pick
- Share this camera with
- Share this camera
- Change
- Let {name} see this camera
- The default camera
- Camera
- Which camera on {me} it shows
- Stop
- {name} is viewing it now
- The camera is on while it’s running there
- Camera on {me}
- Take a photo
- Take a photo with the phone
- Its camera opens. The photo comes here, copied and ready to paste, and is kept with received files
- Scan document
- Scan a document with the phone
- The phone’s camera scans pages into a PDF. It arrives with received files
- Controller
- Off: turn on Camera with the switch on its tab
- Press Start to run the camera on {name} here
- It stopped: {error}
- Turn on “Let {me} see this camera” on {name}
- It didn’t start: {error}
- unknown
- {name} stopped its camera
- Starting the phone’s camera…
- Asking {name} for its camera…
- Light ✓
- Window ✓
- Turned {degrees}°. Click the picture or Window for a window of its own
- Checking…
- Removing…
- Sharing now: in Zoom, Teams, the browser…, choose only {camera} as the camera
- Ready: the camera running here goes to {camera}. Choose only that one in the app you call from
- Off: the picture stays in TwinDesk. On: it’s also {camera}, a camera other apps can pick
- {name} (phone)
- No camera shared with this computer
- Camera on {device}
- Share this camera with other computers
- Shared with {names}
- Shared with nobody yet: Change picks who
- Shared with every computer
- {name} can run it there. A popup says so here when it does
- Off: nobody sees it
- {device} is viewing it now
- Starting…
- info
- 720p
- 1080p
- 4K

## IPC / bridge calls used

`camera`, `onCamPreview`, `phoneCamera`, `phonePick`, `scanDocument`, `setPads`, `takePhoto`

## Source

- `upstream/shared/ui-camera.js` (registration at line 86)

## Related

- [[02 UI/Pages/camera - Camera & Controller|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
