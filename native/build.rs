// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Embeds assets/icon.ico into twindesk-native.exe so Windows shows the TwinDesk app mark on the
// taskbar, Alt-Tab and in Explorer (the runtime window icon alone does not replace the generic
// executable icon).

fn main() {
    println!("cargo:rerun-if-changed=icon.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        embed_resource::compile("icon.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("embed icon.rc (Windows icon resource)");
    }
}
