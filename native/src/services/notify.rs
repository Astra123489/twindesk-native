// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Notification helpers: quiet hours (suppress toasts/mesh sharing in a time window)
// and OTP/verification-code detection for one-click copy.
use chrono::Timelike;

/// Minutes since local midnight.
pub fn local_minutes() -> u32 {
    let now = chrono::Local::now();
    now.hour() * 60 + now.minute()
}

/// True when `now_min` (minutes since midnight) is inside the quiet window [start_hour, end_hour).
/// Equal start/end disables the window (never quiet). Windows crossing midnight (22 → 7) work.
pub fn in_quiet_hours(now_min: u32, start_hour: u32, end_hour: u32) -> bool {
    let s = start_hour.min(23) * 60;
    let e = end_hour.min(23) * 60;
    if s == e {
        return false;
    }
    if s < e {
        now_min >= s && now_min < e
    } else {
        now_min >= s || now_min < e
    }
}

/// Find a 4–8 digit standalone verification code in text. Rejects numbers that are part of
/// longer tokens (phone numbers with '+', versions like 1.2.3, URLs, times, alphanumerics).
pub fn extract_otp(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let len = i - start;
            let prev = if start > 0 { Some(bytes[start - 1]) } else { None };
            let next = if i < bytes.len() { Some(bytes[i]) } else { None };
            let next2 = if i + 1 < bytes.len() { Some(bytes[i + 1]) } else { None };
            let bad_prev = matches!(prev, Some(b) if b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'/' || b == b':' || b == b'.');
            let bad_next = match next {
                Some(b) if b.is_ascii_alphanumeric() || b == b'-' || b == b'/' || b == b':' => true,
                // A dot followed by a digit looks like a version or decimal ("1.2", "12.34").
                Some(b'.') => matches!(next2, Some(c) if c.is_ascii_digit()),
                _ => false,
            };
            if (4..=8).contains(&len) && !bad_prev && !bad_next {
                return Some(text[start..i].to_string());
            }
        } else {
            i += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_hours_window_handles_midnight() {
        // 22:00 → 07:00 wraps midnight.
        assert!(in_quiet_hours(22 * 60, 22, 7));
        assert!(in_quiet_hours(23 * 60 + 30, 22, 7));
        assert!(in_quiet_hours(0, 22, 7));
        assert!(in_quiet_hours(6 * 60 + 59, 22, 7));
        assert!(!in_quiet_hours(7 * 60, 22, 7));
        assert!(!in_quiet_hours(12 * 60, 22, 7));
        assert!(!in_quiet_hours(21 * 60 + 59, 22, 7));
        // Daytime window 09:00 → 17:00 does not wrap.
        assert!(in_quiet_hours(9 * 60, 9, 17));
        assert!(in_quiet_hours(16 * 60 + 59, 9, 17));
        assert!(!in_quiet_hours(17 * 60, 9, 17));
        assert!(!in_quiet_hours(8 * 60 + 59, 9, 17));
        // Equal start/end disables the window; out-of-range hours are clamped.
        assert!(!in_quiet_hours(12 * 60, 22, 22));
        assert!(in_quiet_hours(23 * 60 + 59, 99, 7));
        assert!(local_minutes() < 24 * 60);
    }

    #[test]
    fn otp_detection_finds_codes_and_ignores_noise() {
        assert_eq!(extract_otp("Your code is 482913"), Some("482913".into()));
        assert_eq!(extract_otp("Code: 1234."), Some("1234".into()));
        assert_eq!(extract_otp("OTP 123456 (valid for 5 minutes)"), Some("123456".into()));
        assert_eq!(extract_otp("Use 87654321 to sign in"), Some("87654321".into()));
        // Noise: phone numbers, versions, times, URLs, long numbers, short numbers.
        assert_eq!(extract_otp("Call +15551234567 now"), None);
        assert_eq!(extract_otp("Updated to version 1.2345 today"), None);
        assert_eq!(extract_otp("Meeting at 12:3456"), None);
        assert_eq!(extract_otp("See https://example.com/123456"), None);
        assert_eq!(extract_otp("Order 1234567890123 shipped"), None);
        assert_eq!(extract_otp("Only 123 items"), None);
        assert_eq!(extract_otp("no digits here"), None);
    }
}
