// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// ReZume auto-offer classification: decides whether copied text is worth offering to the peer.

/// Classify clipboard text for automatic ReZume offers.
/// Returns Some((kind, value, title)) for http(s) links and existing local files; None otherwise.
pub fn auto_offer_target(text: &str) -> Option<(&'static str, String, String)> {
    let t = text.trim();
    if t.is_empty() || t.len() > 2000 {
        return None;
    }
    if (t.starts_with("http://") || t.starts_with("https://")) && !t.contains(char::is_whitespace) {
        return Some(("link", t.to_string(), "Copied link".to_string()));
    }
    // File paths: single line, reasonable length, must exist on disk.
    if t.len() <= 1000 && !t.contains('\n') && !t.contains('\r') && std::path::Path::new(t).is_file() {
        let name = std::path::Path::new(t).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| t.to_string());
        return Some(("file", t.to_string(), name));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_links_and_existing_files_only() {
        assert_eq!(auto_offer_target("https://example.com/page"), Some(("link", "https://example.com/page".into(), "Copied link".into())));
        assert_eq!(auto_offer_target("  http://example.com  ").unwrap().1, "http://example.com");
        // Links with spaces are not links.
        assert_eq!(auto_offer_target("https://example.com/a b"), None);
        // Existing file -> file offer with the file name as title.
        let dir = std::env::temp_dir().join(format!("tdn-rez-{}", crate::model::now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("report final.pdf");
        std::fs::write(&f, b"x").unwrap();
        let (kind, value, title) = auto_offer_target(&f.to_string_lossy()).unwrap();
        assert_eq!(kind, "file");
        assert_eq!(value, f.to_string_lossy());
        assert_eq!(title, "report final.pdf");
        // Missing path / plain text / huge text are ignored.
        assert_eq!(auto_offer_target(&dir.join("missing.txt").to_string_lossy()), None);
        assert_eq!(auto_offer_target("just some copied words"), None);
        assert_eq!(auto_offer_target(""), None);
        assert_eq!(auto_offer_target(&format!("https://example.com/{}", "a".repeat(2100))), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
