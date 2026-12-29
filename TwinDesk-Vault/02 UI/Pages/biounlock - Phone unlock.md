---
type: "page"
id: "biounlock"
title: "Phone unlock"
group: "System"
source: "upstream/shared/ui-fullkvm.js#L324"
native_status: "partial"
tags: ["twindesk", "page", "system"]
---

# Phone unlock (`biounlock`)

> **Group:** System · **Source:** `upstream/shared/ui-fullkvm.js` line 324 · **Native status:** `partial`

## What it is

Unlock and sign in to this computer with the phone’s fingerprint or Face ID.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Two pages of TwinDesk Professional (docs/full-kvm.md), Windows and Linux, every build:
> - Login & UAC (Linux: Login & admin; id fullkvm, module fullkvm): Off, Signed in (the service: lock
> screen, UAC or polkit prompts, Ctrl+Alt+Del, admin windows) or Always (also the login screen, with a
> machine copy of this computer's pairings). Each change asks for an administrator once. Remote unlock:
> other computers (Touch ID on a Mac, Windows Hello or its PIN) unlock this one; one-to-one with Allow
> other devices, in Multi-device as mesh managers accepted here (Accept, Decline, Revoke).
> - Phone unlock (id biounlock, module phoneunlock): a phone's fingerprint or Face ID unlocks the lock
> screen and signs in at the login screen (shared/fullkvm/unlock-host.js), through Login & UAC's
> service. Only while an Android phone or an iPhone/iPad is the device in session. On Windows,
> TwinDesk's tile is the default sign-in option or one picked from Sign-in options (unlockAsk).
> Both are this computer's own: Login & UAC is hidden with a phone, tablet or TV in session.
> The Professional build's own preload (linux/fullkvm/preload.js, windows/fullkvm/preload.js) gives
> window.tdFullKvm: then the pages work. Without it (the standard build, which carries no service, agent
> or helper of these) the pages are the same, their choices shown but not usable, with a card saying
> they're in TwinDesk Professional (free) only, and the first time one opens in a run a popup offers it.
> The edition keeps a PRO pill beside the app's name. At the bottom, a picture (shared/feature-art.js).

## Registration facts

- shown for `['android', 'ios']`

## Native TwinDesk status

**Partial** — Native Phone unlock page: wakes the phone and sends the unlock swipe (ADB keyevent/swipe), types a digits-only PIN and presses Enter over ADB; biometric unlock from the PC, trusted-device keep-unlocked and remote lock remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-fullkvm.js` (94 unique). This is the closest static equivalent of walking the page.

- TwinDesk Professional (free): Login & UAC, Phone unlock and mesh managers
- Cancel
- Accept the risk
- Upgrade to TwinDesk Professional (free)
- No account and nothing to pay. Install it over this TwinDesk: your pairings and settings stay.
- Not now
- Get TwinDesk Professional (free)
- Only in TwinDesk Professional (free)
- This edition of TwinDesk doesn’t include {what}
- It needs a system service that the standard edition leaves out. Download TwinDesk Professional (free) to use it; your pairings and settings stay as they are.
- Device
- Your Windows password
- Add
- Type your Windows password: Windows needs it to sign you in
- Add a phone
- Add a computer
- key {fp}
- connected
- Remove
- No phone yet
- No computer yet
- Add a connected phone: it asks for its fingerprint or Face ID once
- Add a connected computer: it asks for Touch ID or Windows Hello once
- (through another computer)
- No phone connected
- No computer connected
- Confirm on the device…
- Waiting for the administrator’s approval…
- The device must be connected on this network
- Waiting for the {page} service
- Off
- Signed in
- Always
- Where the mouse and keyboard reach
- Service
- Update
- Version
- Allow other devices to unlock this computer?
- Whoever can sign in on an added computer with Touch ID, Windows Hello or its PIN can then open this computer’s lock screen without its password.
- Off by default. Turn it off any time.
- Allow other devices to unlock this computer remotely
- A Mac with Touch ID, or a PC with Windows Hello or its PIN, connected one-to-one on this network
- Remote unlock
- {computer} asks to unlock this computer
- With Touch ID, Windows Hello or its PIN, without this computer’s password
- Accept
- Let {computer} unlock this computer?
- Whoever can sign in on {computer} with Windows Hello, its PIN or Touch ID can then open this computer’s lock screen without its password.
- Then add {computer} below.
- Decline
- {computer} can unlock this computer
- A mesh manager you accepted
- Revoke
- No mesh manager has asked yet
- A mesh manager asks from its Multi-device page. Accept it here
- What each one does
- As in TwinDesk: the pointer stops at the lock screen, admin prompts and windows run as administrator
- A system service carries the mouse and keyboard to the lock screen, admin prompts (UAC, polkit), Ctrl+Alt+Del and windows run as administrator, while someone is signed in
- Also the login screen, after a restart or sign-out: the service keeps this computer in the mesh with a copy of its pairings, so the others can sign in on it
- Anyone paired with this computer can then approve admin prompts and type on the lock screen. Turn it on only with devices you trust.
- Not in this edition
- Not installed
- Running
- Installed, not running
- this app’s mouse and keyboard go through it
- not connected to this app yet
- Reinstall
- Unknown
- Version {version}
- The service will restart briefly. Your settings and pairings will stay the same.
- Version mismatch
- Choose Signed in or Always above first: the service carries the unlock.
- Turn on Phone unlock?
- A phone you add here can open this computer’s lock screen and sign in without the password. Whoever can unlock that phone with a fingerprint or Face ID can then open this computer.
- Add only phones you own and keep locked. A phone unlocks only the computer it’s connected to.
- Phone unlock
- Unlock this computer with the phone’s fingerprint or Face ID
- Default sign-in option
- In Sign-in options
- On the lock screen
- Ask the phone when the lock screen opens
- Waking the lock or login screen asks the phone by itself. Off: unlock from the phone
- The mouse and keyboard on the lock screen, admin prompts and the login screen.
- Open
- Phones
- Needs {page}
- Turn on {page} first
- Phone unlock works through its system service: choose Signed in or Always there.
- Open {page}
- TwinDesk’s tile is chosen first and asks the phone at once
- Pick TwinDesk under Sign-in options, then it asks the phone. The phone’s Unlock button works either way
- warn
- info
- Unlock and sign in to this computer with the phone’s fingerprint or Face ID.

## IPC / bridge calls used

`openLink`, `set`, `setMgr`, `state`, `unlock`, `unlockAdd`, `unlockAsk`, `unlockDrop`, `unlockOn`, `update`

## Source

- `upstream/shared/ui-fullkvm.js` (registration at line 324)

## Related

- [[02 UI/Pages/biounlock - Phone unlock|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
