---
type: feature
tags: ["twindesk", "feature", "notifications"]
---

# Notifications

See one device's notifications on another, as native OS notifications or in TwinDesk's own richer pop-ups, and act on them.

## Behaviour

- **Directions:** send this device's notifications / receive others' notifications; the page master switch controls both. Per-pair choices are synchronised (`pair.sync`).
- **Presentation:** native OS notifications on the other side, or TwinDesk pop-ups with **Reply**, action buttons, pictures and live progress.
- **Content privacy:** “Hide message text” / “Only the app and the title”.
- **Per-app rules:** Show, No pop-ups, or Hide; apps appear after their first notification while sending is on; rules can be set for phone apps too.
- **Quiet hours / pause on a schedule.**
- **One-time codes:** automatically copied to the clipboard when detected.
- **Disconnect alerts:** native notification when a link drops.
- **Activity timeline:** notifications join clipboard, files and calls in newest-first history (`shared/timeline.js`, `ui-timeline.js`).
- **Android:** reply from the computer, dismiss/answer actions, live progress, pictures, per-app rules; also works the other way.
- **iPhone (ANCS over Bluetooth):** notifications, incoming calls, now playing and battery without the app; app-only ANCS rules apply. Calls/Messages pages use ANCS data.
- **Mesh:** one notification pool; your phone buzzes and every computer shows it.

## Pages and modules

- [[02 UI/Pages/notifications - Notifications]]
- [[02 UI/Pages/activity - Activity]]
- Source: `windows/ui-notifs.js`, `windows/notifs.js`, `shared/notifrules.js`, `shared/ui-notifrules.js`, `shared/battery-alerts.js`, `shared/disconnect-alerts.js`, `shared/ui-notification-*.js` (if present), `windows/ui-phone.js`.

## Native TwinDesk v0.1 status

**Partial.** The native app has an in-app **Notifications** center that records native events (peer connected, clipboard received, file received, pairing, errors) with unread badge and clear. It does not yet mirror Windows toast notifications, phone notifications, per-app rules, quiet hours, OTP copy, reply actions or produce native OS toasts. Phase 3–5 of [[04 Migration/Migration Roadmap]].
