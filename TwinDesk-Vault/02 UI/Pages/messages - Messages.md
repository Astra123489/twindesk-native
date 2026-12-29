---
type: "page"
id: "messages"
title: "Messages"
group: "Devices"
source: "upstream/shared/ui-messages.js#L76"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Messages (`messages`)

> **Group:** Devices · **Source:** `upstream/shared/ui-messages.js` line 76 · **Native status:** `partial`

## What it is

Read and send your phone’s texts here.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Messages page (Mac, PC and Linux): the phone's conversations on the left, one on the right with
> its texts and pictures, and a box to answer (the phone sends it). New messages come as they
> arrive while Messages is on; their alerts are the phone's own notifications (Notifications).
> A picture goes with a text (Attach, dropped or pasted): an MMS from phones that say
> messages.mms, which also answer group conversations; in a chat app, through the phone (chat.pic).

## Registration facts

- shown for `['android']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Messages page: open the phone's SMS app with number and text prefilled (am start SENDTO + sms_body), read the phone's messages over ADB (content query content://sms, comma-safe body parsing, date/type fields) as a conversation list with newest-first threads, open a thread to read it in order (→ sent, ← received) and reply from the thread box; a clear notice appears when Android denies access and an empty inbox reads as empty rather than denied (verified live on a Xiaomi Pad 6 / Android 14; the 200-row cap is applied when parsing because Android 14's content query rejects --limit), plus a Drop shortcut. True in-app sending without the phone's messaging app, MMS and backups remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-messages.js` (73 unique). This is the closest static equivalent of walking the page.

- Remove picture
- Attach a picture
- Messages
- Read and send your phone’s texts here.
- Search
- Search conversations
- New message
- Save…
- Backing up…
- Saved {messages} messages from {threads} conversations and {calls} calls
- Back up texts and calls
- Earlier messages
- To: a number, or several with commas
- To
- Text message
- Message
- Send
- Answer group conversations on the phone.
- Default SIM
- SIM
- Choose a conversation
- Archive
- More
- Mark as read
- Mark as unread
- Delete from this list
- Delete on the phone
- Delete for good?
- All
- Texts
- Other apps
- Messages (RCS)
- Chat apps in Messages
- WhatsApp, Instagram, Telegram and Messenger next to your texts. Reply from here.
- Chat apps shown
- Reply
- You: {message}
- {sender}: {message}
- Text · {message}
- Nothing found
- Turn on Notifications to see chats here
- No chats yet. They show here as messages arrive.
- Delete
- Delete this chat from the list here (it stays on the phone, and comes back with a new message)
- {app} · Group
- Picture
- Sending…
- Open on the phone: tap Send there
- Not sent: {error}
- Not sent
- Reply here once the phone shows this chat’s notification again.
- Answer this one on the phone: its notification has no Reply.
- Back
- Archived ({count})
- No conversations
- Unarchive
- Allow sending on the phone to answer here
- Read the messages your iPhone gets here, and answer texts, over Bluetooth.
- Chats
- Clear
- this computer
- this PC
- The iPhone doesn’t allow it yet: Settings › Bluetooth › ⓘ beside {computer} › Show Message Notifications.
- Not there? See Linux setup in the iPhone page’s ANCS settings.
- The iPhone doesn’t offer its messages over Bluetooth. Pair it again from its Bluetooth settings.
- The iPhone couldn’t be reached. Keep it near, with Bluetooth on.
- TwinDesk couldn’t tell which number this is, so it sent nothing. Reply on the iPhone.
- Reply to group messages on the iPhone.
- No answer from the iPhone: look there whether it was sent before sending it again.
- It wasn’t sent. Try again.
- Messages that come while TwinDesk runs show here
- Reply in the app on the iPhone: only text messages can be answered here.
- Not sure it was sent

## IPC / bridge calls used

`ancsDo`, `hub`, `iphoneBt`, `notifReply`, `onPhoneLink`, `setAncs`, `setChats`, `textBackup`

## Source

- `upstream/shared/ui-messages.js` (registration at line 76)

## Related

- [[02 UI/Pages/messages - Messages|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
