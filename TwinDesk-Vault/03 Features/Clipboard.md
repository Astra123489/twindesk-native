---
type: feature
tags: ["twindesk", "feature", "clipboard"]
---

# Clipboard

Copy on one device, paste on another — instantly or when you switch over. Text and **pictures** (up to 10 MB) both cross. A Recent list keeps the last items; history can optionally persist encrypted across restarts.

## Behaviour

- **Directions:** share this device's clipboard / receive others' clipboard, each on its own switch; per-device choices in a mesh.
- **Timing:** **Instantly** (as soon as you copy) or **When you switch** (as you move to the other computer).
- **Sync:** page-level master switch; per-pair sync follows the other side (`pair.sync`).
- **Pictures:** screenshots (e.g. `Win+Shift+S`) up to **10 MB**, both ways, when the peer is TwinDesk 2.3+; pictures do not cross Bluetooth.
- **Text size cap:** Off / 16 KB / 64 KB / 256 KB; longer text is not sent (clear message shown).
- **Recent list:** 10 / 20 / 50 / 100 items; “move a copied item to the top” option; **Pinned** items always stay.
- **While away:** copies can be queued; queued copies go into the peer's Recent (not onto its clipboard) when it returns; newest wins.
- **Privacy:**
  - Skip copies from password managers (e.g. `keepass.exe`, `bitwarden.exe`).
  - “Leave out these apps” list: anything copied there is not sent or listed.
  - Recent items are never saved to disk by default.
  - Optional encrypted history across restarts (retention from a day up to a year).
- **Clear errors:** “Last item not sent: {reason}”, “Turned off on {device}”, “{count} waiting for {name}”.

## Protocol

- Clipboard messages travel on the TLS session (`shared/protocol.js`): text payloads and picture chunks; the main process clips (`windows/clip.js`), syncs (`shared/clipsync.js`, `clipqueue.js`, `cliprecent.js`) and avoids loops with a guard.
- Password-manager filtering and recent history live in `shared/clipimage.js`, `clipact.js`, `clipput.js`, `clippoll.js`.
- In a mesh the newest copy wins; one notification pool / activity timeline records events.

## Pages and modules

- [[02 UI/Pages/clipboard - Clipboard]]
- [[02 UI/Pages/activity - Activity]]
- Source: `windows/ui-clipboard.js`, `windows/clip.js`, `shared/clipsync.js`, `shared/clipqueue.js`, `shared/cliprecent.js`, `shared/clipimage.js`, `windows/test/clipboard.test.js`.

## Native TwinDesk v0.2 status

**Partial — text and live images.**
- Polls the Windows clipboard (`arboard`) every 500 ms for text and images; text history is persisted in `data.json` with pin, copy, delete and clear.
- **Text sync** both ways with echo guard, auto-apply option, **excluded-app filter** (password-manager process names by default) and **16/64/256 KB** text-size cap.
- **Images:** PNG-encoded up to 10 MB cross live, are decoded and put on the clipboard, and are recorded as placeholder history items (not replayable yet).
- Not yet: encrypted persistent history, per-app queueing, queue-while-away, password-manager format detection, mesh merge semantics. Tracked in phase 3 of [[04 Migration/Migration Roadmap]].
