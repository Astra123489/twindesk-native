---
type: "page"
id: "rezume"
title: "ReZume"
group: "Devices"
source: "upstream/shared/ui-rezume.js#L93"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# ReZume (`rezume`)

> **Group:** Devices · **Source:** `upstream/shared/ui-rezume.js` line 93 · **Native status:** `partial`

## What it is

Pick up where you left off on your other device.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> ReZume tab (Mac, PC and Linux; with a computer or a phone, shared/rezume.js): go on here with
> the tab, document or phone app in use on the other device, and the other way round. Its switch at
> the top turns it on (off until then: nothing is looked at, no permission asked). What goes
> (pages, documents, phone apps, opened here in a window with Mirror apps), which ways, and where
> the other side's shows: a notification, the taskbar (the Dock on the Mac), the tray (menu bar),
> this tab and the Apps tab / Phone page (UI.rezumeCard, the card they show too). Between two
> computers, also an app's own window (off by default) and documents edited in place; and the two
> allowlists, the apps whose windows and documents may go, with how often each went.

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native ReZume page: explicit handoff of a copied http/https link, an existing file path, or the foreground window title; last offer stored, Open here (links/files), Copy, Dismiss, opt-in; Auto-offer copied links & files sends http/https links and existing file paths automatically when enabled and connected. Page labels (handoff cards, kind badges, offer actions, Share button) translated into all 18 languages. Active browser-tab capture: a 3-second countdown button reads the foreground browser's address bar (Ctrl+L / Ctrl+C, clipboard restored, Esc) in Chrome, Edge, Firefox/Zen, Brave, Vivaldi and Opera and offers the URL as a link (a side-effect-free OmniboxView fast path is tried first). Reading arbitrary apps/documents via UI Automation and mesh partner selection remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-rezume.js` (75 unique). This is the closest static equivalent of walking the page.

- Page
- Document
- Window
- App
- the other device
- Open
- Dismiss
- Continue from {name}
- {app}, in a window here
- Pick up where you left off on your other device.
- ReZume with
- A computer you select also selects this one.
- Multi-device
- Cancel
- ReZume with which device?
- One device at a time
- ReZume goes on with one device at a time. A computer you choose chooses this one too.
- Choose
- Send
- Now
- Web pages
- Videos
- Resume at the same moment
- Documents
- Phone apps
- Open phone apps in a window
- Edit documents in place
- Open the original file on the other computer, so changes are saved where it is stored. When this is off, a copy is opened and removed when TwinDesk quits.
- App windows
- Show an app’s own window from the other computer, for apps without a document or web page
- Continue
- Clear list
- Allow newly found apps
- When this is off, a new app is added to the list but stays blocked until you allow it
- Remove
- Found on {date} · not sent yet
- Send from this device
- Clear
- Shortcut to send what’s in front
- Receive from {name}
- Open received items automatically
- Sharing
- Notification
- Dock
- Taskbar or dock
- Taskbar
- Menu bar
- Tray
- Apps and Phone pages
- Show in
- No device
- {name} (not connected)
- Offered to {name}
- Send to {name}
- Wayland gives apps no shortcuts of their own.
- Another app uses this shortcut
- The page, document or app in use here opens on the other device.
- This computer can’t send its windows (an Xorg session is needed)
- Turn on App windows on {name} too
- From this computer to the phone
- Needs wireless debugging
- Not connected
- Off here
- Update TwinDesk on {name}
- Off on {name}
- Ready
- Ready · turn on Accessibility on the phone for its apps
- Nothing to send yet
- Select a device under ReZume with.
- ReZume with a computer needs Multi-device off: turn it off on the Multi-device page and connect the two directly. In Multi-device, ReZume works with one phone.
- Getting {item}…
- warn
- info
- {name}
- ReZume

## IPC / bridge calls used

`rezumeDo`, `setReZume`

## Source

- `upstream/shared/ui-rezume.js` (registration at line 93)

## Related

- [[02 UI/Pages/rezume - ReZume|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
