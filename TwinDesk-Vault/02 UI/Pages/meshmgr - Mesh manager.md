---
type: "page"
id: "meshmgr"
title: "Mesh manager"
group: "Multi-device"
source: "upstream/shared/ui-meshmgr.js#L292"
native_status: "partial"
tags: ["twindesk", "page", "multi-device"]
---

# Mesh manager (`meshmgr`)

> **Group:** Multi-device · **Source:** `upstream/shared/ui-meshmgr.js` line 292 · **Native status:** `partial`

## What it is

The computers that accepted this one as their manager

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Mesh managers (shared/mesh-mgr.js) and Biometric unlock from this computer (shared/unlock-client.js):
> MeshManagers.create()   the card at the bottom of Multi-device. Every edition: a manager asking to add
> this computer (Accept, Decline) and who manages it (Revoke). Mesh manager mode: TwinDesk Professional or a
> Mac, turned on after a warning (grayed out in the standard build, with where to get Pro); then every
> other computer to add, each asked on its own screen, and under each its Biometric unlock (off; only a
> TwinDesk Professional computer; that computer accepts the risk). state.mgr
> UnlockPeers.create({ on(v), unlock(id) })   Unlock other computers: the switch and the computers this one
> may unlock (Touch ID on a Mac, Windows Hello). state.unlocker. One-to-one: on Overview
> The Mesh manager page: only while Mesh manager mode is on (state.mgr.on): the computers that
> accepted it, Lock, Sleep, Restart, Shut down, Wake, Unlock, and Unlock all.

## Native TwinDesk status

**Partial** — Native Mesh manager page: this computer can opt in (off by default) to let paired computers connected over the encrypted peer session lock (LockWorkStation), sleep (SetSuspendState), restart or shut down it — every request is checked against the switch and announced in notifications and activity; the page lists connected computers with Lock / Sleep / Restart / Shut down / Restart as admin buttons (the last asks the remote computer to relaunch elevated, UAC prompt there), two-step confirmation, request ids and replies, plus recent mesh/connection events. Per-computer consent prompts, biometric unlock and remote wake remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-meshmgr.js` (78 unique). This is the closest static equivalent of walking the page.

- Cancel
- Mesh managers
- Make this computer a mesh manager?
- It can then lock, sleep, restart and shut down the computers you add, and unlock those that allow it. Each computer is added only when someone accepts on that computer.
- Use it only with computers you own. Turning it off lets every computer go.
- Turn on
- Let {computer} manage this computer?
- {computer} can then lock, sleep, restart and shut down this computer. You can revoke it here any time.
- Accept
- Let {computer} unlock this computer?
- Whoever can sign in on {computer} with Windows Hello or Touch ID can then open this computer’s lock screen without its password.
- Then add {computer} under Biometric unlock on this computer.
- Accept the risk
- {computer} asks to manage this computer
- {computer} asks to unlock this computer
- Lock, sleep, restart and shut down
- With Windows Hello or Touch ID, without this computer’s password
- Decline
- Managed by {computer}
- Power
- Biometric unlock
- Revoke
- Mesh manager mode
- Make this computer the admin device of the mesh: lock, restart, shut down and unlock the others that accept it. Download TwinDesk Professional (free) to use it.
- Get TwinDesk Professional (free)
- Off. Make this computer the admin device of the mesh: it locks, restarts, shuts down and unlocks the computers that accept it
- On. Add computers below; each one accepts on its own screen
- Turn off
- Add {computer}
- Not connected
- An older TwinDesk there
- Not added
- Options for {computer}
- Only a computer running TwinDesk Professional (free) can be unlocked
- Once {computer} accepted this manager
- No other computer yet
- Unlock other computers
- Windows Hello
- Touch ID
- Set up Windows Hello on this PC first
- Set up Touch ID on this Mac first
- {how} unlocks TwinDesk Professional computers that allow it. Add this computer from their Biometric unlock page
- Off: other computers can’t ask this one to unlock them
- Not added yet: add this computer from its Biometric unlock page
- No Biometric unlock there
- Locked
- Unlocked
- Unlock
- Confirm with {how}…
- {action} {computer}?
- Anything open on {computer} that isn’t saved may be lost.
- Off. Turn it on, then {computer} accepts the risk on its own screen
- Waiting for it to accept the risk
- This computer can’t confirm with Windows Hello or Touch ID
- Turn on Unlock other computers to confirm with {how}
- Add this computer on {computer}: Biometric unlock › Add a device
- Locked. Unlock confirms with {how}
- Mesh manager
- All computers
- Not added. Add it here; it accepts on its own screen
- Added
- Connected through another computer: connect it to this one directly
- Waiting for it to accept
- Managed by this computer
- Wake
- Lock
- Sleep
- Restart
- Shut down
- The computers that accepted this one as their manager
- Unlock all
- Computers
- Connected
- Accepted: {features}
- No computer added yet
- Add computers in Multi-device › Mesh managers; each one accepts on its own screen
- info
- warn

## IPC / bridge calls used

`openLink`, `setMgr`, `unlocker`

## Source

- `upstream/shared/ui-meshmgr.js` (registration at line 292)

## Related

- [[02 UI/Pages/meshmgr - Mesh manager|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
