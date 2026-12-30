// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Native page registry and sidebar model.
pub mod about;
pub mod activity;
pub mod api;
pub mod apps;
pub mod android_overview;
pub mod audio;
pub mod biounlock;
pub mod calls;
pub mod camera;
pub mod clipboard;
pub mod companion;
pub mod connection;
pub mod cursor;
pub mod devices;
pub mod deck;
pub mod diagnostics;
pub mod drop;
pub mod explore;
pub mod fullkvm;
pub mod files;
pub mod home;
pub mod iphone;
pub mod keyboard;
pub mod mesh;
pub mod media;
pub mod messages;
pub mod mount;
pub mod mesh_manager;
pub mod mirror;
pub mod notifications;
pub mod papps;
pub mod overview;
pub mod phone;
pub mod phone_files;
pub mod remote;
pub mod rezume;
pub mod roadmap;
pub mod screen;
pub mod settings;
pub mod terminal;
pub mod web;

use eframe::egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Home,
    Deck,
    Connection,
    Explore,
    Devices,
    Overview,
    Phone,
    PhoneFiles,
    Papps,
    Mirror,
    Media,
    Mount,
    Messages,
    Calls,
    Camera,
    Biounlock,
    AncsHome,
    IosPapps,
    IosCalls,
    IosOverview,
    AndroidOverview,
    TvOverview,
    IosMirror,
    IosMessages,
    Drop,
    Screen,
    Cursor,
    Keyboard,
    Apps,
    Audio,
    Fullkvm,
    Clipboard,
    Files,
    Notifications,
    Activity,
    Rezume,
    Web,
    Api,
    Mesh,
    MeshManager,
    Iphone,
    Remote,
    Terminal,
    Roadmap,
    Debug,
    Settings,
    About,
}

pub const NAV_GROUPS: &[(&str, &[Page])] = &[
    ("Start", &[Page::Home, Page::Deck, Page::Connection, Page::Explore]),
    ("Devices", &[Page::Overview, Page::Devices, Page::Phone, Page::PhoneFiles, Page::Papps, Page::Mirror, Page::Media, Page::Mount, Page::Messages, Page::Calls, Page::Camera, Page::Biounlock, Page::Remote, Page::Drop, Page::AncsHome, Page::IosPapps, Page::IosCalls, Page::IosOverview, Page::AndroidOverview, Page::TvOverview, Page::IosMirror, Page::IosMessages]),
    ("Screen & Input", &[Page::Screen, Page::Cursor, Page::Keyboard, Page::Apps]),
    ("Share", &[Page::Clipboard, Page::Files, Page::Notifications, Page::Activity, Page::Rezume, Page::Terminal, Page::Audio]),
    ("Web & Mesh", &[Page::Web, Page::Api, Page::Mesh, Page::MeshManager, Page::Iphone, Page::Roadmap]),
    ("System", &[Page::Fullkvm, Page::Debug, Page::Settings, Page::About]),
];

impl Page {
    pub fn all() -> Vec<Page> {
        NAV_GROUPS.iter().flat_map(|(_, ps)| ps.iter().copied()).collect()
    }
    pub fn id(self) -> &'static str {
        match self {
            Page::Home => "home", Page::Deck => "deck", Page::Connection => "connection", Page::Explore => "explore",
            Page::Devices => "devices", Page::Overview => "overview", Page::Phone => "phone", Page::PhoneFiles => "pfiles", Page::Drop => "drop", Page::Screen => "screen", Page::Cursor => "cursor", Page::Keyboard => "keyboard",
            Page::Clipboard => "clipboard", Page::Files => "files", Page::Notifications => "notifications", Page::Activity => "activity", Page::Rezume => "rezume", Page::Web => "web", Page::Api => "api", Page::Mesh => "multi", Page::MeshManager => "meshmgr", Page::Iphone => "iossign", Page::Remote => "remote", Page::Papps => "papps", Page::Mirror => "mirror", Page::Media => "media", Page::Mount => "mount", Page::Messages => "messages", Page::Apps => "apps", Page::Calls => "calls", Page::Camera => "camera", Page::Biounlock => "biounlock", Page::Audio => "audio", Page::Fullkvm => "fullkvm", Page::AncsHome => "ancs-home", Page::IosPapps => "ios-papps", Page::IosCalls => "ios-calls", Page::IosOverview => "ios-overview", Page::AndroidOverview => "android-overview", Page::TvOverview => "tv-overview", Page::IosMirror => "ios-mirror", Page::IosMessages => "ios-messages",
            Page::Terminal => "terminal", Page::Roadmap => "roadmap", Page::Debug => "debug", Page::Settings => "general", Page::About => "about",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "Home", Page::Deck => "Deck", Page::Connection => "Connection", Page::Explore => "Explore",
            Page::Devices => "Devices", Page::Overview => "Overview", Page::Phone => "Phone", Page::PhoneFiles => "Phone Files", Page::Drop => "Drop", Page::Screen => "Screen", Page::Cursor => "Cursor & Input", Page::Keyboard => "Keyboard",
            Page::Clipboard => "Clipboard", Page::Files => "File Sharing", Page::Notifications => "Notifications", Page::Activity => "Activity", Page::Rezume => "ReZume", Page::Web => "TwinDesk Web", Page::Api => "Local API", Page::Mesh => "Mesh", Page::MeshManager => "Mesh manager", Page::Iphone => "TwinDesk iPhone", Page::Remote => "Remote", Page::Papps => "Apps", Page::Mirror => "Mirroring", Page::Media => "Photos", Page::Mount => "Mount", Page::Messages => "Messages", Page::Apps => "Start Apps", Page::Calls => "Calls", Page::Camera => "Camera & Controller", Page::Biounlock => "Phone unlock", Page::Audio => "Audio", Page::Fullkvm => "Login & UAC", Page::AncsHome => "iPhone home", Page::IosPapps => "Share apps", Page::IosCalls => "iPhone calls", Page::IosOverview => "iPhone overview", Page::AndroidOverview => "Android overview", Page::TvOverview => "TV overview", Page::IosMirror => "iPhone mirroring", Page::IosMessages => "iPhone messages",
            Page::Terminal => "Terminal", Page::Roadmap => "Roadmap", Page::Debug => "Diagnostics", Page::Settings => "Settings", Page::About => "About",
        }
    }
    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "Your devices, at a glance.",
            Page::Deck => "Big buttons for the things you do most — touch-friendly control deck.",
            Page::Connection => "Pair with another computer on your network.",
            Page::Explore => "Every TwinDesk feature, and how far the native port has got.",
            Page::Devices => "The computer you are connected to.",
            Page::Overview => "Your computer, the connected computers and the latest events on one screen.",
            Page::Phone => "Android over ADB — groundwork for the full phone bridge.",
            Page::PhoneFiles => "Browse the phone’s storage and copy files both ways. No wireless debugging needed.",
            Page::Drop => "Messages and links with your connected device.",
            Page::Screen => "This computer's screen, captured locally.",
            Page::Cursor => "Share pointers, hand off at screen edges and control the other computer's mouse and keyboard.",
            Page::Keyboard => "Send keys, combos and typed text to the routed input computer — a virtual keyboard for touchscreens.",
            Page::Clipboard => "Copy on one computer, paste on the other.",
            Page::Files => "Send files between computers.",
            Page::Notifications => "What happened on your desk.",
            Page::Activity => "Clipboard, notifications, files and calls, newest first.",
            Page::Rezume => "Pick up where you left off on the other computer.",
            Page::Web => "Join from any browser on your network — basic status and Drop.",
            Page::Api => "Automate TwinDesk Native from scripts over a localhost JSON API.",
            Page::Mesh => "Every device on one desk — topology now, simultaneous mesh later.",
            Page::MeshManager => "The computers that accepted this one as their manager — lock, sleep, restart or shut down with consent.",
            Page::Remote => "Use the phone as this computer's touchpad, keyboard or gamepad.",
            Page::Papps => "Open any phone app in its own window.",
            Page::Mirror => "The phone's screen in a window, with touch, mouse and keyboard.",
            Page::Media => "Browse the phone's photos and videos and copy them here.",
            Page::Mount => "Mirror the phone's storage into a folder and map it as a drive letter.",
            Page::Messages => "Send and read your phone's texts over ADB.",
            Page::Apps => "Launch apps installed on this computer from the Start menu.",
            Page::Calls => "Your phone's call log over ADB and a shortcut to the dialer.",
            Page::Camera => "Cameras on this computer and the camera/controller bridge.",
            Page::Biounlock => "Wake and unlock the phone from here over ADB.",
            Page::Audio => "Hear one computer on the other — test tone now, sound sharing later.",
            Page::Fullkvm => "Lock this computer and restart as administrator; remote login and UAC later.",
            Page::AncsHome => "Calls, messages and shortcuts from an iPhone over Bluetooth ANCS.",
            Page::IosPapps => "Open apps from this computer on an iPhone or iPad.",
            Page::IosCalls => "Calls from an iPhone over Bluetooth.",
            Page::IosOverview => "Join an iPhone or iPad through TwinDesk Web; the iOS companion app is not ported.",
            Page::AndroidOverview => "The phone's status and quick controls over ADB.",
            Page::TvOverview => "Open TwinDesk Web on a TV browser to exchange files and messages.",
            Page::IosMirror => "The iPhone's screen in a window here.",
            Page::IosMessages => "Read and send the iPhone's texts here.",
            Page::Iphone => "Join an iPhone or iPad — QR to TwinDesk Web now; ANCS and the app are planned.",
            Page::Terminal => "Run commands on this computer or the connected one.",
            Page::Roadmap => "TwinDesk Web, Mesh, phones and the road ahead.",
            Page::Debug => "Ports, paths, live memory and recent events for troubleshooting.",
            Page::Settings => "Make TwinDesk Native yours.",
            Page::About => "Low-RAM native TwinDesk.",
        }
    }
    pub fn glyph(self) -> &'static str {
        match self {
            Page::Home => "⌂", Page::Deck => "▦", Page::Connection => "⇄", Page::Explore => "✦", Page::Devices => "▣", Page::Overview => "◨", Page::Phone => "▯", Page::PhoneFiles => "⇅",
            Page::Drop => "✉", Page::Screen => "▤", Page::Cursor => "⌖", Page::Keyboard => "⌨", Page::Clipboard => "❐", Page::Files => "⇧",
            Page::Notifications => "●", Page::Activity => "◷", Page::Rezume => "↪", Page::Web => "◍", Page::Api => "⌗", Page::Mesh => "⁂", Page::MeshManager => "◈", Page::Iphone => "◉", Page::Remote => "◫", Page::Papps => "▦", Page::Mirror => "▣", Page::Media => "▨", Page::Mount => "▥", Page::Messages => "◪", Page::Apps => "◩", Page::Calls => "◐", Page::Camera => "◒", Page::Biounlock => "◖", Page::Audio => "◕", Page::Fullkvm => "◓", Page::AncsHome => "◌", Page::IosPapps => "▢", Page::IosCalls => "◑", Page::IosOverview => "◧", Page::AndroidOverview => "▩", Page::TvOverview => "▭", Page::IosMirror => "▧", Page::IosMessages => "◔", Page::Terminal => ">_", Page::Roadmap => "◎",
            Page::Debug => "✚", Page::Settings => "⚙", Page::About => "ⓘ",
        }
    }
    /// Electron Aether navigation icon (native/assets/nav/<key>.png, 26×26 glass tiles).
    pub fn nav_icon(self) -> &'static str {
        match self {
            Page::Home => "home", Page::Deck => "deck", Page::Connection => "connection", Page::Explore => "activity",
            Page::Devices | Page::Overview | Page::Screen | Page::AndroidOverview | Page::TvOverview => "display",
            Page::Phone => "remote", Page::PhoneFiles => "files", Page::Papps => "apps", Page::Mirror | Page::IosMirror => "receive",
            Page::Media => "camera", Page::Mount => "files", Page::Messages | Page::IosMessages => "drop",
            Page::Calls | Page::IosCalls => "bell", Page::Camera => "camera", Page::Biounlock => "lock", Page::Remote => "remote",
            Page::Drop => "drop", Page::AncsHome | Page::IosPapps | Page::IosOverview | Page::Iphone => "iphone",
            Page::Cursor => "mouse", Page::Keyboard => "keyboard", Page::Apps => "apps", Page::Audio => "audio",
            Page::Fullkvm => "lock", Page::Clipboard => "clipboard", Page::Files => "files", Page::Notifications => "notifications",
            Page::Activity | Page::Roadmap => "activity", Page::Rezume => "rezume", Page::Web => "web",
            Page::Api | Page::Terminal => "terminal", Page::Mesh | Page::MeshManager => "multi",
            Page::Debug => "plugins", Page::Settings => "settings", Page::About => "about",
        }
    }
    pub fn color(self) -> Color32 {
        match self {
            Page::Home => Color32::from_rgb(0x8e, 0x8e, 0x93),
            Page::Deck => Color32::from_rgb(0x30, 0xb0, 0xc7),
            Page::Connection => Color32::from_rgb(0x0a, 0x84, 0xff),
            Page::Explore => Color32::from_rgb(0xff, 0x37, 0x5f),
            Page::Devices => Color32::from_rgb(0x5e, 0x5c, 0xe6),
            Page::Overview => Color32::from_rgb(0x5e, 0x9b, 0xff),
            Page::Phone => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::PhoneFiles => Color32::from_rgb(0x30, 0xd5, 0xc8),
            Page::Drop => Color32::from_rgb(0xff, 0x9f, 0x0a),
            Page::Screen => Color32::from_rgb(0x32, 0xad, 0xe6),
            Page::Cursor => Color32::from_rgb(0x30, 0xd5, 0xc8),
            Page::Keyboard => Color32::from_rgb(0xff, 0xd6, 0x0a),
            Page::Clipboard => Color32::from_rgb(0x30, 0xb0, 0xc7),
            Page::Files => Color32::from_rgb(0x0a, 0x84, 0xff),
            Page::Notifications => Color32::from_rgb(0xff, 0x45, 0x3a),
            Page::Activity => Color32::from_rgb(0x5e, 0x9b, 0xff),
            Page::Rezume => Color32::from_rgb(0xbf, 0x5a, 0xf2),
            Page::Web => Color32::from_rgb(0x30, 0xd5, 0xc8),
            Page::Api => Color32::from_rgb(0xff, 0xd6, 0x0a),
            Page::Mesh => Color32::from_rgb(0xbf, 0x5a, 0xf2),
            Page::MeshManager => Color32::from_rgb(0xff, 0x9f, 0x0a),
            Page::Remote => Color32::from_rgb(0x30, 0xd5, 0xc8),
            Page::Papps => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::Mirror => Color32::from_rgb(0xbf, 0x5a, 0xf2),
            Page::Media => Color32::from_rgb(0xff, 0x9f, 0x0a),
            Page::Mount => Color32::from_rgb(0x5e, 0x9b, 0xff),
            Page::Messages => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::Apps => Color32::from_rgb(0x30, 0xb0, 0xc7),
            Page::Calls => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::Camera => Color32::from_rgb(0xff, 0x37, 0x5f),
            Page::Biounlock => Color32::from_rgb(0xbf, 0x5a, 0xf2),
            Page::Audio => Color32::from_rgb(0x30, 0xb0, 0xc7),
            Page::Fullkvm => Color32::from_rgb(0x64, 0xd2, 0xff),
            Page::AncsHome => Color32::from_rgb(0xff, 0x37, 0x5f),
            Page::IosPapps => Color32::from_rgb(0xff, 0x9f, 0x0a),
            Page::IosCalls => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::IosOverview => Color32::from_rgb(0xbf, 0x5a, 0xf2),
            Page::AndroidOverview => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::TvOverview => Color32::from_rgb(0x64, 0xd2, 0xff),
            Page::IosMirror => Color32::from_rgb(0xbf, 0x5a, 0xf2),
            Page::IosMessages => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::Iphone => Color32::from_rgb(0xff, 0x37, 0x5f),
            Page::Terminal => Color32::from_rgb(0x30, 0xd1, 0x58),
            Page::Roadmap => Color32::from_rgb(0xbf, 0x5a, 0xf2),
            Page::Debug => Color32::from_rgb(0x64, 0xd2, 0xff),
            Page::Settings => Color32::from_rgb(0x8e, 0x8e, 0x93),
            Page::About => Color32::from_rgb(0x64, 0xd2, 0xff),
        }
    }
}
