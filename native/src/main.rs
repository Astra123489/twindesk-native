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
        "connection" | "connect" => Some(Page::Connection),
        "explore" | "catalog" => Some(Page::Explore),
        "devices" | "device" => Some(Page::Devices),
        "phone" | "android" => Some(Page::Phone),
        "drop" => Some(Page::Drop),
        "screen" | "mac-pc" | "pc-mac" => Some(Page::Screen),
        "clipboard" | "clip" => Some(Page::Clipboard),
        "files" | "file-sharing" => Some(Page::Files),
        "notifications" | "notifs" => Some(Page::Notifications),
        "rezume" => Some(Page::Rezume),
        "web" => Some(Page::Web),
        "mesh" | "multi" => Some(Page::Mesh),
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
           --smoke              Open the window for a few frames, then exit 0 (CI smoke test)\n\
           --screenshot <path>  Save a PNG of the first rendered frame, then exit\n\
           --exit-after <secs>  Exit automatically after N seconds (benchmarking)\n\
           --version            Print version and exit\n\
           --help               Print this help and exit\n\
         \n\
         Environment overrides (local multi-instance testing):\n\
           TDN_TCP_PORT, TDN_UDP_PORT\n"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = Options { profile: "default".into(), smoke: false, screenshot: None, exit_after: None, hidden: false, start_page: None };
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
            "--hidden" => opts.hidden = true,
            "--smoke" => opts.smoke = true,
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
