---
type: "page"
id: "terminal"
title: "Terminal"
group: "Share"
source: "upstream/windows/ui-terminal.js#L7"
native_status: "partial"
tags: ["twindesk", "page", "share"]
---

# Terminal (`terminal`)

> **Group:** Share · **Source:** `upstream/windows/ui-terminal.js` line 7 · **Native status:** `partial`

## What it is

Open a terminal on the other computer.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Terminal tab: shells both ways as two direction cards, with any computer. The other computer →
> here: it opens a shell here (Windows' OpenSSH Server, sshd.js). Here → the other computer: a
> shell there (terminal.js), also as `ssh twindesk` in any terminal.

## Registration facts

- shown for `['computer']`

## Native TwinDesk status

**Partial** — Three modes: local shell, remote commands over the TLS peer session (opt-in on target), and SSH through the system OpenSSH client with saved host/user/port. SSH setup helper: client/sshd/port/key detection, ed25519 key generation + authorized_keys, copyable admin sshd commands, --ssh-setup CLI. Passwordless twindesk alias and an interactive PTY remain. Page labels (target selector, SSH panel, consent switch, output toolbar) translated into all 18 languages.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `windows/ui-terminal.js` (26 unique). This is the closest static equivalent of walking the page.

- Terminal
- Open a terminal on the other computer.
- Set up
- SSH server
- Open Terminal
- Shell on {name}
- In any terminal
- Let {name} open a terminal on {me}
- Open a terminal on {name} from {me}
- Off
- Waiting for {name}
- Asking {name}…
- Ready
- Not available
- Problem
- Running
- Stopped
- Not installed
- Devices
- Setting up…
- Asks for administrator rights once
- Not ready yet
- Set up the SSH server first
- As {user}
- Turn on Remote Login on {name}
- Set up the SSH server on {name}

## IPC / bridge calls used

`openTerminal`, `setConsent`, `setTerminal`, `setupSshd`

## Source

- `upstream/windows/ui-terminal.js` (registration at line 7)

## Related

- [[02 UI/Pages/terminal - Terminal|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
