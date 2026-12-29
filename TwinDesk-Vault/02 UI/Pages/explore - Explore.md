---
type: "page"
id: "explore"
title: "Explore"
group: "Start"
source: "upstream/shared/ui-explore.js#L68"
native_status: "working"
tags: ["twindesk", "page", "start"]
---

# Explore (`explore`)

> **Group:** Start · **Source:** `upstream/shared/ui-explore.js` line 68 · **Native status:** `working`

## What it is

(no page description in source)

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> Explore (Mac, Windows, Linux; one-to-one and Multi-device): what TwinDesk does with each kind of device,
> before one is connected. Pick a kind: its features, each with its page's own scene (shared/feature-art.js),
> what it needs, Connect device, and Preview pages: the sidebar then shows that kind's real pages as they
> are with the device (shared/ui-kinds.js, UI.preview), read-only until one is connected, with a bar on top
> to stop. The features are the setup's (shared/ui-welcome.js, TwinFeatures).
> UI.explore('android')   UI.previewKind('ios') / UI.previewKind(null)

## Heading

Explore TwinDesk

## Native TwinDesk status

**Working** — Catalog page implemented natively; content is generated from the upstream inventory. Page labels (badges, filters, status words, empty state, footer) translated into all 18 languages, and relative timestamps are localised everywhere in the app.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-explore.js` (10 unique). This is the closest static equivalent of walking the page.

- Connect device
- Preview
- Stop preview
- Previewing {kind}
- How this page looks with one connected. Nothing changes until you connect.
- Device type
- {count} features
- {count} features. Preview its pages without a device, or connect one.
- Explore
- Explore TwinDesk

## IPC / bridge calls used

None captured statically (page is driven by shared UI modules or direct DOM state).

## Source

- `upstream/shared/ui-explore.js` (registration at line 68)

## Related

- [[02 UI/Pages/explore - Explore|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
