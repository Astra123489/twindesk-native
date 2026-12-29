// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// A low-RAM, single-process Rust + egui reimplementation of TwinDesk's desktop core.
// Upstream TwinDesk (C) 2026 inukaasith, GPL-3.0. See upstream/LICENSE.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(deprecated, unused_assignments, unused_mut, dead_code)]

mod app;
mod catalog;
mod events;
mod model;
mod net;
mod pages;
mod platform;
mod services;
mod store;
mod theme;

use app::{load_icon_rgba, Options, TwinDeskApp, VERSION};
use pages::Page;
use std::path::PathBuf;
use std::sync::Arc;

fn parse_page(s: &str) -> Option<Page> {
    match s.to_lowercase().as_str() {
        "home" => Some(Page::Home),
        "deck" | "quickdeck" => Some(Page::Deck),
        "connection" | "connect" => Some(Page::Connection),
        "explore" | "catalog" => Some(Page::Explore),
        "devices" | "device" => Some(Page::Devices),
        "overview" => Some(Page::Overview),
        "pfiles" | "phone-files" => Some(Page::PhoneFiles),
        "phone" | "android" => Some(Page::Phone),
        "drop" => Some(Page::Drop),
        "screen" | "mac-pc" | "pc-mac" => Some(Page::Screen),
        "cursor" | "input" => Some(Page::Cursor),
        "keyboard" | "kb" => Some(Page::Keyboard),
        "clipboard" | "clip" => Some(Page::Clipboard),
        "files" | "file-sharing" => Some(Page::Files),
        "notifications" | "notifs" => Some(Page::Notifications),
        "activity" => Some(Page::Activity),
        "rezume" => Some(Page::Rezume),
        "web" => Some(Page::Web),
        "api" | "local-api" => Some(Page::Api),
        "mesh" | "multi" => Some(Page::Mesh),
        "meshmgr" | "mesh-manager" => Some(Page::MeshManager),
        "remote" => Some(Page::Remote),
        "papps" | "phone-apps" => Some(Page::Papps),
        "mirror" | "mirroring" => Some(Page::Mirror),
        "media" | "photos" => Some(Page::Media),
        "mount" | "mirror-drive" => Some(Page::Mount),
        "messages" | "sms" => Some(Page::Messages),
        "apps" | "start-apps" => Some(Page::Apps),
        "calls" | "phone-calls" => Some(Page::Calls),
        "camera" | "controller" => Some(Page::Camera),
        "biounlock" | "phone-unlock" => Some(Page::Biounlock),
        "audio" | "sound" => Some(Page::Audio),
        "fullkvm" | "login-uac" => Some(Page::Fullkvm),
        "ancs-home" | "ancs" => Some(Page::AncsHome),
        "ios-papps" | "share-apps" => Some(Page::IosPapps),
        "ios-calls" => Some(Page::IosCalls),
        "ios-overview" => Some(Page::IosOverview),
        "android-overview" => Some(Page::AndroidOverview),
        "tv-overview" => Some(Page::TvOverview),
        "ios-mirror" => Some(Page::IosMirror),
        "ios-messages" => Some(Page::IosMessages),
        "iphone" | "ios" | "iossign" => Some(Page::Iphone),
        "terminal" | "term" => Some(Page::Terminal),
        "roadmap" => Some(Page::Roadmap),
        "debug" | "diagnostics" => Some(Page::Debug),
        "settings" | "general" => Some(Page::Settings),
        "about" => Some(Page::About),
        _ => None,
    }
}

fn usage() {
    println!(
        "TwinDesk Native {VERSION}\n\
         Usage: twindesk-native [OPTIONS]\n\
         \n\
         Options:\n\
           --profile <name>     Data profile under %APPDATA%\\TwinDeskNative (default: default)\n\
           --page <id>          Start on a page: home, connection, explore, devices, drop, screen,\n\
                                clipboard, files, notifications, terminal, roadmap, debug, settings, about\n\
           --hidden             Start hidden in the tray (used by Windows autostart)\n\
           --lang <code>        Set the UI language and save it in the profile (en, de, es, fr, it, pt, nl, ru, tr, zh, ja, ko, hi, id, pl, sv, uk, vi)\n\
           --smoke              Open the window for a few frames, then exit 0 (CI smoke test)\n\
           --screenshot <path>  Save a PNG of the first rendered frame, then exit\n\
           --exit-after <secs>  Exit automatically after N seconds (benchmarking)\n\
           --api <cmd>          Call the running app's local API: status, peers, files, activity [--kind=<k>] [text],\n\
                                send <path…> [--flick], drop <text>, clipboard <text>, notify <title> <body…>,\n\
                                input key|text|click|rclick|move|drag|wheel … (Local API must be on)\n\
           --mcp                Run the MCP stdio server (JSON-RPC) exposing the local API as tools\n\
           --udp-input <addr> <json>  Send one tdv2 UDP input lane datagram ({{\"token\":\"…\",\"kind\":\"move\",\"x\":0.5,\"y\":0.5}}) and exit\n\
           --check-update <t>   Check an update manifest (http://, file:// or local path); exit 0 up to date, 3 newer, 1 error\n\
           --set-encryption <on|off>  Re-encrypt or decrypt the profile's data.json (DPAPI) and exit\n\
           --set-lane <on|off>  Turn the tdv2 UDP input lane on or off in the profile and exit\n\
           --set-pin <digits|off>  Set (4–12 digits) or remove the app-lock PIN in the profile and exit\n\
           --send <path>        Queue a file (or folder) on the File Shelf of the running app; used by the Explorer context menu\n\
           --flick              With --send: send immediately (Flick) when a computer is connected\n\
           --firewall-cmd       Print the elevated netsh commands that allow TwinDesk through Windows Firewall and exit\n\
           --detect-url         Print the active browser tab URL ReZume would detect (Chromium browsers) and exit\n\
           --ssh-setup          Report SSH client/server/key state, create an ed25519 key if missing and print sshd setup commands\n\
           --download-update <t>  Check a manifest and download the newer payload into <profile>/updates/<version>/, verifying sha256\n\
           --gen-update-key     Generate an Ed25519 update-signing key pair (seed + public key, hex)\n\
           --install-update <f> Install a downloaded update (.zip or .exe): extract, swap the exe after exit, restart\n\
           --dry-run            With --install-update: extract the payload and print the install script without running it\n\
           --web-url            Print the TwinDesk Web URL (with access token) for the profile and exit\n\
           --sign-update <file> <seed>  Sign a latest.json manifest in place (Ed25519 over version/url/sha256)\n\
           --version            Print version and exit\n\
           --help               Print this help and exit\n\
         \n\
         Environment overrides (local multi-instance testing):\n\
           TDN_TCP_PORT, TDN_UDP_PORT\n"
    );
}

/// Thin CLI client for the running app's local automation API (reads port + token from the profile).
fn api_client(profile: &str, args: &[String]) -> i32 {
    use std::io::{Read, Write};
    // Allow --profile anywhere on the command line, including after the API command.
    let mut profile = profile.to_string();
    let mut clean: Vec<String> = Vec::new();
    let mut k = 0;
    while k < args.len() {
        if args[k] == "--profile" && k + 1 < args.len() {
            profile = args[k + 1].clone();
            k += 2;
            continue;
        }
        clean.push(args[k].clone());
        k += 1;
    }
    let args: &[String] = &clean;
    let paths = store::Paths::new(&profile);
    let data: serde_json::Value = std::fs::read_to_string(&paths.data_file).ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(serde_json::Value::Null);
    let settings = &data["settings"];
    let port = settings["local_api_port"].as_u64().unwrap_or(47811) as u16;
    let token = settings["local_api_token"].as_str().unwrap_or("").to_string();
    let (method, path, body): (&str, String, Option<String>) = match args.first().map(|s| s.as_str()) {
        Some("status") => ("GET", "/v1/status".into(), None),
        Some("peers") => ("GET", "/v1/peers".into(), None),
        Some("files") => ("GET", "/v1/files".into(), None),
        Some("activity") => {
            let kind = args.iter().skip(1).find_map(|a| a.strip_prefix("--kind=")).unwrap_or("").to_string();
            let q = args[1..].iter().filter(|a| !a.starts_with("--")).cloned().collect::<Vec<_>>().join(" ");
            let mut qs: Vec<String> = Vec::new();
            if !kind.is_empty() { qs.push(format!("kind={kind}")); }
            if !q.trim().is_empty() { qs.push(format!("q={}", q.trim().replace(' ', "%20"))); }
            let path = if qs.is_empty() { "/v1/activity".to_string() } else { format!("/v1/activity?{}", qs.join("&")) };
            ("GET", path, None)
        }
        Some("send") => {
            let rest = &args[1..];
            let flick = rest.iter().any(|a| a == "--flick");
            let paths: Vec<&String> = rest.iter().filter(|a| a.as_str() != "--flick").collect();
            if paths.is_empty() {
                eprintln!("send needs at least one file or folder path: send <path…> [--flick]");
                return 2;
            }
            ("POST", "/v1/files/send".into(), Some(serde_json::json!({"paths": paths, "flick": flick}).to_string()))
        }
        Some("connect") => {
            let addr = args.get(1).cloned().unwrap_or_default();
            if addr.trim().is_empty() {
                eprintln!("connect needs an address: connect <host:port> [6-digit pairing code]");
                return 2;
            }
            let code = args.get(2).map(|c| c.trim().to_string()).filter(|c| !c.is_empty());
            let mut body = serde_json::json!({"addr": addr.trim()});
            if let Some(c) = code { body["code"] = serde_json::Value::String(c); }
            ("POST", "/v1/connect".into(), Some(body.to_string()))
        }
        Some("pairing") => {
            let on = matches!(args.get(1).map(|s| s.as_str()), Some("on") | Some("true") | Some("1"));
            ("POST", "/v1/pairing".into(), Some(serde_json::json!({"on": on}).to_string()))
        }
        Some("drop") => ("POST", "/v1/drop".into(), Some(serde_json::json!({"text": args[1..].join(" ")}).to_string())),
        Some("clipboard") => ("POST", "/v1/clipboard".into(), Some(serde_json::json!({"text": args[1..].join(" ")}).to_string())),
        Some("notify") => match net::api::cli_notify_json(&args[1..]) {
            Ok(b) => ("POST", "/v1/notify".into(), Some(b)),
            Err(e) => { eprintln!("{e}"); return 2; }
        },
        Some("input") => match net::api::cli_input_json(&args[1..]) {
            Ok(b) => ("POST", "/v1/input".into(), Some(b)),
            Err(e) => { eprintln!("{e}"); return 2; }
        },
        other => {
            eprintln!("Unknown --api command: {}", other.unwrap_or("(none)"));
            eprintln!("Use one of: status, peers, files, activity [--kind=<kind>] [text], send <path…> [--flick], drop <text>, clipboard <text>, notify <title> <body…>,");
            eprintln!("  input key <combo> | text <text…> | click <x> <y> | rclick <x> <y> | move <x> <y> | drag <x1> <y1> <x2> <y2> | wheel <delta>");
            eprintln!("  connect <host:port> [code], pairing on|off");
            return 2;
        }
    };
    match std::net::TcpStream::connect(("127.0.0.1", port)) {
        Ok(mut s) => {
            let b = body.unwrap_or_default();
            let req = format!(
                "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}",
                b.len()
            );
            let _ = s.write_all(req.as_bytes());
            let mut resp = String::new();
            let _ = s.read_to_string(&mut resp);
            if let Some((head, body)) = resp.split_once("\r\n\r\n") {
                let status = head.lines().next().unwrap_or("");
                println!("{status}");
                println!("{body}");
                if status.contains(" 200 ") { 0 } else { 1 }
            } else {
                println!("{resp}");
                1
            }
        }
        Err(e) => {
            eprintln!("Could not reach the TwinDesk Native local API on 127.0.0.1:{port}: {e}");
            eprintln!("Start TwinDesk Native and turn on Local API (Web & Mesh → Local API).");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = Options { profile: "default".into(), smoke: false, screenshot: None, exit_after: None, hidden: false, start_page: None, lang: None };
    let mut mcp_mode = false;
    let mut update_target: Option<String> = None;
    let mut set_encryption: Option<String> = None;
    let mut set_lane: Option<String> = None;
    let mut set_pin: Option<String> = None;
    let mut ssh_setup = false;
    let mut download_target: Option<String> = None;
    let mut sign_manifest_args: Option<Vec<String>> = None;
    let mut sign_store_args: Option<Vec<String>> = None;
    let mut gen_update_key = false;
    let mut install_target: Option<String> = None;
    let mut print_web_url = false;
    let mut detect_url = false;
    let mut dry_run = false;
    let mut api_args: Option<Vec<String>> = None;
    let mut udp_input: Option<(String, String)> = None;
    let mut send_paths: Vec<String> = Vec::new();
    let mut send_flick = false;
    let mut firewall_cmd = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--profile" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    opts.profile = v.clone();
                }
            }
            "--page" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    opts.start_page = parse_page(v);
                }
            }
            "--lang" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    opts.lang = Some(v.clone());
                }
            }
            "--hidden" => opts.hidden = true,
            "--smoke" => opts.smoke = true,
            "--mcp" => mcp_mode = true,
            "--udp-input" => {
                if i + 2 < args.len() {
                    udp_input = Some((args[i + 1].clone(), args[i + 2].clone()));
                    i += 2;
                } else {
                    eprintln!("--udp-input expects <host:port> <json>");
                    std::process::exit(2);
                }
            }
            "--ssh-setup" => ssh_setup = true,
            "--gen-update-key" => gen_update_key = true,
            "--dry-run" => dry_run = true,
            "--web-url" => print_web_url = true,
            "--detect-url" => detect_url = true,
            "--install-update" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    install_target = Some(v.clone());
                }
            }
            "--sign-update" => {
                let mut v: Vec<String> = Vec::new();
                if let Some(a) = args.get(i + 1) { v.push(a.clone()); }
                if let Some(a) = args.get(i + 2) { v.push(a.clone()); }
                i += v.len();
                sign_manifest_args = Some(v);
            }
            "--sign-store" => {
                let mut v: Vec<String> = Vec::new();
                if let Some(a) = args.get(i + 1) { v.push(a.clone()); }
                if let Some(a) = args.get(i + 2) { v.push(a.clone()); }
                i += v.len();
                sign_store_args = Some(v);
            }
            "--download-update" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    download_target = Some(v.clone());
                }
            }
            "--set-pin" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    set_pin = Some(v.clone());
                }
            }
            "--set-lane" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    set_lane = Some(v.clone());
                }
            }
            "--send" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    send_paths.push(v.clone());
                } else {
                    eprintln!("--send expects a file or folder path");
                    std::process::exit(2);
                }
            }
            "--flick" => send_flick = true,
            "--firewall-cmd" => firewall_cmd = true,
            "--set-encryption" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    set_encryption = Some(v.clone());
                }
            }
            "--check-update" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    update_target = Some(v.clone());
                }
            }
            "--api" => {
                api_args = Some(args[i + 1..].to_vec());
                break;
            }
            "--test-toast" => {
                platform::show_toast("TwinDesk Native", "Test notification — OS toasts are working.");
                std::thread::sleep(std::time::Duration::from_millis(400));
                println!("toast requested");
                return;
            }
            "--screenshot" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    opts.screenshot = Some(PathBuf::from(v));
                }
            }
            "--exit-after" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    opts.exit_after = v.parse::<u64>().ok();
                }
            }
            "--version" | "-V" => {
                println!("TwinDesk Native {VERSION}");
                return;
            }
            "--help" | "-h" => {
                usage();
                return;
            }
            other => {
                eprintln!("Unknown option: {other}");
                usage();
                std::process::exit(2);
            }
        }
        i += 1;
    }

    // CLI modes run after all flags are parsed so --profile works in any position.
    if detect_url {
        if std::env::var("TDN_URL_DEBUG").is_ok() {
            eprintln!("foreground process: {:?}", platform::foreground_process_name());
            eprintln!("foreground title: {:?}", platform::foreground_window_title());
        }
        match platform::foreground_browser_url_via_clipboard() {
            Some(u) => println!("{u}"),
            None => println!("(no browser URL detected — bring a Chromium browser tab to the front)"),
        }
        std::process::exit(0);
    }
    if firewall_cmd {
        let paths = store::Paths::new(&opts.profile);
        let data = store::load(&paths);
        println!("{}", services::shell_integration::firewall_script(data.settings.udp_port, data.settings.tcp_port, data.settings.udp_lane_port));
        std::process::exit(0);
    }
    if !send_paths.is_empty() {
        let mut resolved: Vec<String> = Vec::new();
        for raw in &send_paths {
            let pb = std::path::PathBuf::from(raw);
            if !pb.exists() {
                eprintln!("Not found: {raw}");
                continue;
            }
            let abs = std::fs::canonicalize(&pb).map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| raw.clone());
            let abs = abs.strip_prefix(r"\\?\").map(|s| s.to_string()).unwrap_or(abs);
            if !resolved.contains(&abs) {
                resolved.push(abs);
            }
        }
        if resolved.is_empty() {
            eprintln!("Nothing to send — the path(s) must exist");
            std::process::exit(1);
        }
        let paths = store::Paths::new(&opts.profile);
        let mut data = store::load(&paths);
        let port = data.settings.local_api_port;
        let token = data.settings.local_api_token.clone();
        let body = serde_json::json!({"paths": resolved, "flick": send_flick}).to_string();
        let mut delivered = false;
        if let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) {
            use std::io::{Read, Write};
            let req = format!(
                "POST /v1/files/send HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(req.as_bytes());
            let mut resp = String::new();
            let _ = s.read_to_string(&mut resp);
            if resp.lines().next().unwrap_or("").contains(" 200 ") {
                println!("Sent {} item(s) to the running TwinDesk Native{}", resolved.len(), if send_flick { " (Flick)" } else { " (File Shelf)" });
                delivered = true;
            }
        }
        if !delivered {
            // App not running (or Local API off): queue files in the profile so the next start shows them on the File Shelf.
            let mut queued = 0usize;
            for p in &resolved {
                if std::path::Path::new(p).is_file() && !data.pending_files.contains(p) {
                    data.pending_files.push(p.clone());
                    queued += 1;
                }
            }
            let _ = store::save(&paths, &data);
            if queued > 0 {
                println!("TwinDesk Native is not running — queued {queued} file(s) for the next start");
                std::process::exit(0);
            }
            eprintln!("Could not reach the running app and no files could be queued (folders need the app running)");
            std::process::exit(1);
        }
        std::process::exit(0);
    }
    if print_web_url {
        let paths = store::Paths::new(&opts.profile);
        let data = store::load(&paths);
        let scheme = if data.settings.web_https { "https" } else { "http" };
        let ip = platform::local_ip();
        let url = format!("{scheme}://{ip}:{}?k={}", data.settings.web_port, data.settings.web_token);
        println!("{url}");
        if !data.settings.web_enabled {
            eprintln!("note: Web access is currently off in profile '{}' (turn it on in TwinDesk Web)", opts.profile);
        }
        std::process::exit(0);
    }
    if let Some(file) = install_target {
        let downloaded = std::path::PathBuf::from(&file);
        let work_dir = downloaded.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| std::path::PathBuf::from("."));
        match services::updater::prepare_install_payload(&downloaded, &work_dir) {
            Ok(new_exe) => {
                let current = match std::env::current_exe() {
                    Ok(p) => p,
                    Err(e) => { eprintln!("Could not locate this executable: {e}"); std::process::exit(1); }
                };
                let script = services::updater::install_script(std::process::id(), &current, &new_exe, true);
                if dry_run {
                    println!("Payload ready: {}", new_exe.display());
                    println!("Target exe   : {}", current.display());
                    println!("--- install script (not executed, dry run) ---");
                    println!("{script}");
                    std::process::exit(0);
                }
                match services::updater::write_install_script(std::process::id(), &current, &new_exe, true) {
                    Ok(script_path) => {
                        #[cfg(windows)]
                        {
                            use std::os::windows::process::CommandExt;
                            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                            let _ = std::process::Command::new("cmd").arg("/C").arg(&script_path).creation_flags(CREATE_NO_WINDOW).spawn();
                        }
                        println!("Installing {} -> {} and restarting", new_exe.display(), current.display());
                        std::process::exit(0);
                    }
                    Err(e) => { eprintln!("Install failed: {e}"); std::process::exit(1); }
                }
            }
            Err(e) => { eprintln!("Cannot prepare update payload: {e}"); std::process::exit(1); }
        }
    }
    if gen_update_key {
        match services::updater::generate_signing_key() {
            Ok((seed, pubkey)) => {
                println!("Update signing key pair (Ed25519)");
                println!("  seed (secret, keep offline): {seed}");
                println!("  public key (put in Settings → Updates or update_pubkey): {pubkey}");
                std::process::exit(0);
            }
            Err(e) => { eprintln!("Key generation failed: {e}"); std::process::exit(1); }
        }
    }
    if let Some(v) = sign_store_args {
        if v.len() < 2 {
            eprintln!("Usage: --sign-store <index.json> <seed-hex>");
            std::process::exit(2);
        }
        let path = &v[0];
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => { eprintln!("Could not read {path}: {e}"); std::process::exit(1); }
        };
        match services::plugin_store::sign_index(&v[1], &text) {
            Ok(sig) => match services::plugin_store::with_signature(&text, &sig) {
                Ok(signed) => {
                    if let Err(e) = std::fs::write(path, signed) { eprintln!("Could not write {path}: {e}"); std::process::exit(1); }
                    println!("Signed {path}");
                    println!("signature: {sig}");
                    std::process::exit(0);
                }
                Err(e) => { eprintln!("Could not serialise index: {e}"); std::process::exit(1); }
            },
            Err(e) => { eprintln!("Signing failed: {e}"); std::process::exit(1); }
        }
    }
    if let Some(v) = sign_manifest_args {
        if v.len() < 2 {
            eprintln!("Usage: --sign-update <latest.json> <seed-hex>");
            std::process::exit(2);
        }
        let path = &v[0];
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => { eprintln!("Could not read {path}: {e}"); std::process::exit(1); }
        };
        let mut m: services::updater::UpdateManifest = match serde_json::from_str(&text) {
            Ok(m) => m,
            Err(e) => { eprintln!("Invalid manifest: {e}"); std::process::exit(1); }
        };
        match services::updater::sign_manifest(&v[1], &m) {
            Ok(sig) => {
                m.signature = sig.clone();
                match serde_json::to_string_pretty(&m) {
                    Ok(js) => {
                        if let Err(e) = std::fs::write(path, js) { eprintln!("Could not write {path}: {e}"); std::process::exit(1); }
                        println!("Signed {path}");
                        println!("signature: {sig}");
                        std::process::exit(0);
                    }
                    Err(e) => { eprintln!("Could not serialise manifest: {e}"); std::process::exit(1); }
                }
            }
            Err(e) => { eprintln!("Signing failed: {e}"); std::process::exit(1); }
        }
    }
    if let Some(target) = download_target {
        match services::updater::check(app::VERSION, &target) {
            Ok(c) => {
                if !c.newer {
                    println!("Already up to date ({}) — nothing to download", c.current);
                    std::process::exit(0);
                }
                if c.url.trim().is_empty() {
                    eprintln!("Manifest has no download URL");
                    std::process::exit(1);
                }
                let paths = store::Paths::new(&opts.profile);
                let name = c.url.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or("").trim().to_string();
                let name = if name.is_empty() || name == "http:" || name == "file:" { "update.bin".to_string() } else { name };
                let dest = paths.dir.join("updates").join(&c.latest).join(name);
                match services::updater::download_to(&c.url, &dest, &c.sha256) {
                    Ok(r) => {
                        println!("Downloaded {} ({} bytes) -> {}", r.source, r.bytes, r.path);
                        println!("sha256: {} ({})", r.sha256, if r.verified { "verified against manifest" } else { "manifest has no sha256 — not verified" });
                        std::process::exit(0);
                    }
                    Err(e) => {
                        eprintln!("Download failed: {e}");
                        std::process::exit(1);
                    }
                }
            }
            Err(e) => {
                eprintln!("Update check failed: {e}");
                std::process::exit(1);
            }
        }
    }
    if ssh_setup {
        let dir = services::ssh::ssh_dir();
        println!("SSH setup ({})", dir.display());
        let st = services::ssh::detect(&dir);
        for l in services::ssh::status_lines(&st, &dir) {
            println!("  {l}");
        }
        match services::ssh::ensure_key(&dir) {
            Ok(k) => println!("  key action : {} ({})", if k.created { "created ed25519 key" } else { "existing key reused" }, k.path.display()),
            Err(e) => println!("  key action : could not create key — {e}"),
        }
        println!("Admin commands (elevated admin shell on the target computer):");
        for c in services::ssh::setup_commands() {
            println!("  {c}");
        }
        std::process::exit(0);
    }
    if let Some(mode) = set_encryption {
        let m = mode.trim().to_lowercase();
        let on = matches!(m.as_str(), "on" | "true" | "1" | "yes" | "enable");
        let off = matches!(m.as_str(), "off" | "false" | "0" | "no" | "disable");
        if !on && !off {
            eprintln!("--set-encryption expects on or off");
            std::process::exit(2);
        }
        let paths = store::Paths::new(&opts.profile);
        let mut data = store::load(&paths);
        data.settings.clipboard_encrypt = on;
        match store::save(&paths, &data) {
            Ok(_) => println!(
                "Encryption at rest {} for profile '{}' ({} clipboard, {} drop, {} notification items rewritten)",
                if on { "ON" } else { "OFF" }, opts.profile, data.clipboard.len(), data.drop_messages.len(), data.notifications.len()
            ),
            Err(e) => {
                eprintln!("Could not save: {e}");
                std::process::exit(1);
            }
        }
        std::process::exit(0);
    }
    if let Some(pin) = set_pin {
        let paths = store::Paths::new(&opts.profile);
        let mut data = store::load(&paths);
        if pin.trim().eq_ignore_ascii_case("off") {
            data.settings.lock_pin_hash.clear();
            data.settings.lock_auto_minutes = 0;
            match store::save(&paths, &data) {
                Ok(_) => println!("App lock PIN removed for profile '{}'", opts.profile),
                Err(e) => { eprintln!("Could not save: {e}"); std::process::exit(1); }
            }
        } else {
            match services::applock::set_pin(&pin) {
                Ok(hash) => {
                    data.settings.lock_pin_hash = hash;
                    match store::save(&paths, &data) {
                        Ok(_) => println!(
                            "App lock PIN set for profile '{}' (lock on start: {}, auto-lock after {} min)",
                            opts.profile, if data.settings.lock_on_start { "on" } else { "off" }, data.settings.lock_auto_minutes
                        ),
                        Err(e) => { eprintln!("Could not save: {e}"); std::process::exit(1); }
                    }
                }
                Err(e) => { eprintln!("{e}"); std::process::exit(2); }
            }
        }
        std::process::exit(0);
    }
    if let Some(mode) = set_lane {
        let m = mode.trim().to_lowercase();
        let on = matches!(m.as_str(), "on" | "true" | "1" | "yes" | "enable");
        let off = matches!(m.as_str(), "off" | "false" | "0" | "no" | "disable");
        if !on && !off {
            eprintln!("--set-lane expects on or off");
            std::process::exit(2);
        }
        let paths = store::Paths::new(&opts.profile);
        let mut data = store::load(&paths);
        data.settings.udp_lane_enabled = on;
        if data.settings.udp_lane_token.trim().is_empty() {
            data.settings.udp_lane_token = format!("{}{}", net::random_pairing_code(), net::random_pairing_code());
        }
        match store::save(&paths, &data) {
            Ok(_) => println!(
                "tdv2 UDP input lane {} for profile '{}' (UDP {}, token {})",
                if on { "ON" } else { "OFF" }, opts.profile, data.settings.udp_lane_port, data.settings.udp_lane_token
            ),
            Err(e) => {
                eprintln!("Could not save: {e}");
                std::process::exit(1);
            }
        }
        std::process::exit(0);
    }
    if let Some(target) = update_target {
        let paths = store::Paths::new(&opts.profile);
        let data = store::load(&paths);
        let pubkey = data.settings.update_pubkey.trim().to_string();
        match services::updater::check_with_key(app::VERSION, &target, if pubkey.is_empty() { None } else { Some(pubkey.as_str()) }) {
            Ok(c) => {
                println!("{}", services::updater::summary(&c));
                println!("signature: {}", if c.signature_ok == Some(true) { "verified against the configured public key" } else { "not checked (no update_pubkey configured)" });
                if !c.published.is_empty() { println!("published: {}", c.published); }
                if !c.notes.is_empty() { println!("notes: {}", c.notes); }
                if !c.url.is_empty() { println!("url: {}", c.url); }
                std::process::exit(if c.newer { 3 } else { 0 });
            }
            Err(e) => {
                eprintln!("Update check failed: {e}");
                std::process::exit(1);
            }
        }
    }
    if mcp_mode {
        std::process::exit(services::mcp::serve(&opts.profile));
    }
    if let Some(rest) = api_args {
        std::process::exit(api_client(&opts.profile, &rest));
    }
    if let Some((addr, json)) = udp_input {
        match net::udp_lane::send_raw(&addr, &json) {
            Ok(n) => {
                println!("Sent {n} byte(s) to {addr} over the tdv2 UDP input lane");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("TwinDesk Native")
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([940.0, 620.0])
        .with_app_id("twindesk-native");
    if let Some((rgba, w, h)) = load_icon_rgba() {
        viewport = viewport.with_icon(Arc::new(eframe::egui::IconData { rgba, width: w, height: h }));
    }
    let native_options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        centered: true,
        system_font_fallback: false,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "TwinDesk Native",
        native_options,
        Box::new(move |cc| Ok(Box::new(TwinDeskApp::new(cc, opts)))),
    ) {
        eprintln!("TwinDesk Native failed to start: {e}");
        std::process::exit(1);
    }
}
