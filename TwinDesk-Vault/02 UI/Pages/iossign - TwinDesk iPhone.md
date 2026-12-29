---
type: "page"
id: "iossign"
title: "TwinDesk iPhone"
group: "System"
source: "upstream/shared/ui-ios-sign.js#L86"
native_status: "partial"
tags: ["twindesk", "page", "system"]
---

# TwinDesk iPhone (`iossign`)

> **Group:** System · **Source:** `upstream/shared/ui-ios-sign.js` line 86 · **Native status:** `partial`

## What it is

Install TwinDesk on an iPhone or iPad from {computer} and keep it from expiring, signed with your own Apple ID.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> TwinDesk iPhone (Mac, PC and Linux): TwinDesk for iPhone and iPad signed with the person's own
> Apple ID and installed from this computer, in place of AltStore or Sideloadly (shared/iossign.js,
> ios-signer/). Opt in, and said plainly. Top to bottom:
> the switch, and under it (only while off) the warning, with AltStore recommended;
> on: apps that have expired on the device (TwinDesk among them), with one button that signs them
> all again; a run's progress, step by step, with Apple's questions in it (at the top); the iPhones and
> iPads this computer can reach (cable, Wi-Fi sync, Bluetooth), one picked when there are several;
> Install TwinDesk when it isn't on the device; TwinDesk on the device and Refresh now; automatic
> refresh and its options; the encrypted copy of Apple's session (on by default); Reinstall;
> How this works, as plain paragraphs.

## Native TwinDesk status

**Partial** — Native TwinDesk iPhone page: QR code to open the built-in Web companion on iPhone/iPad, the three upstream iPhone paths with honest status, and the missing-feature list; page labels (QR card, path cards, not-yet list, badges) translated into all 18 languages. ANCS, the iOS app bridge and Apple-ID signing/installing are not yet ported.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-ios-sign.js` (160 unique). This is the closest static equivalent of walking the page.

- this Mac
- this computer
- this PC
- Expired
- {count} days left
- {count} hours left
- TwinDesk iPhone
- Install TwinDesk on an iPhone or iPad from {computer} and keep it from expiring, signed with your own Apple ID.
- the macOS Keychain
- the system keyring
- Windows Data Protection (DPAPI)
- Install TwinDesk on iOS (free Apple ID) and auto-refresh it with {computer}
- Not recommended
- We recommend AltStore for installing and refreshing TwinDesk.
- New to iOS sideloading?
- Use TwinDesk Web instead. It runs in Safari on the iPhone or iPad, with nothing to install, sign or refresh.
- Open TwinDesk Web
- Stop
- Verification code
- Enter the code Apple sent to your trusted devices.
- Continue
- Resend
- Certificate limit reached
- Cancel
- Action required on the iPhone
- Apple requested additional information. Respond on the iPhone to continue.
- Progress
- Password
- Sent only to Apple. Not stored on {computer}.
- Used once to sign in and never stored.
- Refresh all
- Search again
- Devices
- Sign in with
- Install
- Choose an IPA…
- Use TwinDesk
- App to install
- Install TwinDesk
- Refresh now
- TwinDesk
- Update
- Update TwinDesk
- Installed apps
- Refresh automatically
- {computer} sends refresh requests to TwinDesk on the iPhone over Wi-Fi, or over Bluetooth when the app is suspended.
- Less than 1 day
- Less than {count} days
- Refresh when the remaining time is
- Automatic
- Ask first
- Confirmation on the iPhone
- TwinDesk and installed IPAs
- TwinDesk only
- Apps
- Other apps get new profiles; their stored IPA is used only if they must be signed again.
- Retry after a failed refresh
- Store IPAs on {computer}
- Each IPA installed from here is kept, so TwinDesk and other apps are signed again from it instead of being downloaded again. Turning this off deletes the stored IPAs.
- Update TwinDesk automatically
- When a new release is out, {computer} signs and installs it on the device the same way as a refresh. The app and its data stay.
- Automatic refresh
- Other apps cannot read it without your permission.
- Other apps running under your user account can decrypt it.
- Keep a copy of the Apple developer session on {computer} (encrypted)
- View app IDs
- App IDs
- Sign-in server
- An address that starts with https://
- Apple’s sign-in goes through an anisette server. If Apple refuses it (-29004), enter another one you trust; empty uses the usual one. Applies at the next sign-in with a password.
- Apple developer account
- How this works
- AirPlay and the Files app
- Share with an iPhone or iPad
- Receive AirPlay, and show a folder of this computer in its Files app (SMB).
- Open
- Connect
- Install on iPhone
- ANCS settings
- The signing helper is not included in this build of TwinDesk.
- Cable
- Wi-Fi
- Connected to TwinDesk but not available for installation. Connect it to {computer} by cable once and tap Trust; Wi-Fi sync then works without the cable.
- Nearby over Bluetooth — for automatic refresh only. To install TwinDesk for the first time, connect by cable and tap Trust.
- No cable connection
- Connect by cable, unlock it and tap Trust. Install Apple Devices or iTunes from the Microsoft Store if the iPhone or iPad is not detected.
- Connect by cable, unlock it and tap Trust. Wi-Fi sync then works without the cable.
- No devices found
- Connect the iPhone or iPad by cable, unlock it and tap Trust. It is then also reachable over Wi-Fi if Wi-Fi sync is enabled in Finder, Apple Devices or iTunes.
- Select a device
- Several devices are available. Select the one to install to.
- the device
- Reinstall
- Select a device above
- No device connected
- TwinDesk is not installed on {device}
- Reinstall TwinDesk or install another app
- Then sign in with your Apple ID to install TwinDesk.
- Sign in with your Apple ID to install it. The TwinDesk iOS app then requests future refreshes through {computer}.
- Not normally required, as TwinDesk refreshes itself through the iOS app. Use this for a first install with a different Apple ID, or if the app has expired.
- Install {name}
- The saved session ({account})
- The saved session
- Another Apple ID and password
- Saved on {computer} for another device. This device is registered with the same Apple ID.
- Saved on {computer}. No password is needed.
- your iPhone or iPad
- TwinDesk has expired on {device}
- {name} has expired on {device}
- {count} apps have expired on {device}
- It won’t open until it’s signed again, so it can’t refresh itself.
- They won’t open until they’re signed again.
- Expired: {apps}.
- Refresh all signs every app on the device again from {computer}. The apps and their data stay.
- Sign in and refresh all
- {computer} doesn’t see {device} right now. Connect it by cable, unlock it and tap Trust; with Wi-Fi sync on it also works without the cable.
- No Apple session is saved on {computer}. Sign in once; with Keep a copy on, later refreshes need no password.
- With the saved session ({account}). No password is needed.
- Through TwinDesk on the iPhone.
- Skipped: no app ID left this week. Apple frees one on {date}.
- Skipped: no app ID left this week.
- Skipped: a free Apple ID runs 3 apps at a time.
- Skipped: it has to be signed again, and its IPA isn’t stored on {computer}.
- Waiting
- Not reached
- Getting new provisioning profiles
- Signing again: the certificate or Apple ID changed
- Refreshed. Valid until {date}.
- Signed and installed again. Valid until {date}.
- Failed: {reason}
- The operation failed
- Requested by TwinDesk on the iPhone.
- Apple error code: {code}
- Refresh all finished on {device}: {done} refreshed, {skipped} skipped, {failed} failed.
- Created by TwinDesk
- Created by another tool: the apps it signed stop launching
- Until {date}
- Revoke
- Apple ID: {account}
- Session stored on {computer} for {account}
- Nearby over Bluetooth. Refresh now wakes TwinDesk on the device.
- Not signed in. Sign in on the iPhone under TwinDesk › App refresh.
- Not installed
- {latest} is available. {device} has {version}.
- Refresh
- The iPhone shows a notification with the remaining time. Tapping it starts the refresh.
- Refreshes without confirmation while the iPhone is unlocked. When it is locked, a notification is shown instead.
- After 1 hour
- After {count} hours
- Reload
- Loading from Apple…
- {count} registered
- {count} more can be created this week
- Team: {team}
- The app IDs registered for this Apple ID. Free accounts can create 10 app IDs per 7 days.
- Requires the developer session stored on {computer}.
- warn
- altstore.io
- Apple ID
- name@example.com

## IPC / bridge calls used

None captured statically (page is driven by shared UI modules or direct DOM state).

## Source

- `upstream/shared/ui-ios-sign.js` (registration at line 86)

## Related

- [[02 UI/Pages/iossign - TwinDesk iPhone|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
