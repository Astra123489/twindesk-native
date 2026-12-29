// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Remote key specs: maps names like "enter", "ctrl+a" or "shift+tab" to Windows virtual-key codes.
// Pure logic (unit tested); injection happens in platform::inject_remote_input("key", ...).
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12; // Alt

/// Virtual-key code for a single key name (letters, digits, named keys, F1–F12).
pub fn vk_for(name: &str) -> Option<u16> {
    let n = name.trim().to_lowercase();
    Some(match n.as_str() {
        "enter" | "return" => 0x0D,
        "esc" | "escape" => 0x1B,
        "tab" => 0x09,
        "space" => 0x20,
        "backspace" | "bksp" => 0x08,
        "delete" | "del" => 0x2E,
        "insert" | "ins" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pgup" | "pageup" => 0x21,
        "pgdn" | "pagedown" => 0x22,
        "up" => 0x26,
        "down" => 0x28,
        "left" => 0x25,
        "right" => 0x27,
        "win" => 0x5B,
        "prtsc" | "printscreen" => 0x2C,
        "f1" => 0x70, "f2" => 0x71, "f3" => 0x72, "f4" => 0x73, "f5" => 0x74, "f6" => 0x75,
        "f7" => 0x76, "f8" => 0x77, "f9" => 0x78, "f10" => 0x79, "f11" => 0x7A, "f12" => 0x7B,
        s if s.len() == 1 => {
            let c = s.chars().next()?.to_ascii_uppercase();
            if c.is_ascii_uppercase() || c.is_ascii_digit() { c as u16 } else { return None; }
        }
        _ => return None,
    })
}

/// Parse a combo like "ctrl+shift+a" into (modifier VKs, main VK). None when invalid.
pub fn parse_combo(spec: &str) -> Option<(Vec<u16>, u16)> {
    let parts: Vec<&str> = spec.split('+').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    let (main_part, mod_parts) = parts.split_last()?;
    let mut mods = Vec::new();
    for m in mod_parts {
        match m.to_lowercase().as_str() {
            "ctrl" | "control" => mods.push(VK_CONTROL),
            "shift" => mods.push(VK_SHIFT),
            "alt" => mods.push(VK_MENU),
            _ => return None,
        }
    }
    let vk = vk_for(main_part)?;
    Some((mods, vk))
}

/// True for keys that Windows treats as extended (arrows, ins, del, home, end, pgup/pgdn, win).
pub fn is_extended(vk: u16) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2D | 0x2E | 0x5B)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_named_keys_and_characters() {
        assert_eq!(vk_for("enter"), Some(0x0D));
        assert_eq!(vk_for("Enter"), Some(0x0D));
        assert_eq!(vk_for("esc"), Some(0x1B));
        assert_eq!(vk_for("a"), Some(0x41));
        assert_eq!(vk_for("7"), Some(0x37));
        assert_eq!(vk_for("f12"), Some(0x7B));
        assert_eq!(vk_for("pgdn"), Some(0x22));
        assert_eq!(vk_for("nope"), None);
        assert_eq!(vk_for("+"), None);
        assert_eq!(vk_for("ab"), None);
    }

    #[test]
    fn parses_combos_and_rejects_bad_ones() {
        assert_eq!(parse_combo("a"), Some((vec![], 0x41)));
        assert_eq!(parse_combo("ctrl+a"), Some((vec![VK_CONTROL], 0x41)));
        assert_eq!(parse_combo("ctrl+shift+tab"), Some((vec![VK_CONTROL, VK_SHIFT], 0x09)));
        assert_eq!(parse_combo("alt+f4"), Some((vec![VK_MENU], 0x73)));
        assert_eq!(parse_combo("ctrl+alt+delete"), Some((vec![VK_CONTROL, VK_MENU], 0x2E)));
        assert_eq!(parse_combo("meta+a"), None);
        assert_eq!(parse_combo("ctrl+"), None);
        assert_eq!(parse_combo(""), None);
        assert_eq!(parse_combo("ctrl+nope"), None);
        assert!(is_extended(0x26));
        assert!(!is_extended(0x41));
    }
}
