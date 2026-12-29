// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Gamepad bridge: reads an Xbox-compatible controller through XInput and maps sticks/buttons
// to the same input events the tdv2 UDP input lane already carries (move, click, wheel, key).
/// Snapshot of one controller, axes already normalised to -1..1 with the deadzone applied.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pad {
    /// Left stick X (right = +1).
    pub lx: f32,
    /// Left stick Y (up = +1, screen coordinates).
    pub ly: f32,
    /// Right stick X.
    pub rx: f32,
    /// Right stick Y (up = +1).
    pub ry: f32,
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
}

pub const BTN_DPAD_UP: u16 = 0x0001;
pub const BTN_DPAD_DOWN: u16 = 0x0002;
pub const BTN_DPAD_LEFT: u16 = 0x0004;
pub const BTN_DPAD_RIGHT: u16 = 0x0008;
pub const BTN_START: u16 = 0x0010;
pub const BTN_BACK: u16 = 0x0020;
pub const BTN_LB: u16 = 0x0100;
pub const BTN_RB: u16 = 0x0200;
pub const BTN_A: u16 = 0x1000;
pub const BTN_B: u16 = 0x2000;
pub const BTN_X: u16 = 0x4000;
pub const BTN_Y: u16 = 0x8000;

/// Radial deadzone as a fraction of full deflection.
pub const DEADZONE: f32 = 0.18;
/// Pointer speed at full stick deflection, in screen widths per second.
pub const CURSOR_SPEED: f32 = 1.1;

/// Normalise a raw XInput axis (-32768..32767) to -1..1, applying a deadzone and rescaling the rest.
pub fn axis(v: i16, deadzone: f32) -> f32 {
    let n = (v as f32 / 32767.0).clamp(-1.0, 1.0);
    if n.abs() < deadzone {
        0.0
    } else {
        let sign = if n < 0.0 { -1.0 } else { 1.0 };
        sign * ((n.abs() - deadzone) / (1.0 - deadzone)).min(1.0)
    }
}

/// Advance the virtual pointer by a stick deflection over `dt` seconds; stays inside the screen.
pub fn step_cursor(pos: (f32, f32), lx: f32, ly: f32, dt: f32, speed: f32) -> (f32, f32) {
    let dt = dt.clamp(0.0, 0.1);
    ((pos.0 + lx * speed * dt).clamp(0.0, 1.0), (pos.1 + ly * speed * dt).clamp(0.0, 1.0))
}

/// Buttons that went down since `prev` → (lane kind, value) events.
pub fn button_events(prev: u16, cur: u16) -> Vec<(&'static str, &'static str)> {
    let pressed = cur & !prev;
    let mut out = Vec::new();
    if pressed & BTN_A != 0 { out.push(("click_left", "")); }
    if pressed & BTN_B != 0 { out.push(("click_right", "")); }
    if pressed & BTN_X != 0 { out.push(("key", "enter")); }
    if pressed & BTN_Y != 0 { out.push(("key", "esc")); }
    if pressed & BTN_LB != 0 { out.push(("wheel", "120")); }
    if pressed & BTN_RB != 0 { out.push(("wheel", "-120")); }
    out
}

/// Right stick vertical deflection → wheel ticks for one throttled step (-1, 0 or 1).
pub fn wheel_ticks(ry: f32) -> i32 {
    if ry.abs() < 0.35 { 0 } else if ry > 0.0 { -1 } else { 1 }
}

/// Read one controller slot. Returns None when nothing is plugged into that slot.
#[cfg(windows)]
pub fn read_pad(index: u32) -> Option<Pad> {
    use windows_sys::Win32::UI::Input::XboxController::{XInputGetState, XINPUT_STATE};
    let mut st = XINPUT_STATE::default();
    let r = unsafe { XInputGetState(index, &mut st) };
    if r != 0 {
        return None;
    }
    let g = st.Gamepad;
    Some(Pad {
        lx: axis(g.sThumbLX, DEADZONE),
        ly: -axis(g.sThumbLY, DEADZONE),
        rx: axis(g.sThumbRX, DEADZONE),
        ry: -axis(g.sThumbRY, DEADZONE),
        buttons: g.wButtons,
        lt: g.bLeftTrigger,
        rt: g.bRightTrigger,
    })
}

#[cfg(not(windows))]
pub fn read_pad(_index: u32) -> Option<Pad> {
    None
}

/// First connected controller: (slot 0..3, state).
pub fn first_pad() -> Option<(u32, Pad)> {
    (0..4).find_map(|i| read_pad(i).map(|p| (i, p)))
}

/// Short description of the pad for the UI ("slot 0 · 2 buttons held").
pub fn describe(slot: u32, pad: &Pad) -> String {
    let n = pad.buttons.count_ones();
    format!("slot {slot} · {n} button(s) held · L {:.2},{:.2} R {:.2},{:.2}", pad.lx, pad.ly, pad.rx, pad.ry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_applies_deadzone_and_rescales() {
        assert_eq!(axis(0, DEADZONE), 0.0);
        assert_eq!(axis(3000, DEADZONE), 0.0);
        assert!((axis(32767, DEADZONE) - 1.0).abs() < 1e-4);
        assert!((axis(-32768, DEADZONE) + 1.0).abs() < 1e-4);
        let mid = axis(16384, DEADZONE);
        assert!(mid > 0.3 && mid < 0.6, "mid = {mid}");
    }

    #[test]
    fn cursor_steps_and_clamps() {
        assert_eq!(step_cursor((0.5, 0.5), 0.0, 0.0, 0.016, CURSOR_SPEED), (0.5, 0.5));
        let (x, y) = step_cursor((0.5, 0.5), 1.0, -1.0, 0.1, CURSOR_SPEED);
        assert!(x > 0.5 && y < 0.5);
        let (x, y) = step_cursor((0.99, 0.01), 1.0, -1.0, 0.1, CURSOR_SPEED);
        assert_eq!((x, y), (1.0, 0.0));
        // dt is capped so a stalled frame cannot teleport the pointer.
        assert_eq!(step_cursor((0.5, 0.5), 1.0, 0.0, 5.0, CURSOR_SPEED), step_cursor((0.5, 0.5), 1.0, 0.0, 0.1, CURSOR_SPEED));
    }

    #[test]
    fn button_edges_map_to_lane_events() {
        assert!(button_events(0, 0).is_empty());
        assert_eq!(button_events(0, BTN_A), vec![("click_left", "")]);
        assert_eq!(button_events(BTN_A, BTN_A), vec![]);
        assert_eq!(button_events(BTN_A, BTN_A | BTN_B), vec![("click_right", "")]);
        assert_eq!(button_events(0, BTN_X | BTN_Y), vec![("key", "enter"), ("key", "esc")]);
        assert_eq!(button_events(0, BTN_LB), vec![("wheel", "120")]);
        assert_eq!(button_events(BTN_LB, BTN_RB), vec![("wheel", "-120")]);
        assert!(button_events(0, BTN_START | BTN_BACK | BTN_DPAD_UP).is_empty());
    }

    #[test]
    fn wheel_ticks_respect_deadzone_and_direction() {
        assert_eq!(wheel_ticks(0.0), 0);
        assert_eq!(wheel_ticks(0.2), 0);
        assert_eq!(wheel_ticks(0.8), -1);
        assert_eq!(wheel_ticks(-0.8), 1);
    }
}
