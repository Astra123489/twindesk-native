// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Persisted model: settings, peers, clipboard, transfers, notifications, activity, drop chat.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

pub fn new_id(prefix: &str) -> String {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{}-{n}", now_ms())
}

pub fn fmt_time(ts_ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ts_ms)
        .map(|d| d.with_timezone(&chrono::Local).format("%H:%M").to_string())
        .unwrap_or_else(|| "--:--".into())
}

pub fn fmt_datetime(ts_ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ts_ms)
        .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "-".into())
}

pub fn fmt_bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let f = n as f64;
    if f >= GB {
        format!("{:.2} GB", f / GB)
    } else if f >= MB {
        format!("{:.1} MB", f / MB)
    } else if f >= KB {
        format!("{:.1} KB", f / KB)
    } else {
        format!("{n} B")
    }
}

pub fn fmt_ago(ts_ms: i64) -> String {
    let secs = ((now_ms() - ts_ms) / 1000).max(0);
    if secs < 10 {
        "just now".into()
    } else if secs < 60 {
        format!("{secs}s ago")
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86400 {
        format!("{}h ago", secs / 3600)
    } else {
        format!("{}d ago", secs / 86400)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "d_theme")]
    pub theme: String,
    /// UI zoom factor (0.8–1.6; 1.0 = default).
    #[serde(default = "d_ui_scale")]
    pub ui_scale: f32,
    /// Accessibility: larger buttons and hit targets (bigger minimum heights and padding).
    #[serde(default)]
    pub large_targets: bool,
    #[serde(default = "d_accent")]
    pub accent: String,
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default)]
    pub minimize_on_close: bool,
    #[serde(default = "d_true")]
    pub discovery_enabled: bool,
    #[serde(default = "d_tcp")]
    pub tcp_port: u16,
    #[serde(default = "d_udp")]
    pub udp_port: u16,
    #[serde(default = "d_true")]
    pub clipboard_sync: bool,
    #[serde(default = "d_true")]
    pub clipboard_auto_apply: bool,
    #[serde(default = "d_true")]
    pub notifications_enabled: bool,
    #[serde(default)]
    pub received_dir: String,
    #[serde(default)]
    pub device_name: String,
    #[serde(default = "d_max_kb")]
    pub clipboard_max_kb: u32,
    #[serde(default = "d_excluded")]
    pub clipboard_excluded: String,
    #[serde(default)]
    pub allow_remote_terminal: bool,
    #[serde(default)]
    pub flick_auto_send: bool,
    #[serde(default = "d_true")]
    pub os_toasts: bool,
    #[serde(default = "d_true")]
    pub notify_mesh: bool,
    /// Broadcast this computer's cursor position to connected peers (pointer map).
    #[serde(default)]
    pub share_pointer: bool,
    /// Experimental: pushing the cursor against the left/right screen edge hands it to the routed input peer.
    #[serde(default)]
    pub pointer_handoff: bool,
    #[serde(default)]
    pub quiet_hours_enabled: bool,
    #[serde(default = "d_quiet_start")]
    pub quiet_start: u32,
    #[serde(default = "d_quiet_end")]
    pub quiet_end: u32,
    #[serde(default)]
    pub screen_share: bool,
    /// Share the screen as an H.264 video stream (OpenH264) instead of PNG snapshots.
    #[serde(default)]
    pub screen_h264: bool,
    /// Encode the shared screen stream with a hardware Media Foundation encoder (GPU) when one exists.
    #[serde(default)]
    pub screen_hw_encode: bool,
    /// Send the shared screen stream as H.265 (HEVC) instead of H.264 (needs the hardware encoder).
    #[serde(default)]
    pub screen_h265: bool,
    /// Play the phone's audio on this computer while the scrcpy stream runs (Opus audio stream).
    #[serde(default = "d_true")]
    pub mirror_audio: bool,
    /// Ask the phone for H.265 (HEVC) video in scrcpy mirroring instead of H.264.
    #[serde(default)]
    pub mirror_h265: bool,
    /// Share this computer's sound (WASAPI loopback -> Opus) with connected computers.
    #[serde(default)]
    pub audio_share: bool,
    /// Play the sound shared by the other computer on this computer's default output.
    #[serde(default = "d_true")]
    pub audio_receive: bool,
    /// Share the microphone (default input device) instead of this computer's sound.
    #[serde(default)]
    pub audio_share_mic: bool,
    /// Per-computer volume (0..=100) for shared sound, keyed by computer name; absent = 100.
    #[serde(default)]
    pub audio_peer_volumes: std::collections::BTreeMap<String, u8>,
    /// Volume (0..=100) of the other computer's shared sound.
    #[serde(default = "d_100")]
    pub audio_volume: u8,
    /// Mute the other computer's shared sound without changing the volume.
    #[serde(default)]
    pub audio_muted: bool,
    #[serde(default)]
    pub allow_remote_control: bool,
    /// Let paired mesh managers lock, sleep, restart or shut down this computer (off by default).
    #[serde(default)]
    pub allow_mesh_manager: bool,
    #[serde(default)]
    pub rezume_enabled: bool,
    #[serde(default)]
    pub rezume_auto: bool,
    #[serde(default)]
    pub drive_dir: String,
    #[serde(default)]
    pub drive_auto: bool,
    #[serde(default)]
    pub shared_folders: Vec<String>,
    /// Folders shared with one specific computer (key = peer device name).
    #[serde(default)]
    pub device_shared_folders: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub last_phone_serial: String,
    #[serde(default)]
    pub web_enabled: bool,
    #[serde(default = "d_web_port")]
    pub web_port: u16,
    /// TLS phone hub for the Android companion app (notifications in, SMS out).
    #[serde(default)]
    pub phone_hub_enabled: bool,
    #[serde(default = "d_hub_port")]
    pub phone_hub_port: u16,
    #[serde(default)]
    pub phone_hub_token: String,
    /// Upstream TwinDesk Android protocol bridge (UDP 47801 discovery + WSS SAS pairing).
    #[serde(default = "d_true")]
    pub upstream_android_enabled: bool,
    #[serde(default = "d_upstream_port")]
    pub upstream_android_port: u16,
    #[serde(default = "d_true")]
    pub web_https: bool,
    #[serde(default)]
    pub web_token: String,
    #[serde(default)]
    pub web_clients: Vec<WebClient>,
    #[serde(default = "d_lang")]
    pub language: String,
    #[serde(default = "d_true")]
    pub clipboard_encrypt: bool,
    #[serde(default)]
    pub route_files: String,
    #[serde(default)]
    pub route_terminal: String,
    #[serde(default)]
    pub route_input: String,
    #[serde(default)]
    pub route_drive: String,
    #[serde(default = "d_update_url")]
    pub update_url: String,
    /// Hex Ed25519 public key; when set, update manifests must carry a valid signature.
    #[serde(default = "d_update_pubkey")]
    pub update_pubkey: String,
    /// URL / path of a plugin store index ({"plugins":[...]}) loaded from the Local API page.
    #[serde(default)]
    pub plugin_store_url: String,
    /// Optional Ed25519 public key (hex) for verifying plugin store index signatures.
    #[serde(default)]
    pub plugin_store_pubkey: String,
    #[serde(default = "d_true")]
    pub update_auto_check: bool,
    /// App lock PIN hash ("sha256:<salt>:<hash>"); empty = no lock.
    #[serde(default)]
    pub lock_pin_hash: String,
    /// Show the lock screen when TwinDesk Native starts (only when a PIN is set).
    #[serde(default = "d_true")]
    pub lock_on_start: bool,
    /// Auto-lock after this many minutes without keyboard/mouse input (0 = never).
    #[serde(default)]
    pub lock_auto_minutes: u32,
    /// tdv2 UDP input lane: opt-in token-authenticated UDP datagrams carrying remote input events.
    #[serde(default)]
    pub udp_lane_enabled: bool,
    #[serde(default = "d_lane_port")]
    pub udp_lane_port: u16,
    #[serde(default)]
    pub udp_lane_token: String,
    #[serde(default)]
    pub local_api_enabled: bool,
    #[serde(default = "d_api_port")]
    pub local_api_port: u16,
    #[serde(default)]
    pub local_api_token: String,
    #[serde(default)]
    pub ssh_host: String,
    #[serde(default)]
    pub ssh_user: String,
    #[serde(default = "d_ssh_port")]
    pub ssh_port: u16,
    #[serde(default = "d_home_cards")]
    pub home_cards: Vec<String>,
    #[serde(default)]
    pub home_hidden: Vec<String>,
}

fn d_max_kb() -> u32 { 256 }
fn d_excluded() -> String { "keepass.exe, bitwarden.exe, 1password.exe, lastpass.exe".into() }
pub fn default_home_cards() -> Vec<String> {
    ["hero", "stats", "actions", "peers", "coverage", "activity"].iter().map(|s| s.to_string()).collect()
}
fn d_home_cards() -> Vec<String> { default_home_cards() }

fn d_theme() -> String { "dark".into() }
fn d_ui_scale() -> f32 { 1.0 }
fn d_accent() -> String { "purple".into() }
/// Default update feed: the latest GitHub release's signed manifest (full edition zip).
pub const DEFAULT_UPDATE_URL: &str = "https://github.com/Astra123489/twindesk-native/releases/latest/download/latest.json";
/// Ed25519 public key for the project's update manifest signature (seed kept offline).
pub const DEFAULT_UPDATE_PUBKEY: &str = "9259e150170bef63bb451a409665dabbf4c3fc57c6c62f01573ace0c0476bb6b";
fn d_update_url() -> String { DEFAULT_UPDATE_URL.into() }
fn d_update_pubkey() -> String { DEFAULT_UPDATE_PUBKEY.into() }

fn d_true() -> bool { true }
fn d_100() -> u8 { 100 }
fn d_ssh_port() -> u16 { 22 }
fn d_web_port() -> u16 { 47810 }
fn d_hub_port() -> u16 { 47830 }
fn d_upstream_port() -> u16 { 47840 }
fn d_api_port() -> u16 { 47811 }
fn d_lane_port() -> u16 { 47802 }
fn d_lang() -> String { "en".into() }
fn d_tcp() -> u16 { 47801 }
fn d_udp() -> u16 { 47800 }

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: d_theme(),
            ui_scale: d_ui_scale(),
            large_targets: false,
            accent: d_accent(),
            start_with_windows: false,
            minimize_on_close: false,
            discovery_enabled: true,
            tcp_port: d_tcp(),
            udp_port: d_udp(),
            clipboard_sync: true,
            clipboard_auto_apply: true,
            notifications_enabled: true,
            received_dir: String::new(),
            device_name: String::new(),
            clipboard_max_kb: d_max_kb(),
            clipboard_excluded: d_excluded(),
            allow_remote_terminal: false,
            flick_auto_send: false,
            os_toasts: true,
            notify_mesh: true,
            share_pointer: false,
            pointer_handoff: false,
            quiet_hours_enabled: false,
            quiet_start: 22,
            quiet_end: 7,
            screen_share: false,
            screen_h264: false,
            screen_hw_encode: false,
            screen_h265: false,
            mirror_audio: true,
            mirror_h265: false,
            audio_share: false,
            audio_receive: true,
            audio_share_mic: false,
            audio_peer_volumes: std::collections::BTreeMap::new(),
            audio_volume: 100,
            audio_muted: false,
            allow_remote_control: false,
            allow_mesh_manager: false,
            rezume_enabled: false,
            rezume_auto: false,
            drive_dir: String::new(),
            drive_auto: false,
            shared_folders: Vec::new(),
            device_shared_folders: std::collections::BTreeMap::new(),
            last_phone_serial: String::new(),
            web_enabled: false,
            web_port: d_web_port(),
            phone_hub_enabled: false,
            phone_hub_port: d_hub_port(),
            phone_hub_token: String::new(),
            upstream_android_enabled: true,
            upstream_android_port: d_upstream_port(),
            web_https: true,
            web_token: String::new(),
            web_clients: Vec::new(),
            language: d_lang(),
            clipboard_encrypt: true,
            route_files: String::new(),
            route_terminal: String::new(),
            route_input: String::new(),
            route_drive: String::new(),
            update_url: d_update_url(),
            update_pubkey: d_update_pubkey(),
            plugin_store_url: String::new(),
            plugin_store_pubkey: String::new(),
            update_auto_check: true,
            lock_pin_hash: String::new(),
            lock_on_start: true,
            lock_auto_minutes: 0,
            udp_lane_enabled: false,
            udp_lane_port: d_lane_port(),
            udp_lane_token: String::new(),
            local_api_enabled: false,
            local_api_port: d_api_port(),
            local_api_token: String::new(),
            ssh_host: String::new(),
            ssh_user: String::new(),
            ssh_port: 22,
            home_cards: default_home_cards(),
            home_hidden: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Peer {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub tcp_port: u16,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub paired_at: i64,
    #[serde(default)]
    pub last_seen: i64,
    /// Hex SHA-256 fingerprint of the peer's TLS certificate (pinned on first successful connection).
    #[serde(default)]
    pub cert_fp: String,
}

impl Peer {
    pub fn endpoint(&self) -> String {
        if self.address.is_empty() {
            String::new()
        } else if self.tcp_port == 0 {
            self.address.clone()
        } else {
            format!("{}:{}", self.address, self.tcp_port)
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebClient {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub created_at: i64,
    /// Read-only browsers may view status/screen/files but cannot Drop, set clipboard or upload.
    #[serde(default)]
    pub read_only: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClipItem {
    pub id: String,
    pub text: String,
    pub ts: i64,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default = "d_local")]
    pub source: String,
    #[serde(default = "d_text_kind")]
    pub kind: String,
    /// PNG bytes as hex for replayable image history entries (None for text or oversized images).
    #[serde(default)]
    pub image_png: Option<String>,
}

fn d_local() -> String { "local".into() }
fn d_text_kind() -> String { "text".into() }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppNotification {
    pub id: String,
    pub title: String,
    pub body: String,
    pub ts: i64,
    #[serde(default)]
    pub read: bool,
    #[serde(default = "d_info")]
    pub kind: String,
    /// Where the notification came from: "This PC" or a peer name.
    #[serde(default = "d_this_pc")]
    pub source: String,
}

fn d_info() -> String { "info".into() }
fn d_this_pc() -> String { "This PC".into() }
fn d_quiet_start() -> u32 { 22 }
fn d_quiet_end() -> u32 { 7 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityItem {
    pub ts: i64,
    pub kind: String,
    /// English text (shown in APIs, CSV and exports).
    pub text: String,
    /// Optional i18n key + placeholder args: when set, the UI renders the line in the chosen language.
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub args: Vec<String>,
}

impl ActivityItem {
    /// Text in the chosen language: the translated template when the line carries a key, else the stored English text.
    pub fn display(&self, lang: &str) -> String {
        if self.key.is_empty() {
            self.text.clone()
        } else {
            let refs: Vec<&str> = self.args.iter().map(|a| a.as_str()).collect();
            crate::services::i18n_ui::trf(lang, &self.key, &refs)
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransferRecord {
    pub id: String,
    pub name: String,
    /// "out" or "in"
    pub direction: String,
    pub bytes: u64,
    pub total: u64,
    /// queued | sending | done | failed | canceled
    pub status: String,
    #[serde(default)]
    pub path: String,
    pub ts: i64,
    #[serde(default)]
    pub error: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DropMessage {
    pub id: String,
    pub text: String,
    pub ts: i64,
    pub outgoing: bool,
    #[serde(default)]
    pub peer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct RezumeOffer {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoreData {
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub peers: Vec<Peer>,
    #[serde(default)]
    pub clipboard: Vec<ClipItem>,
    #[serde(default)]
    pub notifications: Vec<AppNotification>,
    #[serde(default)]
    pub activity: Vec<ActivityItem>,
    #[serde(default)]
    pub transfers: Vec<TransferRecord>,
    #[serde(default)]
    pub drop_messages: Vec<DropMessage>,
    #[serde(default)]
    pub rezume_offer: Option<RezumeOffer>,
    #[serde(default)]
    pub pending_files: Vec<String>,
}

impl Default for StoreData {
    fn default() -> Self {
        Self {
            device_id: String::new(),
            settings: Settings::default(),
            peers: Vec::new(),
            clipboard: Vec::new(),
            notifications: Vec::new(),
            activity: Vec::new(),
            transfers: Vec::new(),
            drop_messages: Vec::new(),
            rezume_offer: None,
            pending_files: Vec::new(),
        }
    }
}

impl StoreData {
    pub fn push_activity(&mut self, kind: &str, text: impl Into<String>) {
        self.activity.insert(0, ActivityItem { ts: now_ms(), kind: kind.into(), text: text.into(), key: String::new(), args: Vec::new() });
        self.activity.truncate(200);
    }

    /// Record an activity line from a translation key (`ui.act.*`). The stored `text` is the English rendering
    /// (used by APIs, CSV and the web page), while the UI shows the line in the selected language.
    pub fn push_activity_key(&mut self, kind: &str, key: &str, args: &[&str]) {
        let en = crate::services::i18n_ui::trf("en", key, args);
        self.activity.insert(0, ActivityItem { ts: now_ms(), kind: kind.into(), text: en, key: key.into(), args: args.iter().map(|s| s.to_string()).collect() });
        self.activity.truncate(200);
    }

    pub fn notify(&mut self, kind: &str, title: impl Into<String>, body: impl Into<String>) {
        self.notify_from(kind, title, body, "This PC");
    }

    /// Record a notification that came from another computer (source = peer name).
    pub fn notify_from(&mut self, kind: &str, title: impl Into<String>, body: impl Into<String>, source: &str) {
        self.notifications.insert(0, AppNotification {
            id: new_id("n"),
            title: title.into(),
            body: body.into(),
            ts: now_ms(),
            read: false,
            kind: kind.into(),
            source: source.to_string(),
        });
        self.notifications.truncate(100);
    }

    pub fn unread_notifications(&self) -> usize {
        self.notifications.iter().filter(|n| !n.read).count()
    }

    pub fn add_clip(&mut self, text: &str, source: &str, limit: usize) -> Option<ClipItem> {
        let text = text.trim_end_matches(['\r', '\n']);
        if text.trim().is_empty() {
            return None;
        }
        if let Some(pos) = self.clipboard.iter().position(|c| c.text == text) {
            let mut item = self.clipboard.remove(pos);
            item.ts = now_ms();
            item.source = source.to_string();
            self.clipboard.insert(0, item.clone());
            return Some(item);
        }
        let item = ClipItem { id: new_id("c"), text: text.to_string(), ts: now_ms(), pinned: false, source: source.to_string(), kind: "text".into(), image_png: None };
        self.clipboard.insert(0, item.clone());
        // keep pinned + newest `limit`
        let mut unpinned_seen = 0;
        self.clipboard.retain(|c| {
            if c.pinned {
                true
            } else {
                unpinned_seen += 1;
                unpinned_seen <= limit
            }
        });
        Some(item)
    }

    /// Record an image clipboard item as a non-replayable placeholder (images are not persisted in history in v0.2).
    pub fn add_clip_image(&mut self, width: usize, height: usize, source: &str, limit: usize, png_hex: Option<String>) -> ClipItem {
        let label = format!("Image {width}×{height}");
        let item = ClipItem { id: new_id("c"), text: label, ts: now_ms(), pinned: false, source: source.to_string(), kind: "image".into(), image_png: png_hex };
        self.clipboard.insert(0, item.clone());
        let mut unpinned_seen = 0;
        self.clipboard.retain(|c| {
            if c.pinned {
                true
            } else {
                unpinned_seen += 1;
                unpinned_seen <= limit
            }
        });
        // Keep at most 5 unpinned replayable image entries so the JSON store stays small.
        let mut images = 0;
        self.clipboard.retain(|c| {
            if c.kind == "image" && !c.pinned {
                images += 1;
                images <= 5
            } else {
                true
            }
        });
        item
    }
}

pub fn hostname() -> String {
    std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_else(|_| "Windows PC".into())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_thresholds() {
        assert!(fmt_bytes(0).contains('B'));
        assert!(fmt_bytes(1023).contains('B'));
        assert!(fmt_bytes(1024).contains("KB"));
        assert!(fmt_bytes(1_048_576).contains("MB"));
    }

    #[test]
    fn formats_time_and_ago() {
        let now = now_ms();
        assert!(!fmt_time(now).is_empty());
        assert!(!fmt_ago(now).is_empty());
        assert!(!fmt_datetime(now).is_empty());
    }

    #[test]
    fn default_settings_web_defaults() {
        let st = Settings::default();
        assert!(st.web_https);
        assert!(!st.web_enabled);
        assert_eq!(st.web_port, 47810);
        assert!(st.web_clients.is_empty());
        assert_eq!(st.ssh_port, 22);
        assert!((st.ui_scale - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn add_clip_trims_unpinned_but_keeps_pinned() {
        let mut d = StoreData::default();
        let a = d.add_clip("a", "PC", 2).unwrap();
        let _ = d.add_clip("b", "PC", 2).unwrap();
        d.clipboard.iter_mut().find(|c| c.id == a.id).unwrap().pinned = true;
        let _ = d.add_clip("c", "PC", 2).unwrap();
        let _ = d.add_clip("d", "PC", 2).unwrap();
        assert!(d.clipboard.iter().any(|c| c.text == "a" && c.pinned));
        assert!(d.clipboard.iter().any(|c| c.text == "d"));
        assert!(d.clipboard.len() <= 4);
    }

    #[test]
    fn add_clip_image_caps_unpinned_images_at_five() {
        let mut d = StoreData::default();
        for i in 0..7 {
            d.add_clip_image(10, 10, "PC", 50, Some(format!("{i:02x}")));
        }
        let images = d.clipboard.iter().filter(|c| c.kind == "image").count();
        assert_eq!(images, 5, "only 5 unpinned image entries should remain");
        assert!(d.clipboard[0].image_png.is_some());
    }

    #[test]
    fn notifications_default_source_and_roundtrip() {
        let old: AppNotification = serde_json::from_str("{\"id\":\"n1\",\"title\":\"T\",\"body\":\"B\",\"ts\":1,\"kind\":\"info\"}").unwrap();
        assert_eq!(old.source, "This PC");
        let mut d = StoreData::default();
        d.notify_from("warn", "From laptop", "Disk almost full", "Laptop");
        assert_eq!(d.notifications[0].source, "Laptop");
        d.notify("good", "Local", "Done");
        assert_eq!(d.notifications[0].source, "This PC");
    }

    #[test]
    fn default_home_cards_are_unique() {
        let cards = default_home_cards();
        assert_eq!(cards.len(), 6);
        let mut uniq = cards.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), 6);
    }

    #[test]
    fn rezume_offer_roundtrip() {
        let o = RezumeOffer { kind: "link".into(), value: "https://example.com".into(), title: "Example".into(), from: "PC".into(), ts: 7 };
        let back: RezumeOffer = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        assert_eq!(back.value, "https://example.com");
        assert_eq!(back.ts, 7);
    }

    #[test]
    fn activity_keys_render_in_other_languages() {
        let mut d = StoreData::default();
        d.push_activity_key("connection", "ui.act.paired", &["Laptop", "10.0.0.2:47801"]);
        assert_eq!(d.activity[0].text, "Paired with Laptop (10.0.0.2:47801)");
        assert_eq!(d.activity[0].display("en"), d.activity[0].text);
        assert!(d.activity[0].display("de").starts_with("Mit Laptop gekoppelt"), "de: {}", d.activity[0].display("de"));
        assert!(d.activity[0].display("ja").contains("Laptop"), "ja: {}", d.activity[0].display("ja"));
        d.push_activity("warn", "plain line");
        assert_eq!(d.activity[0].display("de"), "plain line", "lines without a key stay as stored");
        let js = serde_json::to_string(&d.activity[0]).unwrap();
        let back: ActivityItem = serde_json::from_str(&js).unwrap();
        assert_eq!(back.display("de"), "plain line");
    }

    #[test]
    fn settings_roundtrip_keeps_new_fields() {
        let mut st = Settings::default();
        st.web_clients.push(WebClient { name: "iPhone".into(), token: "abc".into(), created_at: 42, read_only: false });
        st.shared_folders.push("C:/Share".into());
        st.device_shared_folders.insert("Tablet".into(), vec!["C:/Tablet".into()]);
        st.home_hidden.push("activity".into());
        st.route_files = "peer-a".into();
        st.route_drive = "peer-b".into();
        st.screen_hw_encode = true;
        st.screen_h265 = true;
        st.phone_hub_enabled = true;
        st.phone_hub_token = "hub-token".into();
        let js = serde_json::to_string(&st).unwrap();
        let back: Settings = serde_json::from_str(&js).unwrap();
        assert_eq!(back.web_clients.len(), 1);
        assert_eq!(back.web_clients[0].name, "iPhone");
        assert_eq!(back.shared_folders, vec!["C:/Share".to_string()]);
        assert_eq!(back.device_shared_folders.get("Tablet").map(|v| v.as_slice()), Some(["C:/Tablet".to_string()].as_slice()));
        assert!(back.screen_hw_encode && back.screen_h265, "hardware encoder switches survive a save/load roundtrip");
        assert!(back.phone_hub_enabled && back.phone_hub_port == 47830 && back.phone_hub_token == "hub-token");
        assert!(back.device_shared_folders.get("Other").is_none());
        assert_eq!(back.home_hidden, vec!["activity".to_string()]);
        assert_eq!(back.route_files, "peer-a");
        assert_eq!(back.route_drive, "peer-b");
        assert!(back.route_terminal.is_empty() && back.route_input.is_empty());
    }
}
