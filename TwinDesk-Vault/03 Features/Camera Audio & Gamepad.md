---
type: feature
tags: ["twindesk", "feature", "camera", "audio", "gamepad"]
---

# Camera, Audio, Microphone & Controller

## Camera sharing

- Show the other computer's camera in a window, or send it to a **virtual webcam every app can pick** (`TwinDesk Camera` in Zoom, Teams, Meet, browser).
- A computer shares its camera only when allowed; a popup there says who is watching.
- Phone camera: back/front in a window or as TwinDesk Camera; 720p to 4K, mirror, light, zoom, snapshot.
- Windows helper modules: `windows/vcam.js`, `windows-helper/vcam`, `windows-helper/capture`.
- Page: [[02 UI/Pages/camera - Camera & Controller]] (`shared/ui-camera.js`, `shared/camshare.js`, `cam-multi.js`, `shared/ui-camera.js`).

## Sound and microphone

- **Hear one computer's sound on the other** and **use one computer's microphone on the other**, each direction on its own switch.
- Audio page (`windows/ui-audio.js`): “Play {name}'s sound on {me}”, “Share {me}'s sound with {name}”, volume, “Mute {me} while sending”, per-device state; sound-mix UI (`shared/ui-sound-mix.js`, `ui-mic.js`, `ui-audio.js`, `sound.js`, `sound-renderer.js`, `own-sound.js`, `pcm-worklet.js`).
- Phone sound both ways; phone as microphone; call audio without Bluetooth (`windows/callaudio.js`, `shared/callsound*.js`).
- Game controllers on this computer work on others as an Xbox 360 or DualShock 4 controller (`windows/gamepad.js`, `windows/vigem` installer scripts).

## Controller / gamepad

- On-screen gamepad on phone controls the computer's games; “Real gamepad” makes the computer see an actual controller (Windows/Linux); a Bluetooth gamepad can be shared with any computer, including Mac, with no driver there.
- **Key mapping plugin:** phone games with keyboard/mouse/controller; drag controls onto the game picture, per-game layouts.

## Pages and modules

- [[02 UI/Pages/camera - Camera & Controller]]
- [[02 UI/Pages/audio - Audio]]
- Source: `shared/ui-camera.js`, `windows/ui-audio.js`, `windows/camshare.js`, `windows/vcam.js`, `windows/sound.js`, `windows/gamepad.js`, `shared/ui-sound-mix.js`, `shared/cam-multi.js`, `windows-helper/vcam/`.

## Native TwinDesk v0.1 status

**Planned.** No camera, virtual webcam, audio routing, microphone or gamepad support yet. Phase 4–5 of [[04 Migration/Migration Roadmap]].
