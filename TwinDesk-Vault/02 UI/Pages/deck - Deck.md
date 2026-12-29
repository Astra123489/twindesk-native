---
type: "page"
id: "deck"
title: "Deck"
group: "Devices"
source: "upstream/shared/ui-deck.js#L35"
native_status: "partial"
tags: ["twindesk", "page", "devices"]
---

# Deck (`deck`)

> **Group:** Devices · **Source:** `upstream/shared/ui-deck.js` line 35 · **Native status:** `partial`

## What it is

Tiles on your phone that run shortcuts, media, sound, windows and more on this computer.

## Behaviour notes from the source

> [!note] Extracted from the module header in the upstream repository.

> The Deck page (Mac, PC and Linux windows): the tiles a phone or TwinDesk Web device shows for
> this computer (shared/deck.js), laid out and set up here.
> Spaces along the top (tile spaces, and the window space on Mac and Windows); a tile space's
> pages under them; the page as the phone shows it, its tiles any size up to 4 × 4: drag one to
> move it (or onto a page's name), drag its corner to resize it, click an empty cell to add one.
> Beside it, the selected tile: its look, its action (chosen in the action picker) and the
> action's options. The window space: its layouts, each a set of zones drawn on a 12 × 12 grid.
> Shown only while a device with a Deck is connected (state.deck.near), on or off by the switch at its top. Loaded only while the
> Deck module is on (shared/modules.js), its stylesheet with it.

## Registration facts

- has a page-level on/off switch (`master`)

## Native TwinDesk status

**Partial** — Native Quick Deck page: big touch-friendly tiles for Send Drop, clipboard text, Share my screen toggle, Allow remote control toggle, Web access toggle, screen capture, Flick files and open Web in browser. Upstream Deck tiles, phone-as-second-screen and custom tile layouts remain.

See [[04 Migration/Parity Matrix]] and [[04 Migration/Migration Roadmap]].

## UI controls, settings and messages

Every human-facing string passed to `t()` / `tr()` / `I18n.t()` or the `UI.row`, `UI.card`, `UI.note`, `UI.button`, `UI.switch`, `UI.select`, `UI.input` helpers in `shared/ui-deck.js` (233 unique). This is the closest static equivalent of walking the page.

- Spaces
- Pages
- Add space
- Tile space
- Pages of tiles of your own
- Space {n}
- Page 1
- Window space
- Not on Wayland
- There is one already
- Running apps, your window layouts, your displays
- Windows
- Page {n}
- Add a page
- Add a tile here
- Click an empty place to add a tile. Drag a tile to move it, or onto a page’s name; drag its corner to resize it.
- now
- {n} min
- {h} h {m} min
- {h} h
- Volume mixer
- No app is playing sound
- Coding agents
- No sessions in the last 6 hours
- Agent usage
- Limit reached, resets in {time}
- Resets in {time}
- No usage window open
- Running
- Passed
- Failed
- Build status
- Choose a repository
- Loading…
- Tile
- Drag to resize
- Muted
- Live
- Connected
- Not connected
- On
- Off
- Dark
- Light
- OBS is off
- Paused
- Recording
- Not recording
- Not live
- Showing
- Page
- Name
- Columns
- Rows
- A smaller grid cuts tiles past its edge, and removes those that start past it.
- Move left
- Move right
- Delete page
- Choose an action
- Change
- Size
- No room for this size here
- Label
- Symbol
- Colour
- Try on this computer
- This one works on the phone
- Drag it on the phone
- Done
- It didn’t work
- Duplicate
- Delete
- Space
- Delete space
- The action’s own
- Or an emoji
- App name, such as Spotify
- App
- Playing sound now: {apps}
- Start the app’s sound once to see its name here.
- Text to type
- Press Return after it
- Text
- Step
- Level
- Output
- Input
- The next one, in turn
- Choose a microphone
- not connected
- Device
- Choose a paired device
- connected
- Pair it in the system’s Bluetooth settings first.
- Display
- All displays
- No display here lets its brightness be changed: built-in screens do, and on Windows external monitors with DDC/CI on.
- Playlist, album or song
- Opens {uri} in Spotify
- In Spotify: Share › Copy link, then paste it here.
- Address
- Only http and https addresses.
- None chosen
- Choose…
- The phone never sees the path.
- Script
- File or folder
- Scene
- Source
- Choose a scene
- Choose a source
- Open OBS Studio to choose
- Agent
- All of them
- Read from the agents’ own session files on this computer.
- Claude Code: its five-hour window. Codex: the share used and resets it reports.
- owner/repository or its GitHub link
- Every branch
- Repository
- GitHub Actions runs of a public repository; a private one needs a token.
- Branch
- Choose a page
- Choose a space
- Saved
- Optional
- Save
- Remove
- Token
- A fine-grained token with read access to Actions. Stays on this computer.
- Checking OBS Studio…
- Connected to OBS Studio
- Saved: type to change
- Password
- Connect
- OBS Studio
- In OBS: Tools › WebSocket Server Settings › Enable WebSocket server. Show Connect Info has the port and password.
- None
- Record
- Press the keys…
- Shortcut
- Record it, or type it with key codes: Mod is ⌘ on a Mac and Ctrl elsewhere.
- Nothing
- Pause before it, in milliseconds
- Earlier
- Wait
- Add a step…
- Record steps
- Stop · {count} steps
- Steps
- No steps yet.
- Record steps: press the shortcuts and type the text here, with the pauses you want between them; click Stop when done. Only keys pressed in this window are recorded.
- Loading apps…
- Choose an app
- Search actions
- Groups
- Actions
- Add a step
- Change action
- New tile
- Cancel
- Stays on this computer
- No action matches “{q}”.
- Layout {n}
- Add a layout
- Layout
- Start from
- Delete layout
- Saved sets
- Zones of {name}
- Remove zone {n}
- Classic
- Glass
- Minimal
- Big text
- Dashboard
- Solid
- Outline
- Style
- Automatic
- Preview over a wallpaper
- Background
- Default
- Look
- Then adjust it below. The phone shows changes at once.
- Tiles
- Solid colours, see-through glass, or outlines
- Text size
- Spacing
- Between tiles
- Corners
- Behind the tiles, unless the Deck shows your wallpaper
- Tile opacity
- Automatic: see-through over the wallpaper, solid otherwise
- Wallpaper dimming
- How much the phone’s wallpaper is darkened behind the tiles
- Wallpaper blur
- Android 12 and later
- Shows the preview above with a sample wallpaper
- Media
- Development
- Gaming
- Streaming
- That file is too big for a Deck
- Replace the whole Deck with the one in this file?
- Export this page
- Pages to share
- Add a ready-made page
- Laid out for the phone held sideways; edit it like any other page
- Share
- A page or the whole Deck as a file, for another computer or a friend. Files, folders and scripts of this computer aren’t included.
- Export the Deck
- Import
- A page joins this space; a whole Deck replaces this one
- Import…
- Swipe between pages
- Three-finger swipe between spaces
- Landscape
- Portrait
- Hold the phone
- On the phone
- The Deck opens full screen this way up
- Off: switch pages with the page bar, or a Go to page tile
- Off: switch spaces with the space bar, or a Go to space tile
- Start over
- Replaces every space, page and tile with the first layout
- Reset
- Replace the whole Deck with the first layout?
- On {names}. Changes show there at once.
- Deck
- Tiles on your phone that run shortcuts, media, sound, windows and more on this computer.
- Claude Code
- Codex
- Mod+Shift+KeyS

## IPC / bridge calls used

`deckApps`, `deckGitHub`, `deckObs`, `deckOn`, `deckPick`, `deckRun`, `deckSave`, `deckSetObs`, `deckState`

## Source

- `upstream/shared/ui-deck.js` (registration at line 35)

## Related

- [[02 UI/Pages/deck - Deck|Self]]
- [[02 UI/UI Shell & Navigation]]
- [[01 Product/Feature Inventory]]
