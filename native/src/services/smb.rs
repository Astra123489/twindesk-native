// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// SMB share helper: builds the Windows `net share` commands that expose the Received folder
// read-only on the LAN. The app never runs them (they need Administrator); it only copies them.
use std::path::Path;

/// Commands to create a read-only share of `dir` and to remove it again.
pub fn share_commands(dir: &Path) -> (String, String) {
    let d = dir.display().to_string();
    let create = format!("net share TwinDeskReceived=\"{d}\" /GRANT:Everyone,READ");
    let remove = "net share TwinDeskReceived /DELETE".to_string();
    (create, remove)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_share_and_remove_commands() {
        let (create, remove) = share_commands(Path::new(r"C:\Users\Astra\AppData\Roaming\TwinDeskNative\default\received"));
        assert!(create.starts_with("net share TwinDeskReceived=\""));
        assert!(create.ends_with("\" /GRANT:Everyone,READ"));
        assert!(create.contains("received"));
        assert_eq!(remove, "net share TwinDeskReceived /DELETE");
    }
}
