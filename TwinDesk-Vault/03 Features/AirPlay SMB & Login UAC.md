---
type: feature
tags: ["twindesk", "feature", "airplay", "smb", "kvm", "security"]
---

# AirPlay, SMB, Login & UAC, Phone Unlock

## AirPlay receiver

Mirror an iPhone, iPad or Mac to a Windows PC or Linux box, or play music to it.

- Page `airplay` (“AirPlay & SMB”) combines the shared folder for the iOS Files app and AirPlay.
- Shared engine: `shared/airplay/`, `windows/airplay*` (if present), `shared/ui-web.js`.
- Requires the Apple AirPlay/RAOP protocols; the Windows build bundles the receiver pieces.

## SMB shared folder

- This computer's shared folder appears in the Files app on iPhone/iPad.
- Windows helper scripts: `windows/scripts/smb-share.ps1`, `smb-unshare.ps1`, `smb-path.ps1`, `windows/smb.js`.
- Controlled from the AirPlay & SMB page with an on/off switch and status badge.

## Login & UAC (`fullkvm`)

- **TwinDesk Professional** installs a system service so mouse/keyboard reach the secure desktop: UAC prompts, lock screen, Ctrl+Alt+Del, elevated windows, login screen after restart/sign-out, polkit on Linux.
- Page shows service state: Off / Signed in / Always; install/remove/status actions; explains it is only in Full KVM builds; offers the free Professional download.
- Module can be switched off in General › Plugins & Modules; a service already installed stays installed.
- Source: `shared/ui-fullkvm.js`, `shared/fullkvm/`, `windows/fullkvm/`, `docs/full-kvm.md`.

## Phone unlock (`biounlock`)

- Unlock/sign in to this computer with a phone's fingerprint or Face ID, Touch ID or Windows Hello.
- On Windows, choose whether TwinDesk's tile is the default sign-in option or picked under Sign-in options; `unlockAsk` controls whether the phone is asked immediately.
- Risk confirmation dialog before enabling; only phones you own and keep locked should be added; a phone unlocks only the computer it is connected to.
- Android phone unlock (from the computer) is the mirror feature — see [[03 Features/Android Bridge]] and `docs/phone-unlock.md`.

## Native TwinDesk v0.1 status

**Planned.** No AirPlay, SMB, secure-desktop service or biometric unlock. Phase 6 of [[04 Migration/Migration Roadmap]]; these are the highest-privilege components and should be ported last with dedicated security review.
