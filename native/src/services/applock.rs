// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// App lock: optional PIN gate shown on launch, after idle time and on demand (Ctrl+L / palette).
// The PIN is never stored in clear text — only a random-salt SHA-256 hash in the profile:
//   "sha256:<salt-hex>:<hash-hex>" where hash = SHA-256(salt || pin).
// This protects the window (shoulder-surfing, unattended PC), not the encrypted data files.
use ring::digest::{digest, SHA256};
use std::sync::atomic::{AtomicU64, Ordering};

pub const MIN_PIN_LEN: usize = 4;
pub const MAX_PIN_LEN: usize = 12;

/// A PIN is 4–12 ASCII digits (0–9), nothing else.
pub fn valid_pin(pin: &str) -> bool {
    let n = pin.len();
    (MIN_PIN_LEN..=MAX_PIN_LEN).contains(&n) && pin.bytes().all(|b| b.is_ascii_digit())
}

fn random_salt() -> [u8; 16] {
    use ring::rand::{SecureRandom, SystemRandom};
    let mut salt = [0u8; 16];
    if SystemRandom::new().fill(&mut salt).is_err() {
        // Extremely unlikely; mix time, pid and a counter so a PIN is never stored unsalted.
        static C: AtomicU64 = AtomicU64::new(0);
        let t = (crate::model::now_ms() as u64)
            ^ ((std::process::id() as u64) << 32)
            ^ C.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        salt.copy_from_slice(&t.to_le_bytes().repeat(2)[..16]);
    }
    salt
}

fn hash_pin(pin: &str, salt: &[u8]) -> String {
    let mut data = Vec::with_capacity(salt.len() + pin.len());
    data.extend_from_slice(salt);
    data.extend_from_slice(pin.as_bytes());
    crate::net::hex_encode(digest(&SHA256, &data).as_ref())
}

/// Hash a new PIN; returns the value to store in `settings.lock_pin_hash`.
pub fn set_pin(pin: &str) -> Result<String, String> {
    let pin = pin.trim();
    if !valid_pin(pin) {
        return Err(format!("PIN must be {MIN_PIN_LEN}–{MAX_PIN_LEN} digits (0–9)"));
    }
    let salt = random_salt();
    Ok(format!("sha256:{}:{}", crate::net::hex_encode(&salt), hash_pin(pin, &salt)))
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Check a PIN against the stored hash. An empty or malformed stored value never unlocks.
pub fn verify_pin(stored: &str, pin: &str) -> bool {
    let mut parts = stored.split(':');
    let (Some("sha256"), Some(salt_hex), Some(hash_hex), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let Ok(salt) = crate::net::hex_decode(salt_hex) else {
        return false;
    };
    if salt.is_empty() || hash_hex.is_empty() {
        return false;
    }
    constant_time_eq(&hash_pin(pin.trim(), &salt), hash_hex)
}

/// True when the profile has an app-lock PIN set (well-formed hash present).
pub fn has_pin(stored: &str) -> bool {
    if !stored.starts_with("sha256:") {
        return false;
    }
    let parts: Vec<&str> = stored.split(':').collect();
    parts.len() == 3 && !parts[1].is_empty() && !parts[2].is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_pin_accepts_only_4_to_12_digits() {
        assert!(valid_pin("1234"));
        assert!(valid_pin("000000000000"));
        assert!(!valid_pin("123"));
        assert!(!valid_pin("1234567890123"));
        assert!(!valid_pin("12a4"));
        assert!(!valid_pin(" 1234"));
        assert!(!valid_pin(""));
        assert!(!valid_pin("１２３４"));
    }

    #[test]
    fn set_pin_hashes_with_salt_and_verifies() {
        let stored = set_pin("246810").unwrap();
        assert!(stored.starts_with("sha256:"));
        assert!(has_pin(&stored));
        assert!(!stored.contains("246810"), "PIN must never be stored in clear text");
        assert!(verify_pin(&stored, "246810"));
        assert!(verify_pin(&stored, " 246810 "), "surrounding spaces are trimmed");
        assert!(!verify_pin(&stored, "246811"));
        assert!(!verify_pin(&stored, ""));
        // Two hashes of the same PIN use different salts.
        let again = set_pin("246810").unwrap();
        assert_ne!(stored, again);
        assert!(verify_pin(&again, "246810"));
        assert!(set_pin("12ab").is_err());
        assert!(set_pin("123").is_err());
    }

    #[test]
    fn malformed_or_empty_hashes_never_unlock() {
        assert!(!verify_pin("", "1234"));
        assert!(!verify_pin("sha256:", "1234"));
        assert!(!verify_pin("sha256::", "1234"));
        assert!(!verify_pin("sha256:zz:aa", "1234"));
        assert!(!verify_pin("plain:1234:1234", "1234"));
        assert!(!verify_pin("sha256:abcd", "1234"));
        assert!(!verify_pin("sha256:abcd:ef01:99", "1234"));
        assert!(!has_pin(""));
        assert!(!has_pin("sha256:only"));
        assert!(!has_pin("md5:a:b"));
    }
}
