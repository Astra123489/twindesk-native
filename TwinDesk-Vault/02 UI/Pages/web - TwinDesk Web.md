---
type: "page"
id: "web"
title: "TwinDesk Web"
group: "Multi-device"
source: "upstream/shared/ui-web.js#L105"
native_status: "partial"
tags: ["twindesk", "page", "multi-device"]
---

# TwinDesk Web (`web`)

> **Group:** Multi-device · **Source:** `upstream/shared/ui-web.js` line 105 · **Native status:** `partial`

## What it is

Use an iPhone, iPad or any device with a web browser with this computer: no app to install. Pair it once with the QR code.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> TwinDesk Web in the window (Mac, PC and Linux; state.web from shared/web/webwire.js):
> - TwinDesk Web: the switch, the QR code and pairing code, the addresses, what web devices may do,
> and the paired devices (rename, forget).
> - AirPlay & SMB: this computer's shared folder for the Files app on an iPhone (and any SMB client).
> - Each web device's own pages, shown in place of the sidebar's when its tile (UI.webTiles) is
> picked: Overview, Connection, Share and Receive screen, Remote, Clipboard, Notifications, Files,
> Drop, Audio and Camera, each with this device's own settings (state.web.devices[].allow).
> The shell (ui-start.js / app.js) shows the device pages (def.web) while UI.webDev is set.

## Heading

twindesk.local (TwinDesk Web)

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native TwinDesk Web (basic): opt-in local HTTP server with a live status page, JSON APIs (/api/status, /api/health, /api/files, /api/activity, /api/clipboard, /api/peers, /api/routes) and POST /api/notify (browser notifications into this PC's inbox + toast), a Drop form, a Send clipboard text form (sets this PC's clipboard + syncs to peer) and Received-files download + browser file upload (multipart, ≤ 8 MB) into Received + a token-protected /screen.png snapshot of the primary display, remote control from the page via POST /api/input (click snapshot, touchpad slide/tap/drag/right-click, keys, typed text) and live ~1 fps screen refresh, named per-browser tokens (add / copy URL / revoke, full or read-only permissions, last-used tracking), request counters and nosniff/no-referrer headers. Served over HTTPS with the app's self-signed certificate by default (toggle web_https, restart) and protected by an auto-generated access token in the URL/QR (401 otherwise; small sign-in form). Full per-browser pairing, screen, image clipboard, remote, Deck and plugins are not yet ported. Page labels (access card, named browser tokens, Works today / Not yet ported lists, try-it note) translated into all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-web.js` (271 unique). This is the closest static equivalent of walking the page.

- this computer
- Browser
- Copy
- Copied
- Last seen {when}
- Connected · in the background
- Connected
- Screen Mirroring
- Swipe down from the top right corner
- Tap Screen Mirroring
- On the iPhone or iPad
- On an iPhone with a Home button, swipe up from the bottom edge instead.
- Select {target}
- Scan the QR code with the phone’s camera, or open one of the addresses below and enter this code.
- Pair a device
- Pairing code
- New Code
- Type in the browser
- Secure address
- Address
- Certificate
- For the secure address, install TwinDesk’s certificate once on the device: its page offers it. Notifications and installing to the Home Screen need it.
- Addresses
- New devices can
- View this screen and play its audio
- One device at a time. Extend adds a separate display for it.
- Control this computer
- Mouse and keyboard from the screen viewer, and the Remote page’s touchpad, keyboard and gamepad.
- Use their cameras on this computer
- The video appears on the device’s Camera page and in TwinDesk Camera.
- Use their microphones on this computer
- Plays into a virtual audio cable when one is installed (BlackHole, VB-Cable), else the speakers.
- Paired devices
- Visit twindesk.local
- Turn on TwinDesk Web, then type it in the browser on an iPhone, iPad or any device on this network.
- Another computer on this network answers to twindesk.local now: open one of the addresses below instead.
- Type it in the browser on an iPhone, iPad or any device on this network: it opens the pairing page.
- opens the pairing page, then moves to this computer’s own address
- also
- Secure
- Not secure
- Notifications on
- Open
- Forget
- No devices yet
- Paired devices appear here and in the sidebar.
- Mirror the Mac with AirPlay, no app needed
- Turn on Receive AirPlay
- AirPlay settings
- Hide
- the Mac
- On {mac}, open Control Center (top right of the menu bar) and click Screen Mirroring.
- Pick {name}. The Mac’s screen and its sound show in a window here.
- Or choose Use As Separate Display there, for a second screen. Over Wi-Fi or a cable between the two.
- {device} is mirroring now.
- Receive AirPlay is on: the Mac lists {name}.
- Receive AirPlay is off, so the Mac doesn’t list this computer yet.
- Share a folder
- Folder
- Choose…
- Server address
- User name
- Password
- Shown on the device’s Mount page in TwinDesk Web, with the steps.
- Folder sharing (SMB)
- On the iPhone or iPad, open Files, tap ••• and choose Connect to Server.
- Enter the server address, choose Registered User, and enter the user name and password.
- The folder stays under Shared in Files.
- In the Files app
- AirPlay Receiver
- This Mac receives AirPlay itself: System Settings › General › AirDrop & Handoff › AirPlay Receiver. An iPhone or iPad then mirrors to it from Control Center.
- Receive AirPlay
- Mirroring
- Stop
- Music from apps
- Spotify, Music, YouTube and other apps can play to this computer as a speaker, from their AirPlay button.
- Mirroring sound
- A mirrored screen’s sound from this computer’s speakers. Off: the picture only (the window’s Sound button mutes just that session).
- Open full screen
- The mirrored screen fills the display. Esc leaves full screen, F11 goes back.
- AirPlay
- Working…
- Shared as {share}
- Asks for an administrator password once.
- Turn on TwinDesk Web to get this computer’s network name
- On iPhone or iPad: Control Center › Screen Mirroring › {name}. The screen and its sound show in a window here.
- Shows an iPhone’s, iPad’s or Mac’s screen here with Screen Mirroring, for anyone on the same network.
- Playing
- over Ethernet
- over Wi-Fi
- {name} · since {when}
- AirPlay couldn’t start: {why}
- Live
- Connecting…
- Off
- Send files
- Drop
- Stop screen
- Disconnect
- Shortcuts
- Clipboard
- See all
- Drop files here
- Name
- This device
- How this device appears on this computer
- Ends the connection. The device stays paired and reconnects when Connect is pressed on it.
- Forget this device
- Removes the pairing on both devices, with its messages and file list. Connecting again requires a new pairing code.
- {value} ms
- To {name}
- {name} is not connected
- File transfer is turned off for this device
- Files appear on the device’s Files page until they are saved.
- You
- No messages yet
- Clipboard sharing is turned off for this device
- Nothing copied yet
- Messages
- Files
- Notifications
- None
- Connection
- Offline
- Alerts
- Now
- Extended screen
- Mirroring screen
- Remote
- Paired
- As the device asks
- Status
- Extend
- Main display
- Display
- The display shown in Mirror mode. Extend always adds a separate display.
- Auto
- Low (4 Mbps)
- Medium (8 Mbps)
- High (12 Mbps)
- Very high (20 Mbps)
- Highest (30 Mbps)
- Share screen
- Allow this device to view this screen
- Includes this computer’s audio when the device requests it.
- Allow this device to control this computer
- Mouse, keyboard and pen from the screen viewer, and the Remote page.
- Allow this device to open apps
- Opens this computer’s apps there, each in a window of its own. Needs control.
- Sharing
- Highest resolution
- The picture never goes above this, whatever the device picks.
- Frame rate
- 60 for video and games, 30 saves battery and Wi-Fi.
- Quality
- More is sharper on a strong Wi-Fi; less holds up on a weak one.
- Adds a separate display that matches the device’s screen
- Not available while this screen is shared with the other computer
- Mirrored screen
- Sound only
- Not watching
- Automatic
- Show Window
- How to start
- Receive screen
- Allow screen sharing from this device
- Its screen opens in a window here. Closing the window ends the session.
- Window
- Open in full screen
- The window fills this display when sharing starts. Press Esc to leave full screen.
- Keep on top
- The window stays above other windows.
- Play audio
- Plays the shared tab or screen audio when the device includes it.
- Maximum resolution
- The highest resolution the device sends. Applies the next time it starts sharing.
- 60 fps for video and animation, 15 fps for documents and slides on a weak network.
- Not sharing
- iPhone and iPad share their screens with AirPlay: on the device, open Control Center › Screen Mirroring and choose this computer.
- On the device, open Send Screen in TwinDesk Web and choose Start Presenting. The browser asks which screen, window or tab to share.
- Real gamepad
- Touchpad, keyboard and gamepad on the device’s Remote page, and the pointer and keyboard in its screen viewer.
- Gamepad
- Not available on this computer. The gamepad’s buttons send keys instead.
- Off. The gamepad’s sticks and buttons send keys and mouse input.
- On. The device’s gamepad appears to games as a controller ({controller}).
- Xbox 360 Controller
- On. Ready when the device opens its gamepad.
- In use
- Open on the device
- Not open on the device
- On this computer’s clipboard
- Send this computer’s clipboard to it
- Text copied on this computer appears on the device’s Clipboard page, and as an alert when TwinDesk Web is in the background.
- Receive the device’s clipboard
- Text and photos sent from the device (its Clipboard page or a Shortcut) are placed on this computer’s clipboard.
- Empty
- On the device
- Send this computer’s notifications
- Notifications appear on the device’s Notifications page, and as alerts when TwinDesk Web is in the background. The device chooses which kinds it is alerted for.
- Turned off on the device (Notifications page)
- On, with alerts in the background
- On. Shown while TwinDesk Web is open
- Save them in
- Default
- Drop files here to send
- Receive files from this device
- Each file is also available to the Paste Files shortcut: press it in a folder or app to paste it there. Photos are placed on the clipboard too.
- Nothing yet
- Transfers
- Received
- Saved on {name}
- Sending… {p}%
- Waiting for {name} to save it
- Show
- Cancel
- Remove
- or click to choose. They wait on {name}’s Files page until it saves them.
- The received files folder (Files › Save to)
- Message
- Send
- Clear All
- Delete
- Save…
- Open · right-click to show in the folder
- Capture engine
- Mute this computer while sending
- Its speakers stay silent while its sound plays on another device.
- Capture
- Restart TwinDesk to use it.
- Computer audio
- Allow this device to play this computer’s audio
- With the screen, or on its own from the device’s Audio page.
- Microphone
- Use the device’s microphone on this computer
- Routed to a virtual audio device when one is installed (BlackHole, VB-CABLE); otherwise played through the speakers.
- Camera
- Use the device’s camera on this computer
- In other apps
- Video apps on this computer can select TwinDesk Camera (Camera › Virtual Camera) to use it.
- Overview
- TwinDesk Web
- Not connected
- {name} is extending this screen
- {name} is viewing this screen
- Paired. It connects when TwinDesk Web is opened on it. {when}
- Pair a Device…
- No web devices yet
- Pair an iPhone, iPad or any browser with the QR code in TwinDesk Web.
- Turn on TwinDesk Web to pair an iPhone, iPad or any browser.
- Extending
- Viewing
- In the background
- info
- twindesk.local (TwinDesk Web)
- Use an iPhone, iPad or any device with a web browser with this computer: no app to install. Pair it once with the QR code.
- AirPlay & SMB
- This computer’s shared folder in the Files app on an iPhone or iPad, and AirPlay.
- This computer’s screen on the device. The device starts it from its Receive screen page.
- 30 fps
- 60 fps
- The device’s screen in a window on this computer. The device starts it from its Send Screen page.
- 15 fps
- Use the device as a touchpad, keyboard and gamepad for this computer.
- Copy on one, paste on the other.
- This computer’s notifications on the device.
- Files from the device, and where they go.
- Messages and files with this device. Drag files here to send them.
- Audio
- This computer’s sound on the device, and the device’s microphone here.
- The device’s camera on this computer. It starts from the device’s Camera page.

## IPC / bridge calls used

None captured statically (page is driven by shared UI modules or direct DOM state).

## Source

- `upstream/shared/ui-web.js` (registration at line 105)

## Related

- [[02 UI/Pages/web - TwinDesk Web|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
