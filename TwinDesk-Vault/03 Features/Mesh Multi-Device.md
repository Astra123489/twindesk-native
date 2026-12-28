---
type: feature
tags: ["twindesk", "feature", "mesh", "multi-device"]
---

# Mesh & Multi-Device

**TwinDesk Mesh** connects every device at once, each talking directly to the others with no hub. Turn it on in **Multi-device**; off again restores everything as it was. For just two devices, one-to-one mode is lighter.

## Capabilities

- **One mouse, every screen:** line devices up on one map; the pointer travels PC → Mac → Linux → phone, crossing only where monitors touch, even through an offline device.
- **One clipboard:** copy on any device, paste on any other; newest copy wins.
- **One notification pool:** a phone buzzes and every computer shows it.
- **Pair once, join all:** a new device paired with one computer meets the rest automatically.
- **Every screen, anywhere:** drag any of this computer's screens onto any device's monitor; one screen to several devices or two to one monitor; up to ten virtual displays.
- **Jump with a shortcut:** 2–4 keys put the pointer straight on any device.
- **Per-device features:** sound, microphone, camera, clipboard, notifications, files each device at once; **Who shares what** matrix.
- **Mesh managers:** one computer (or phone) locks, sleeps, restarts or shuts down others — each only after the target accepts on its own screen. Requires Professional on Windows/Linux.
- **Pages follow the device:** pick a TV or browser and unusable pages stay one click away under the computer that can use them.
- **ReZume** works with one chosen mesh partner at a time; the choice is mutual between computers.
- **Shared folders / Drive** and fast HTTPS files work in mesh; files dragged to more than one device at a time are not yet supported.
- Phones connect to one computer at a time; Linux joins over the same Wi-Fi only. Mesh uses the **tdv2** lane in Node.

## UI

- `multi` (Multi-device) page: enable switch, mesh graph/map, nearby and joined devices, managers, per-device sharing.
- `meshmgr` (Mesh manager) page: computers that accepted this one as manager, with power actions.
- `shared/ui-meshmgr.js`, `mesh-intro.js`, `shared/ui-multi.js` / `windows/mesh/ui-multi.js`, `shared/mesh-*`, `docs/mesh.md`, `docs/mesh-graph.md`.

## Pages and modules

- [[02 UI/Pages/multi - Multi-device]]
- [[02 UI/Pages/meshmgr - Mesh manager]]
- [[02 UI/Pages/phone - Phone]] (mesh variant)
- Source: `windows/ui-multi.js`, `windows/mesh/`, `shared/ui-meshmgr.js`, `shared/deck-agents.js`, `docs/mesh.md`.

## Native TwinDesk v0.1 status

**Planned.** The native protocol is deliberately star/one-to-one (one connected peer at a time) in v0.1. Multi-peer routing, shared map, mesh managers and merge semantics are phase 5–6 in [[04 Migration/Migration Roadmap]].
