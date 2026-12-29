---
type: "page"
id: "notifications"
title: "Notifications"
group: "Share"
source: "upstream/windows/ui-notifs.js#L7"
native_status: "partial"
tags: ["twindesk", "page", "share"]
---

# Notifications (`notifications`)

> **Group:** Share · **Source:** `upstream/windows/ui-notifs.js` line 7 · **Native status:** `partial`

## What it is

See one computer’s notifications on the other.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Notifications tab: the other computer's notifications here as Windows
> toasts from TwinDesk, and this PC's on the other computer (read from Windows' notification
> database by the helper). Two direction cards, then the apps seen sending.

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — One inbox for this PC and connected computers: in-app inbox plus native Windows toast notifications for connected/disconnected, files, Drop, image clipboard, ReZume and update events (toggle in Settings, test button in Diagnostics). Notifications are shared across the mesh (Wire::Notify), tagged by source and filterable by device. Quiet hours pause toasts and mesh sharing; OTP codes in notification text get a one-click Copy button. Experimental phone notification mirroring over ADB (dumpsys parser) is available from the Phone page; per-app rules and reply actions are not yet ported. Page labels (toolbar, inbox, source filter, quiet hours, activity) translated into all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-notifs.js` (29 unique). This is the closest static equivalent of walking the page.

- Notifications
- See one computer’s notifications on the other.
- Phone battery alerts
- Disconnect alerts
- When the phone’s battery falls to 15% or reaches 100% while charging
- When a connected phone drops and stays away for 5 seconds
- Hide message text
- Only the app and the title
- Show {name}’s notifications on {me}
- Show {me}’s notifications on {name}
- Share this device’s notifications
- Show the other devices’ notifications
- Share notifications with
- Show notifications from
- Open
- Options
- Apps this device sends
- Which apps’ notifications go to other devices
- Only apps on this device. What other devices send is set on them
- {count} shown
- As Windows notifications, from TwinDesk
- Windows’ notification list can’t be read
- Also switches it on the other computer
- {count} sent
- As native notifications there
- Send {app}
- No notifications yet
- Apps show up here after their first notification while sending is on
- info

## IPC / bridge calls used

`muteNotifApp`, `openNotifiedApp`, `setAncs`, `setCell`, `setConsent`, `setNotifs`

## Source

- `upstream/windows/ui-notifs.js` (registration at line 7)

## Related

- [[02 UI/Pages/notifications - Notifications|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
