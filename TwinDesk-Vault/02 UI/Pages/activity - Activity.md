---
type: "page"
id: "activity"
title: "Activity"
group: "Share"
source: "upstream/shared/ui-timeline.js#L15"
native_status: "planned"
tags: ["twindesk", "page", "share"]
---

# Activity (`activity`)

> **Group:** Share · **Source:** `upstream/shared/ui-timeline.js` line 15 · **Native status:** `planned`

## What it is

Clipboard, notifications, files and calls, newest first.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Activity (Mac, Windows and Linux, one-to-one and Multi-device): clipboard, notifications, files
> and calls already in this window's state, newest first. Nothing is fetched. Kept history is opened
> only when this page is actually on screen (the same rule as shared/ui-history.js).

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Planned** — Not yet ported to the native app. Behaviour and UI are fully catalogued here for the migration.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-timeline.js` (15 unique). This is the closest static equivalent of walking the page.

- Activity
- Clipboard, notifications, files and calls, newest first.
- Search activity
- No activity yet
- (whitespace)
- Unknown number
- Calling
- Missed
- Outgoing
- Incoming
- Failed
- Sent
- Copy
- Activity is off: nothing is read or listed. Turn it on with the switch at the top.
- No matching items

## IPC / bridge calls used

`copyHistory`, `copyLiteral`, `copyText`, `history`

## Source

- `upstream/shared/ui-timeline.js` (registration at line 15)

## Related

- [[02 UI/Pages/activity - Activity|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
