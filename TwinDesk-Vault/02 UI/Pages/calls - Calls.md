---
type: "page"
id: "calls"
title: "Calls"
group: "Devices"
source: "upstream/shared/ui-calls.js#L205"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Calls (`calls`)

> **Group:** Devices · **Source:** `upstream/shared/ui-calls.js` line 205 · **Native status:** `partial`

## What it is

Answer and make your phone’s calls here.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Calls page (Mac, PC and Linux): the phone's calls here — the one going on, calling a name or a
> number, the sound over Bluetooth (this computer as the phone's headset) and the call history.

## Registration facts

- shown for `['android']`
- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Calls page: reads the phone's call log over ADB (content query content://call_log/calls, incoming/outgoing/missed glyphs, duration, clear notice when Android denies access, empty log reads as empty rather than denied — verified live on a Xiaomi Pad 6 / Android 14) and opens the phone's dialer with a number prefilled (am start DIAL tel:). Answering/placing calls over Bluetooth, call notifications and contact sync remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-calls.js` (162 unique). This is the closest static equivalent of walking the page.

- Recents
- Contacts
- the phone
- Starting…
- Off
- Not paired with {phone} over classic Bluetooth: pair them in Bluetooth settings, as below
- Which one is {phone}? Pick it, or pair it below if it isn’t there
- Connecting to {phone}…
- Windows keeps {phone}’s calls for another app: Forget it below and pair it again
- Windows’ privacy settings keep calls from TwinDesk: allow it in Settings › Privacy & security › Phone calls, then Connect
- In Settings › Bluetooth & devices: Add device › Bluetooth, then pick {phone} (the one with a phone icon)
- Back up now
- Show in folder
- Choose folder…
- Once a day while connected
- Back up contacts
- Backing up {done} of {total}…
- Backing up…
- One vCard file with all its contacts, in {folder}
- {count} contacts in {file}, {when}
- Far fewer than before, so the older copy is kept: {file}
- Now
- Answer
- Decline
- Mute
- Sound here
- End
- Silence
- Hold
- Keypad
- Unknown number
- {reason}. The call’s sound is on {phone}
- your phone
- Incoming {app} call
- {app} call · {time}
- Incoming call · {number}
- Incoming call
- Unmute
- Sound on the phone
- Silenced
- Resume
- Calls
- Answer and make your phone’s calls here.
- Enter a number
- Number
- Call
- Default SIM
- SIM
- Delete
- The code is in the phone’s dialer: tap Call there to run it.
- Search contacts
- Show more
- Refresh
- {count} numbers
- No contacts match
- No contacts on the phone
- Talk and listen on this computer
- Talk and listen on {me}
- Connect
- Which phone
- Bluetooth
- Pause what plays here during calls
- Music and videos on {me} pause when a call comes in and play again when it ends
- Automatic
- TwinDesk’s connection
- The phone
- Call sound through
- Ring this computer
- Works without a microphone: answer here and talk on the phone
- Sound
- Find voice chats
- Voice chats in apps and games
- Voice chats
- Needs wireless debugging or a USB cable (Connection)
- Looking…
- No app is in a voice chat now
- Hear one here and talk through this computer’s microphone. Android 13 or later
- Back to the phone
- Open Bluetooth settings
- 3. Confirm the code on both
- Forget
- Forget?
- Recommended
- For every call, once the two are paired
- Without Bluetooth
- Android 13 or later, over wireless debugging or a USB cable. Some phones keep the phone line’s sound to themselves
- 1. Turn on wireless debugging, or connect a USB cable
- Open Connection
- 2. Answer or call from {me}
- The sound comes here by itself. Sound here and Sound on the phone move it
- Not now
- Set up sound
- Enable sound on {me}
- Hear calls here and talk through this computer’s microphone. Bluetooth is the usual way: pair {phone} once. TwinDesk’s connection works without it.
- Hear calls here and talk through this computer’s microphone, over TwinDesk’s connection.
- Not in the Microsoft Store version
- Recent
- Incoming
- Outgoing
- Missed
- Declined
- Blocked
- Voicemail
- No calls yet
- Back
- TwinDesk’s connection needs wireless debugging or a USB cable, and Android 13 or later
- Bluetooth while it’s connected, else TwinDesk’s connection
- Some phones keep the phone line’s sound to themselves. Calls in apps work on more of them
- Talking and listening on {me} over Bluetooth needs the TwinDesk installer from GitHub. Calls sound on {phone}
- Off: calls sound on {phone}
- When {phone} is connected
- Pairing… Confirm the code on {phone} and on {me}
- {phone} and {me} are paired over Bluetooth LE only, which can’t carry a call: Forget below, then pair them again in Bluetooth settings
- {phone} keeps its old pairing with {me}: forget {me} in Bluetooth settings on {phone} (they opened there), then pair them again in Bluetooth settings
- Bluetooth is off on {phone}
- Not paired with {phone} over classic Bluetooth: pair them in Bluetooth settings, as below. TwinDesk connects once they are
- Which one is {phone}?
- Paired with {phone}
- Over classic Bluetooth, which carries the calls’ sound
- 1. On {phone}: Settings › Bluetooth › Pair new device
- {phone} can be found while that screen is open
- 2. Pair from {me}
- In {me}’s Bluetooth settings, add a device and pick {phone}
- Pairing… Confirm it on {phone} and on {me}
- Looking for {phone}… TwinDesk connects as soon as they’re paired
- TwinDesk connects as soon as they’re paired
- {phone} and {me} forget each other, over classic Bluetooth and LE, then pair again from the start
- Answer and make your iPhone’s calls here, over Bluetooth.
- Default
- Sound settings
- Clear
- Calls that come while TwinDesk runs show here
- Reading the iPhone’s contacts…
- Couldn’t read the iPhone’s contacts
- Let this computer have the iPhone’s contacts
- On the iPhone, open Settings › Bluetooth.
- Tap ⓘ beside {me}.
- Turn on Sync Contacts, then press Try again here.
- Try again
- iPhone
- Speaker
- Microphone
- Test
- Open sound settings
- Change them
- Automatic uses this computer’s default speaker and microphone
- Calling from here needs the iPhone’s call line: see above, or Sound settings
- No microphone on this computer
- Calls can’t sound here now
- Calls ring here and you can answer them here, then talk on the iPhone. To talk here too, connect a wired or USB microphone, or pick one in Sound settings.
- Windows plays calls only through wired or built-in speakers and a microphone, with no Bluetooth headset connected. Until then their sound stays on the iPhone.
- Connected as its headset. {me} is in the iPhone’s call audio list
- Not its headset now: this computer needs a microphone and speakers that aren’t Bluetooth
- Connecting…
- Looking for the iPhone’s call line…
- Automatic ({name})
- Not connected now
- Where you hear the call
- None found
- Sends what this computer plays, not your voice. If the call plays on the same sound card, they hear themselves
- Bluetooth: may not work together with the iPhone’s call. If it doesn’t, the call goes back to the iPhone
- What they hear

## IPC / bridge calls used

`ancsDo`, `hub`, `onPhoneLink`, `setAncs`

## Source

- `upstream/shared/ui-calls.js` (registration at line 205)

## Related

- [[02 UI/Pages/calls - Calls|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
