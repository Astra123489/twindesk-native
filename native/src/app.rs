// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Application state, background event handling, sidebar, top bar, page dispatch, command palette.
use crate::events::{AppEvent, NetEvent};
use crate::model::*;
use crate::net::api::{self, ApiHandle, ApiPeer};
use crate::services::updater::{self, DownloadReport, UpdateCheck};
use crate::net::web::{self, WebHandle};
use crate::net::{NetHandle, NetStart};
use crate::pages::Page;
use crate::platform::{self, Capture, MemInfo};
use crate::services::clipboard::ClipService;
use crate::store::{self, Paths};
use crate::theme::{self, Palette};
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, Margin, Rect, RichText, Stroke, Ui, Vec2, ViewportCommand};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ELECTRON_BASELINE_WS_MB: f64 = 895.6;
pub const ELECTRON_BASELINE_PRIVATE_MB: f64 = 452.3;
pub const ELECTRON_PROCESSES: u32 = 8;

pub struct Options {
    pub profile: String,
    pub smoke: bool,
    pub screenshot: Option<PathBuf>,
    pub exit_after: Option<u64>,
    pub hidden: bool,
    pub start_page: Option<Page>,
    pub lang: Option<String>,
}

pub struct ScreenInfo {
    pub width: u32,
    pub height: u32,
    pub full_width: u32,
    pub full_height: u32,
    pub took_ms: u128,
    pub monitors: i32,
    pub captured_at: i64,
}

#[derive(Clone, Debug)]
pub struct TermLine {
    pub command: String,
    pub output: String,
    pub code: i32,
    pub ts: i64,
    pub remote: bool,
    pub ssh: bool,
}

enum Action {
    Go(Page),
    ToggleTheme,
    TogglePairing,
    CopyAddress,
    RefreshDiscovery,
    OpenReceived,
    OpenData,
    Lock,
    Quit,
}

/// Encoder used by the screen-share worker: software OpenH264 or a hardware Media Foundation MFT.
enum ShareEnc {
    Soft(crate::services::video::H264Encoder),
    Hw(crate::services::mf_encode::HwEncoder),
}

impl ShareEnc {
    fn encode_rgb(&mut self, rgb: &[u8]) -> Result<Vec<u8>, String> {
        match self {
            ShareEnc::Soft(e) => e.encode_rgb(rgb),
            ShareEnc::Hw(e) => e.encode_rgb(rgb),
        }
    }
    fn codec(&self) -> &'static str {
        match self {
            ShareEnc::Hw(e) if e.is_hevc() => "h265",
            _ => "h264",
        }
    }
    fn label(&self) -> String {
        match self {
            ShareEnc::Soft(_) => "OpenH264".to_string(),
            ShareEnc::Hw(e) => e.name().to_string(),
        }
    }
}

pub struct TwinDeskApp {
    pub(crate) paths: Paths,
    pub(crate) data: StoreData,
    pub(crate) net: NetHandle,
    pub(crate) web: Option<WebHandle>,
    /// TLS phone hub for the Android companion app (notifications in, SMS out).
    pub(crate) hub: Option<crate::net::phone_hub::PhoneHubHandle>,
    /// Real TwinDesk for Android bridge (UDP 47801 discovery + WSS SAS pairing).
    pub(crate) upstream: Option<crate::net::upstream::UpstreamHandle>,
    pub(crate) api: Option<ApiHandle>,
    pub(crate) udp_lane: Option<crate::net::udp_lane::UdpLane>,
    pub(crate) plugins: Vec<crate::services::plugins::PluginManifest>,
    pub(crate) clip: ClipService,
    pub(crate) events_tx: Sender<AppEvent>,
    events_rx: Receiver<AppEvent>,
    pub(crate) page: Page,
    pub(crate) p: Palette,
    pub(crate) started: Instant,
    pub(crate) mem: MemInfo,
    last_mem: Instant,
    pub(crate) allow_pairing: bool,
    pub(crate) connect_addr: String,
    pub(crate) connect_code: String,
    pub(crate) connect_msg: Option<(bool, String)>,
    pub(crate) pending_files: Vec<PathBuf>,
    pub(crate) screen_tex: Option<egui::TextureHandle>,
    pub(crate) screen_info: Option<ScreenInfo>,
    pub(crate) screen_error: Option<String>,
    pub(crate) remote_tex: Option<egui::TextureHandle>,
    pub(crate) remote_info: Option<(u32, u32, i64)>,
    pub(crate) remote_frames: u32,
    pub(crate) screen_share: Arc<AtomicBool>,
    pub(crate) screen_h264: Arc<AtomicBool>,
    /// Encode the screen stream with a hardware Media Foundation encoder (read by the share worker).
    pub(crate) screen_hw: Arc<AtomicBool>,
    /// Send the screen stream as H.265/HEVC instead of H.264 (read by the share worker).
    pub(crate) screen_h265: Arc<AtomicBool>,
    /// Name of the encoder the share worker is using right now ("OpenH264" / MFT name).
    pub(crate) screen_enc: Arc<std::sync::Mutex<String>>,
    /// Share this computer's sound with connected peers (WASAPI loopback -> Opus).
    pub(crate) audio_share: Arc<AtomicBool>,
    /// Share the microphone instead of this computer's sound (read by the share worker).
    pub(crate) audio_share_mic: Arc<AtomicBool>,
    /// State shared with the background auto-sync of the mapped phone mirror folder.
    pub(crate) mount_auto: Arc<std::sync::Mutex<crate::pages::mount::MountAutoState>>,
    /// Playback volume (0..=100) of the other computer's shared sound (0 while muted).
    pub(crate) audio_gain: Arc<std::sync::atomic::AtomicU32>,
    /// Opus packets sent / received so far on the sound-sharing channel.
    pub(crate) audio_sent: Arc<std::sync::atomic::AtomicU32>,
    pub(crate) audio_recv_packets: u32,
    /// Playback of the other computer's sound (started on the first incoming packet).
    pub(crate) audio_player: Option<crate::services::audio_share::AudioPlayer>,
    /// Names of the computers whose shared sound has been heard since start (for per-computer volume).
    pub(crate) audio_peers_heard: Vec<String>,
    pub(crate) audio_share_err: Option<String>,
    pub(crate) video_dec: Option<crate::services::video::H264Decoder>,
    pub(crate) video_dec_h265: Option<crate::services::h265::H265Decoder>,
    pub(crate) remote_codec: &'static str,
    pub(crate) term_input: String,
    pub(crate) term_log: Vec<TermLine>,
    pub(crate) term_running: bool,
    pub(crate) drop_input: String,
    pub(crate) palette_open: bool,
    /// Active section on the Settings page (Electron-style in-page sections: 0 Appearance …).
    pub(crate) settings_section: usize,
    /// Active tab on the File Sharing page (0 Send & receive, 1 Drive, 2 Shared folders, 3 QR, 4 SMB).
    pub(crate) files_tab: usize,
    /// Active section on the Connection page (0 Nearby, 1 Paired, 2 Pairing, 3 This computer).
    pub(crate) conn_section: usize,
    /// Active tab on Camera & Controller (0 Camera, 1 Controller).
    pub(crate) camera_tab: usize,
    pub(crate) palette_query: String,
    palette_focus: bool,
    // app lock (PIN)
    pub(crate) locked: bool,
    pub(crate) lock_input: String,
    pub(crate) lock_error: Option<String>,
    pub(crate) lock_focus: bool,
    pub(crate) lock_fails: u32,
    pub(crate) lock_wait_until: Option<Instant>,
    pub(crate) last_activity: Instant,
    pub(crate) lock_cur: String,
    pub(crate) lock_new: String,
    pub(crate) lock_new2: String,
    pub(crate) lock_msg: Option<(bool, String)>,
    pub(crate) explore_query: String,
    pub(crate) explore_status: String,
    pub(crate) toast: Option<(String, Instant)>,
    pub(crate) show_licenses: bool,
    pub(crate) home_edit: bool,
    pub(crate) term_remote: bool,
    pub(crate) term_ssh: bool,
    pub(crate) term_pending_remote: Option<String>,
    pub(crate) flick_anim: Option<(String, Instant)>,
    pub(crate) remote_control: bool,
    pub(crate) remote_text: String,
    pub(crate) remote_move_at: Option<Instant>,
    pub(crate) remote_drag: Option<(f32, f32)>,
    pub(crate) ssh_status: Option<crate::services::ssh::SshStatus>,
    pub(crate) ssh_msg: Option<(bool, String)>,
    pub(crate) peer_pointers: std::collections::HashMap<String, (f32, f32, Instant)>,
    pub(crate) pointer_handoff: Arc<AtomicBool>,
    pub(crate) handoff_target: Arc<std::sync::Mutex<Option<String>>>,
    pub(crate) adb_devices: Vec<crate::services::adb::AdbDevice>,
    pub(crate) adb_msg: Option<(bool, String)>,
    pub(crate) adb_path: Option<std::path::PathBuf>,
    pub(crate) phone_addr: String,
    pub(crate) phone_notif_seen: std::collections::HashSet<String>,
    pub(crate) deck_drop: String,
    pub(crate) deck_clip: String,
    pub(crate) plugin_store: Vec<crate::services::plugin_store::StoreEntry>,
    pub(crate) plugin_store_msg: Option<(bool, String)>,
    pub(crate) phone_apps: Vec<String>,
    pub(crate) phone_apps_msg: Option<(bool, String)>,
    pub(crate) phone_url: String,
    pub(crate) phone_reboot_confirm: bool,
    pub(crate) phone_uninstall_confirm: Option<String>,
    pub(crate) phone_png: Option<Vec<u8>>,
    /// URL captured from the active browser tab for ReZume (session only).
    pub(crate) rezume_browser_url: Option<String>,
    pub(crate) kb_mods: u8,
    pub(crate) kb_text: String,
    pub(crate) phone_pair_addr: String,
    pub(crate) phone_pair_code: String,
    pub(crate) phone_type_text: String,
    pub(crate) clip_query: String,
    pub(crate) notif_unread_only: bool,
    pub(crate) drop_query: String,
    pub(crate) drive_trash_confirm: bool,
    pub(crate) notif_query: String,
    pub(crate) notif_source: String,
    pub(crate) web_client_name: String,
    pub(crate) smb_share_name: String,
    pub(crate) target_peer: Option<String>,
    pub(crate) update_check: Option<Result<UpdateCheck, String>>,
    pub(crate) update_running: bool,
    pub(crate) update_auto_done: bool,
    /// True while the startup check is allowed to download and install an update by itself.
    pub(crate) auto_install_update: bool,
    pub(crate) update_download: Option<Result<DownloadReport, String>>,
    pub(crate) update_downloading: bool,
    pub(crate) confirm_install_update: bool,
    pub(crate) adb_selected: Option<String>,
    pub(crate) adb_info: Vec<(String, String)>,
    pub(crate) phone_tex: Option<egui::TextureHandle>,
    pub(crate) phone_tex_info: Option<(u32, u32, i64)>,
    pub(crate) phone_path: String,
    pub(crate) phone_files: Vec<crate::services::adb::AdbFile>,
    pub(crate) phone_files_msg: Option<(bool, String)>,
    pub(crate) phone_confirm_delete: Option<String>,
    pub(crate) activity_filter: String,
    pub(crate) activity_query: String,
    pub(crate) activity_clear_confirm: bool,
    pub(crate) phone_new_folder: String,
    pub(crate) mesh_power_msg: Option<(bool, String)>,
    pub(crate) mesh_power_pending: Option<String>,
    pub(crate) mesh_power_arm: Option<(String, String)>,
    pub(crate) media_path: String,
    pub(crate) media_files: Vec<crate::services::adb::AdbFile>,
    pub(crate) media_msg: Option<(bool, String)>,
    pub(crate) media_preview: Option<(String, egui::TextureHandle, u32, u32)>,
    pub(crate) papps_list: Vec<String>,
    pub(crate) papps_query: String,
    pub(crate) papps_msg: Option<(bool, String)>,
    pub(crate) papps_confirm_uninstall: Option<String>,
    pub(crate) apps_list: Vec<(String, String)>,
    pub(crate) apps_query: String,
    pub(crate) apps_scanned: bool,
    pub(crate) mount_phone_folder: String,
    pub(crate) mount_dir: String,
    pub(crate) mount_letter: String,
    pub(crate) mount_msg: Option<(bool, String)>,
    pub(crate) mount_mapped: Option<String>,
    pub(crate) mount_loaded: bool,
    pub(crate) msg_number: String,
    pub(crate) msg_text: String,
    pub(crate) msg_msgs: Vec<crate::pages::messages::SmsMsg>,
    pub(crate) msg_thread: Option<String>,
    pub(crate) plugin_script_confirm: Option<(String, String)>,
    pub(crate) gamepad_forward: bool,
    pub(crate) pad_seen: Option<(u32, crate::services::gamepad::Pad)>,
    pub(crate) pad_prev_buttons: u16,
    pub(crate) pad_pos: (f32, f32),
    pub(crate) pad_last: Option<std::time::Instant>,
    pub(crate) pad_wheel_last: Option<std::time::Instant>,
    pub(crate) smb_shares: Vec<(String, String)>,
    pub(crate) smb_msg: Option<(bool, String)>,
    pub(crate) smb_remove_confirm: Option<String>,
    pub(crate) smb_shares_loaded: bool,
    pub(crate) msg_msg: Option<(bool, String)>,
    pub(crate) audio_msg: Option<(bool, String)>,
    pub(crate) calls_log: Vec<crate::pages::calls::CallEntry>,
    pub(crate) calls_msg: Option<(bool, String)>,
    pub(crate) camera_list: Vec<String>,
    pub(crate) camera_loaded: bool,
    pub(crate) camera_msg: Option<(bool, String)>,
    pub(crate) kvm_elevated: Option<bool>,
    pub(crate) kvm_msg: Option<(bool, String)>,
    pub(crate) unlock_pin: String,
    pub(crate) unlock_msg: Option<(bool, String)>,
    pub(crate) aov_info: Vec<(String, String)>,
    pub(crate) aov_msg: Option<(bool, String)>,
    pub(crate) aov_loaded: bool,
    pub(crate) aov_bright: String,
    pub(crate) aov_rotate: Option<bool>,
    pub(crate) pf_phone_path: String,
    pub(crate) pf_phone_files: Vec<crate::services::adb::AdbFile>,
    pub(crate) pf_phone_msg: Option<(bool, String)>,
    pub(crate) pf_phone_confirm: Option<String>,
    pub(crate) pf_phone_rename: Option<(String, String)>,
    pub(crate) pf_phone_new: String,
    pub(crate) pf_local_path: String,
    pub(crate) pf_local_entries: Vec<(String, bool, u64)>,
    pub(crate) pf_local_msg: Option<(bool, String)>,
    pub(crate) pf_local_confirm: Option<String>,
    pub(crate) pf_local_rename: Option<(String, String)>,
    pub(crate) pf_local_new: String,
    pub(crate) phone_rename: Option<(String, String)>,
    pub(crate) scrcpy: Option<crate::services::scrcpy_server::ScrcpySession>,
    pub(crate) scrcpy_tex: Option<egui::TextureHandle>,
    pub(crate) scrcpy_info: Option<(u32, u32, i64)>,
    pub(crate) scrcpy_frames: u32,
    pub(crate) scrcpy_msg: Option<(bool, String)>,
    /// App name typed for the scrcpy start-app message (package name, or ?Name / +package).
    pub(crate) scrcpy_app: String,
    pub(crate) phone_stream: Option<crate::services::phone_stream::PhoneStream>,
    pub(crate) phone_stream_tex: Option<egui::TextureHandle>,
    pub(crate) phone_stream_info: Option<(u32, u32, i64)>,
    pub(crate) phone_stream_frames: u32,
    pub(crate) phone_stream_msg: Option<(bool, String)>,
    pub(crate) phone_live: Arc<AtomicBool>,
    pub(crate) phone_live_serial: Arc<std::sync::Mutex<Option<String>>>,
    pub(crate) phone_frames: u32,
    pub(crate) last_ip: String,
    tray: Option<tray_icon::TrayIcon>,
    /// Last tray menu key (menu is rebuilt only when this changes, like Electron's trayKey).
    tray_key: String,
    /// Whether the tray icon currently shows the connected variant.
    tray_connected: bool,
    pub(crate) icon_tex: Option<egui::TextureHandle>,
    /// Electron Aether glass-tile icons for the sidebar (26×26, shared per icon key).
    pub(crate) nav_icons: std::collections::HashMap<Page, egui::TextureHandle>,
    // automation flags
    opts: Options,
    frames: u64,
    screenshot_taken: bool,
    quitting: bool,
}

impl TwinDeskApp {
    pub fn new(cc: &eframe::CreationContext<'_>, opts: Options) -> Self {
        let ctx = cc.egui_ctx.clone();
        let paths = Paths::new(&opts.profile);
        let mut data = store::load(&paths);
        if let Some(l) = &opts.lang {
            if crate::services::i18n::is_supported(l) {
                data.settings.language = l.clone();
            }
        }
        theme::install_fonts(&ctx, &data.settings.language);
        ctx.set_zoom_factor(data.settings.ui_scale.clamp(0.8, 1.6));
        // Apply CLI port overrides for local multi-instance testing.
        if let Ok(p) = std::env::var("TDN_TCP_PORT") {
            if let Ok(v) = p.parse::<u16>() {
                data.settings.tcp_port = v;
            }
        }
        if let Ok(p) = std::env::var("TDN_UDP_PORT") {
            if let Ok(v) = p.parse::<u16>() {
                data.settings.udp_port = v;
            }
        }
        let p = Palette::new(data.settings.theme != "light", &data.settings.accent);
        theme::apply_style(&ctx, &p, data.settings.large_targets);

        let (tx, rx) = channel::<AppEvent>();
        let received_dir = paths.received_dir(&data);
        let _ = std::fs::create_dir_all(&received_dir);
        let net = NetHandle::start(NetStart {
            device_id: data.device_id.clone(),
            device_name: data.settings.device_name.clone(),
            tcp_port: data.settings.tcp_port,
            udp_port: data.settings.udp_port,
            discovery_enabled: data.settings.discovery_enabled,
            pairing_code: None,
            paired: data.peers.clone(),
            received_dir,
            allow_remote_terminal: data.settings.allow_remote_terminal,
            allow_remote_control: data.settings.allow_remote_control,
            rezume_enabled: data.settings.rezume_enabled,
            drive_dir: std::path::PathBuf::from(&data.settings.drive_dir),
            data_dir: paths.dir.clone(),
        }, tx.clone(), ctx.clone()).expect("failed to start network services");
        net.set_allow_mesh_manager(data.settings.allow_mesh_manager);
        if data.settings.web_token.trim().is_empty() {
            data.settings.web_token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
        }
        let web_identity = crate::net::tls::Identity::load_or_create(&paths.dir).ok().map(Arc::new);
        let web = web::start(data.settings.web_port, data.settings.web_enabled, paths.received_dir(&data), data.settings.web_https, data.settings.web_token.clone(), web_identity.clone(), tx.clone(), ctx.clone()).ok();
        let hub = crate::net::tls::Identity::load_or_create(&paths.dir).ok().map(Arc::new).and_then(|id| crate::net::phone_hub::start(data.settings.phone_hub_port, data.settings.phone_hub_enabled, data.settings.phone_hub_token.clone(), id, tx.clone(), ctx.clone()).ok());
        let upstream = web_identity.clone().and_then(|id| {
            crate::net::upstream::start(
                data.settings.upstream_android_port, data.settings.upstream_android_enabled,
                id, data.device_id.clone(), data.settings.device_name.clone(),
                paths.dir.clone(), tx.clone(), ctx.clone(),
            ).ok()
        });
        // Shared audio tap: sound sharing pushes its Opus packets here so browsers can listen on /audio.opus.
        let audio_tap = std::sync::Arc::new(std::sync::Mutex::new(crate::net::web::AudioTap::default()));
        let web_audio_listeners = match &web {
            Some(w) => { w.set_audio_tap(audio_tap.clone()); w.audio_listeners() }
            None => std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        };
        if data.settings.local_api_token.trim().is_empty() {
            data.settings.local_api_token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
        }
        let api = api::start(data.settings.local_api_port, data.settings.local_api_enabled, data.settings.local_api_token.clone(), tx.clone(), ctx.clone()).ok();
        if data.settings.udp_lane_token.trim().is_empty() {
            data.settings.udp_lane_token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
        }
        let udp_lane = crate::net::udp_lane::UdpLane::start(data.settings.udp_lane_port, data.settings.udp_lane_enabled, data.settings.udp_lane_token.clone(), tx.clone(), ctx.clone()).ok();
        let plugins = crate::services::plugins::scan(&paths.dir);
        // Pointer handoff worker: when enabled, pushing the cursor against the left/right screen edge
        // warps the remote pointer to the opposite side of the routed input peer and recentres locally.
        let pointer_handoff = Arc::new(AtomicBool::new(data.settings.pointer_handoff));
        let handoff_target: Arc<std::sync::Mutex<Option<String>>> = Arc::new(std::sync::Mutex::new(None));
        {
            let flag = pointer_handoff.clone();
            let target = handoff_target.clone();
            let net2 = net.clone();
            let tx2 = tx.clone();
            let ctx2 = ctx.clone();
            let lane2 = udp_lane.clone();
            let _ = std::thread::Builder::new().name("td-pointer".into()).spawn(move || {
                let mut last = Instant::now() - Duration::from_secs(5);
                loop {
                    std::thread::sleep(Duration::from_millis(80));
                    if !flag.load(Ordering::Relaxed) {
                        continue;
                    }
                    let tgt = target.lock().unwrap().clone();
                    let Some(tgt) = tgt else { continue };
                    if last.elapsed() < Duration::from_millis(1500) {
                        continue;
                    }
                    let Some((x, y)) = platform::cursor_pos_norm() else { continue };
                    if let Some(edge) = crate::services::pointer::edge_hit(x, y, 0.003) {
                        let (ex, ey) = crate::services::pointer::handoff_entry(edge, y, 0.05);
                        // Low-latency path first: the tdv2 UDP lane to the same computer, when both sides run it.
                        let mut handed = false;
                        if let Some(lane) = &lane2 {
                            if lane.stats().enabled {
                                let ip = tgt.rsplit_once(':').map(|(h, _)| h.to_string()).unwrap_or_else(|| tgt.clone());
                                let dest = format!("{ip}:{}", lane.port());
                                handed = lane.send_test(&dest, "move", ex, ey, "").is_ok();
                            }
                        }
                        if !handed {
                            handed = net2.send_remote_input_to(&tgt, "move", ex, ey, "");
                        }
                        if handed {
                            platform::set_cursor_norm(0.5, 0.5);
                            last = Instant::now();
                            let _ = tx2.send(AppEvent::PointerHanded { to: tgt.clone() });
                            ctx2.request_repaint();
                        }
                    }
                }
            });
        }
        let clip = ClipService::spawn(tx.clone(), ctx.clone());

        let adb_path = crate::services::adb::find_adb();

        // Screen sharing worker: an H.264 stream (OpenH264, up to 10 fps, 960×540, ~800 kb/s) when
        // screen_h264 is on, otherwise a PNG preview frame roughly once per second.
        let screen_share = Arc::new(AtomicBool::new(data.settings.screen_share));
        let screen_h264 = Arc::new(AtomicBool::new(data.settings.screen_h264));
        let screen_hw = Arc::new(AtomicBool::new(data.settings.screen_hw_encode));
        let screen_h265 = Arc::new(AtomicBool::new(data.settings.screen_h265));
        let screen_enc: Arc<std::sync::Mutex<String>> = Arc::new(std::sync::Mutex::new(String::new()));
        {
            let flag = screen_share.clone();
            let h264 = screen_h264.clone();
            let hw_flag = screen_hw.clone();
            let h265_flag = screen_h265.clone();
            let enc_name = screen_enc.clone();
            let net2 = net.clone();
            let ctx2 = ctx.clone();
            let _ = std::thread::Builder::new().name("td-screen-share".into()).spawn(move || {
                // (width, height, hardware, hevc) of the encoder currently open.
                let mut enc: Option<ShareEnc> = None;
                let mut enc_key = (0usize, 0usize, false, false);
                let mut pts_ms: u64 = 0;
                loop {
                    let use_h264 = h264.load(Ordering::Relaxed);
                    std::thread::sleep(Duration::from_millis(if use_h264 { 100 } else { 900 }));
                    if !flag.load(Ordering::Relaxed) || net2.active().is_none() {
                        enc = None;
                        enc_key = (0, 0, false, false);
                        if let Ok(mut g) = enc_name.lock() { g.clear(); }
                        #[cfg(windows)]
                        platform::dxgi::release();
                        continue;
                    }
                    let Ok(cap) = platform::capture_primary_monitor() else { continue };
                    if use_h264 {
                        let (sw, sh) = crate::services::video::stream_size(cap.width as usize, cap.height as usize, 960, 540);
                        if sw < 2 || sh < 2 {
                            continue;
                        }
                        let want_hw = hw_flag.load(Ordering::Relaxed);
                        let want_hevc = want_hw && h265_flag.load(Ordering::Relaxed);
                        let want = (sw, sh, want_hw, want_hevc);
                        if enc.is_none() || enc_key != want {
                            enc = None;
                            enc_key = want;
                            #[cfg(windows)]
                            if want_hw {
                                // Hardware H.264/HEVC through Media Foundation; HEVC falls back to
                                // hardware H.264 and then to the software OpenH264 encoder.
                                match crate::services::mf_encode::HwEncoder::new(sw, sh, 10, 800, want_hevc) {
                                    Ok(e) => { enc_key = (sw, sh, true, want_hevc); enc = Some(ShareEnc::Hw(e)); }
                                    Err(_) if want_hevc => {
                                        if let Ok(e) = crate::services::mf_encode::HwEncoder::new(sw, sh, 10, 800, false) {
                                            enc_key = (sw, sh, true, false);
                                            enc = Some(ShareEnc::Hw(e));
                                        }
                                    }
                                    Err(_) => {}
                                }
                            }
                            if enc.is_none() {
                                match crate::services::video::H264Encoder::new(sw, sh, 10, 800) {
                                    Ok(mut e) => { e.force_keyframe(); enc_key = (sw, sh, false, false); enc = Some(ShareEnc::Soft(e)); }
                                    Err(_) => { if let Ok(mut g) = enc_name.lock() { g.clear(); } continue; }
                                }
                            }
                            if let Ok(mut g) = enc_name.lock() { *g = enc.as_ref().map(|e| e.label()).unwrap_or_default(); }
                        }
                        let rgb = crate::services::video::scale_rgb(&cap.rgb, cap.width as usize, cap.height as usize, sw, sh);
                        if let Some(e) = enc.as_mut() {
                            if let Ok(au) = e.encode_rgb(&rgb) {
                                if !au.is_empty() && au.len() <= 4 * 1024 * 1024 {
                                    let codec = e.codec();
                                    let key = if codec == "h265" { crate::services::video::is_keyframe_hevc(&au) } else { crate::services::video::is_keyframe(&au) };
                                    let _ = net2.send_video_frame(sw, sh, key, pts_ms, &au, codec);
                                    pts_ms = pts_ms.wrapping_add(100);
                                    ctx2.request_repaint();
                                }
                            }
                        }
                    } else {
                        enc = None;
                        enc_key = (0, 0, false, false);
                        if let Ok(png) = crate::services::clipboard::encode_rgb_png(cap.width as usize, cap.height as usize, &cap.rgb) {
                            if png.len() <= 8 * 1024 * 1024 {
                                let _ = net2.send_screen_frame(cap.width as usize, cap.height as usize, &png);
                                ctx2.request_repaint();
                            }
                        }
                    }
                }
            });
        }

        // Sound-sharing worker: while enabled and a peer is connected, capture this computer's
        // sound (WASAPI loopback) as 20 ms Opus frames and stream them over the peer session.
        let audio_share = Arc::new(AtomicBool::new(data.settings.audio_share));
        let audio_share_mic = Arc::new(AtomicBool::new(data.settings.audio_share_mic));
        // Mount auto-sync worker: while a drive letter is mapped, pull new or changed files every 15 s.
        let mount_auto = Arc::new(std::sync::Mutex::new(crate::pages::mount::MountAutoState::default()));
        if let Some(adb) = adb_path.clone() {
            let st = mount_auto.clone();
            let _ = std::thread::Builder::new().name("td-mount-sync".into()).spawn(move || loop {
                std::thread::sleep(Duration::from_secs(15));
                let job = {
                    let g = st.lock().unwrap();
                    match (&g.folder, &g.dir, &g.serial) {
                        (Some(f), Some(d), Some(s)) => Some((f.clone(), d.clone(), s.clone())),
                        _ => None,
                    }
                };
                if let Some((folder, dir, serial)) = job {
                    match crate::pages::mount::sync_once(&adb, &serial, &folder, std::path::Path::new(&dir)) {
                        Ok(n) => {
                            let mut g = st.lock().unwrap();
                            g.updated += n as u64;
                            g.last_error = None;
                        }
                        Err(e) => {
                            let mut g = st.lock().unwrap();
                            g.last_error = Some(e);
                        }
                    }
                }
            });
        }
        let audio_sent = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let audio_gain = Arc::new(std::sync::atomic::AtomicU32::new(if data.settings.audio_muted { 0 } else { data.settings.audio_volume.min(100) as u32 }));
        {
            let flag = audio_share.clone();
            let mic_flag = audio_share_mic.clone();
            let sent = audio_sent.clone();
            let net2 = net.clone();
            let tap2 = audio_tap.clone();
            let listeners2 = web_audio_listeners.clone();
            let _ = std::thread::Builder::new().name("td-audio-share-ctl".into()).spawn(move || {
                use crate::services::audio_share::ShareSource;
                let mut capture: Option<(ShareSource, crate::services::audio_share::SystemAudio)> = None;
                loop {
                    std::thread::sleep(Duration::from_millis(300));
                    let want = flag.load(Ordering::Relaxed) && (net2.active().is_some() || listeners2.load(Ordering::Relaxed) > 0);
                    let source = if mic_flag.load(Ordering::Relaxed) { ShareSource::Microphone } else { ShareSource::System };
                    if !want {
                        if let Some((_, mut c)) = capture.take() {
                            c.stop();
                        }
                        continue;
                    }
                    // Switching between system sound and microphone restarts the capture.
                    if let Some((running, _)) = &capture {
                        if *running != source {
                            if let Some((_, mut c)) = capture.take() {
                                c.stop();
                            }
                        }
                    }
                    if capture.is_none() {
                        let net3 = net2.clone();
                        let sent3 = sent.clone();
                        let tap3 = tap2.clone();
                        let sink = move |pkt: Vec<u8>| {
                            tap3.lock().unwrap().push(pkt.clone());
                            if net3.send_audio_frame(&pkt) {
                                sent3.fetch_add(1, Ordering::Relaxed);
                            }
                        };
                        let started = match source {
                            ShareSource::System => crate::services::audio_share::start_capture(sink),
                            ShareSource::Microphone => crate::services::audio_share::start_mic_capture(sink),
                        };
                        match started {
                            Ok(c) => capture = Some((source, c)),
                            Err(_) => std::thread::sleep(Duration::from_secs(2)),
                        }
                    }
                }
            });
        }

        // Live phone preview worker: captures a PNG frame roughly every 800 ms while enabled and a device is selected.
        let phone_live = Arc::new(AtomicBool::new(false));
        let phone_live_serial: Arc<std::sync::Mutex<Option<String>>> = Arc::new(std::sync::Mutex::new(None));
        if let Some(adb_path) = adb_path.clone() {
            let live_flag = phone_live.clone();
            let live_serial = phone_live_serial.clone();
            let ev = tx.clone();
            let cx = ctx.clone();
            let _ = std::thread::Builder::new().name("td-phone-live".into()).spawn(move || loop {
                std::thread::sleep(Duration::from_millis(800));
                if !live_flag.load(Ordering::Relaxed) {
                    continue;
                }
                let serial = live_serial.lock().unwrap().clone();
                if let Some(serial) = serial {
                    if let Ok(png) = crate::services::adb::screencap(&adb_path, &serial) {
                        let _ = ev.send(AppEvent::PhoneFrame(png));
                        cx.request_repaint();
                    }
                }
            });
        }

        // Icon texture (window/tray icon comes from the same bytes).
        let icon_tex = load_icon_rgba().and_then(|(rgba, w, h)| {
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            Some(ctx.load_texture("td-icon", img, egui::TextureOptions::LINEAR))
        });
        let nav_icons = load_nav_icons(&ctx);
        let tray = make_tray().ok();

        let initial_pending: Vec<PathBuf> = data.pending_files.iter().filter(|p| std::path::Path::new(p).is_file()).map(PathBuf::from).collect();
        let locked = crate::services::applock::has_pin(&data.settings.lock_pin_hash) && data.settings.lock_on_start;
        let mut app = Self {
            paths, data, net, web, hub, upstream, api, udp_lane, plugins, clip, events_tx: tx, events_rx: rx,
            page: Page::Home, p, started: Instant::now(), mem: platform::mem_info(), last_mem: Instant::now(),
            allow_pairing: false, connect_addr: String::new(), connect_code: String::new(), connect_msg: None,
            pending_files: initial_pending, screen_tex: None, screen_info: None, screen_error: None,
            remote_tex: None, remote_info: None, remote_frames: 0, screen_share, screen_h264, screen_hw, screen_h265, screen_enc, audio_share, audio_share_mic, mount_auto, audio_gain, audio_sent, audio_recv_packets: 0, audio_player: None, audio_peers_heard: Vec::new(), audio_share_err: None, video_dec: None, video_dec_h265: None, remote_codec: "",
            term_input: String::new(), term_log: Vec::new(), term_running: false, drop_input: String::new(),
            palette_open: false, settings_section: 0, files_tab: 0, conn_section: 0, camera_tab: 0, palette_query: String::new(), palette_focus: false,
            locked, lock_input: String::new(), lock_error: None, lock_focus: locked, lock_fails: 0, lock_wait_until: None, last_activity: Instant::now(), lock_cur: String::new(), lock_new: String::new(), lock_new2: String::new(), lock_msg: None,
            explore_query: String::new(), explore_status: "all".into(), toast: None, show_licenses: false,
            home_edit: false, term_remote: false, term_ssh: false, term_pending_remote: None, flick_anim: None,
            remote_control: false, remote_text: String::new(), remote_move_at: None, remote_drag: None, ssh_status: None, ssh_msg: None, peer_pointers: std::collections::HashMap::new(), pointer_handoff, handoff_target,
            adb_devices: Vec::new(), adb_msg: None, adb_path, phone_addr: String::new(), phone_notif_seen: std::collections::HashSet::new(), deck_drop: String::new(), deck_clip: String::new(), plugin_store: Vec::new(), plugin_store_msg: None, phone_apps: Vec::new(), phone_apps_msg: None, phone_url: String::new(), phone_reboot_confirm: false, phone_uninstall_confirm: None, phone_png: None, rezume_browser_url: None, kb_mods: 0, kb_text: String::new(),
            phone_pair_addr: String::new(), phone_pair_code: String::new(), phone_type_text: String::new(), clip_query: String::new(), notif_unread_only: false, drop_query: String::new(), drive_trash_confirm: false, notif_query: String::new(), notif_source: String::new(), web_client_name: String::new(), smb_share_name: crate::services::smb::DEFAULT_SHARE.to_string(), target_peer: None, update_check: None, update_running: false, update_auto_done: false, auto_install_update: false, update_download: None, update_downloading: false, confirm_install_update: false,
            adb_selected: None, adb_info: Vec::new(), phone_tex: None, phone_tex_info: None,
            activity_filter: "all".into(), activity_query: String::new(), activity_clear_confirm: false,
            mesh_power_msg: None, mesh_power_pending: None, mesh_power_arm: None,
            media_path: "/sdcard/DCIM/Camera/".into(), media_files: Vec::new(), media_msg: None, media_preview: None, papps_list: Vec::new(), papps_query: String::new(), papps_msg: None, papps_confirm_uninstall: None, apps_list: Vec::new(), apps_query: String::new(), apps_scanned: false, mount_phone_folder: "/sdcard/DCIM/Camera/".into(), mount_dir: String::new(), mount_letter: "X".into(), mount_msg: None, mount_mapped: None, mount_loaded: false, msg_number: String::new(), msg_text: String::new(), msg_msgs: Vec::new(), msg_thread: None, msg_msg: None, plugin_script_confirm: None, gamepad_forward: false, pad_seen: None, pad_prev_buttons: 0, pad_pos: (0.5, 0.5), pad_last: None, pad_wheel_last: None, smb_shares: Vec::new(), smb_msg: None, smb_remove_confirm: None, smb_shares_loaded: false, audio_msg: None, calls_log: Vec::new(), calls_msg: None, camera_list: Vec::new(), camera_loaded: false, camera_msg: None, kvm_elevated: None, kvm_msg: None, unlock_pin: String::new(), unlock_msg: None, aov_info: Vec::new(), aov_msg: None, aov_loaded: false, aov_bright: "128".into(), aov_rotate: None,
            pf_phone_path: "/sdcard/".into(), pf_phone_files: Vec::new(), pf_phone_msg: None, pf_phone_confirm: None, pf_phone_rename: None, pf_phone_new: String::new(), pf_local_path: String::new(), pf_local_entries: Vec::new(), pf_local_msg: None, pf_local_confirm: None, pf_local_rename: None, pf_local_new: String::new(),
            phone_path: "/sdcard/".into(), phone_files: Vec::new(), phone_files_msg: None, phone_confirm_delete: None, phone_new_folder: String::new(), phone_rename: None,
            phone_live, phone_live_serial, phone_frames: 0, phone_stream: None, phone_stream_tex: None, phone_stream_info: None, phone_stream_frames: 0, phone_stream_msg: None, scrcpy: None, scrcpy_tex: None, scrcpy_info: None, scrcpy_frames: 0, scrcpy_msg: None, scrcpy_app: String::new(),
            last_ip: platform::local_ip(), tray, tray_key: String::new(), tray_connected: false, icon_tex, nav_icons, opts: Options { hidden: opts.hidden, ..opts },
            frames: 0, screenshot_taken: false, quitting: false,
        };
        app.data.settings.device_name = app.data.settings.device_name.trim().to_string();
        app.sync_web_tokens();
        if let Some(page) = app.opts.start_page {
            app.page = page;
        }
        if let Some(err) = app.net.bind_error() {
            app.data.push_activity("warn", err);
        }
        if let Some(err) = app.udp_lane.as_ref().and_then(|l| l.stats().error) {
            app.data.push_activity("warn", err);
        }
        app.save();
        if app.opts.hidden {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        app
    }

    /// Push the shared-sound volume/mute settings into the gain the playback thread reads.
    pub(crate) fn sync_audio_gain(&self) {
        let g = if self.data.settings.audio_muted { 0 } else { self.data.settings.audio_volume.min(100) as u32 };
        self.audio_gain.store(g, Ordering::Relaxed);
    }

    pub(crate) fn save(&self) {
        if let Err(e) = store::save(&self.paths, &self.data) {
            eprintln!("save failed: {e}");
        }
    }

    /// Persist the File Shelf queue (paths only; missing files are pruned on load).
    pub(crate) fn save_pending(&mut self) {
        self.data.pending_files = self.pending_files.iter().map(|p| p.to_string_lossy().to_string()).collect();
        self.save();
    }

    /// Push the current list of named browser tokens to the running Web server.
    pub(crate) fn sync_web_tokens(&self) {
        if let Some(w) = &self.web {
            let tokens: Vec<String> = self.data.settings.web_clients.iter().filter(|c| !c.token.is_empty()).map(|c| c.token.clone()).collect();
            w.set_valid_tokens(tokens);
            let ro: Vec<String> = self.data.settings.web_clients.iter().filter(|c| !c.token.is_empty() && c.read_only).map(|c| c.token.clone()).collect();
            w.set_read_only_tokens(ro);
        }
    }

    /// Snapshot pushed to the Local API once per second (status, peers, files, plugins, routes).
    pub(crate) fn build_api_snapshot(&self) -> crate::net::api::ApiSnapshot {
        let act: Vec<(String, String, i64)> = self.data.activity.iter().take(10).map(|x| (x.kind.clone(), x.display(&self.data.settings.language), x.ts)).collect();
        let primary = self.net.active().map(|x| x.id).unwrap_or_default();
        let peers: Vec<ApiPeer> = self.net.actives().into_iter().map(|x| ApiPeer { id: x.id.clone(), name: x.name, address: x.address, primary: x.id == primary }).collect();
        let peer_name = self.net.active().map(|a| a.name).unwrap_or_default();
        let done = self.data.transfers.iter().filter(|t| t.status == "done").count();
        let rdir = self.paths.received_dir(&self.data);
        let mut rfiles: Vec<(String, u64)> = std::fs::read_dir(&rdir).ok().map(|rd| rd.filter_map(|e| e.ok()).filter_map(|e| {
            let md = e.metadata().ok()?;
            if md.is_file() { Some((e.file_name().to_string_lossy().to_string(), md.len())) } else { None }
        }).collect()).unwrap_or_default();
        rfiles.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        rfiles.truncate(100);
        let plugins: Vec<crate::net::api::ApiPlugin> = self.plugins.iter().map(|m| crate::net::api::ApiPlugin {
            name: m.name.clone(),
            version: m.version.clone(),
            enabled: m.enabled,
            actions: m.actions.iter().map(|a| (crate::services::plugins::action_label(a), a.kind.clone())).collect(),
        }).collect();
        let routes = [
            self.data.settings.route_files.clone(),
            self.data.settings.route_terminal.clone(),
            self.data.settings.route_input.clone(),
            self.data.settings.route_drive.clone(),
        ];
        let resolved: Vec<String> = ["files", "terminal", "input", "drive"].iter().map(|ch| self.route_peer(ch).map(|a| a.name).unwrap_or_default()).collect();
        crate::net::api::ApiSnapshot {
            name: self.data.settings.device_name.clone(),
            peer: peer_name,
            peers,
            clipboard: self.data.clipboard.len(),
            transfers_done: done,
            activity: act,
            received_files: rfiles,
            language: self.data.settings.language.clone(),
            encrypt: self.data.settings.clipboard_encrypt,
            plugins,
            routes,
            resolved_routes: [resolved.first().cloned().unwrap_or_default(), resolved.get(1).cloned().unwrap_or_default(), resolved.get(2).cloned().unwrap_or_default(), resolved.get(3).cloned().unwrap_or_default()],
            lane_enabled: self.udp_lane.as_ref().map(|l| l.stats().enabled).unwrap_or(false),
            lane_port: self.udp_lane.as_ref().map(|l| l.port()).unwrap_or(self.data.settings.udp_lane_port),
            lane_received: self.udp_lane.as_ref().map(|l| l.stats().received).unwrap_or(0),
            lane_rejected: self.udp_lane.as_ref().map(|l| l.stats().rejected).unwrap_or(0),
            pairing_code: self.net.pairing_code().unwrap_or_default(),
        }
    }

    /// Raw per-channel route setting (empty = automatic).
    pub(crate) fn route_setting(&self, channel: &str) -> &str {
        match channel {
            "files" => &self.data.settings.route_files,
            "terminal" => &self.data.settings.route_terminal,
            "input" => &self.data.settings.route_input,
            "drive" => &self.data.settings.route_drive,
            _ => "",
        }
    }

    pub(crate) fn set_route_setting(&mut self, channel: &str, peer_id: &str) {
        let v = peer_id.to_string();
        match channel {
            "files" => self.data.settings.route_files = v,
            "terminal" => self.data.settings.route_terminal = v,
            "input" => self.data.settings.route_input = v,
            "drive" => self.data.settings.route_drive = v,
            _ => {}
        }
    }

    /// Resolve the peer for a channel: channel route -> global target -> primary link.
    pub(crate) fn route_peer(&self, channel: &str) -> Option<crate::net::ActivePeer> {
        let actives = self.net.actives();
        crate::net::resolve_route(&actives, self.route_setting(channel), self.target_peer.as_deref()).cloned()
    }

    /// UDP address (`ip:lane_port`) of the routed input computer, for the tdv2 UDP lane.
    /// Translate an in-page label key into the current UI language.
    pub(crate) fn t(&self, key: &str) -> &'static str {
        crate::services::i18n_ui::tr(&self.data.settings.language, key)
    }

    /// Translate `key` and fill its `{}` placeholders in order.
    pub(crate) fn tf(&self, key: &str, args: &[&str]) -> String {
        crate::services::i18n_ui::trf(&self.data.settings.language, key, args)
    }

    pub(crate) fn lane_dest(&self) -> Option<String> {
        let t = self.route_peer("input")?;
        let ip = t.address.rsplit_once(':').map(|(h, _)| h.to_string()).unwrap_or_else(|| t.address.clone());
        if ip.is_empty() {
            return None;
        }
        let port = self.udp_lane.as_ref().map(|l| l.port()).unwrap_or(self.data.settings.udp_lane_port);
        Some(format!("{ip}:{port}"))
    }

    pub(crate) fn target_peer(&self) -> Option<crate::net::ActivePeer> {
        let actives = self.net.actives();
        if let Some(t) = &self.target_peer {
            if let Some(a) = actives.iter().find(|a| &a.id == t) { return Some(a.clone()); }
        }
        actives.first().cloned()
    }

    /// Run an update check on a background thread and report back as AppEvent::UpdateChecked.
    pub(crate) fn start_update_check(&mut self) {
        if self.update_running { return; }
        let url = self.data.settings.update_url.trim().to_string();
        if url.is_empty() { self.toast("Enter an update URL first"); return; }
        self.update_running = true;
        self.update_check = None;
        let tx = self.events_tx.clone();
        let ctx = self.events_ctx();
        let pubkey = self.data.settings.update_pubkey.trim().to_string();
        std::thread::spawn(move || {
            let res = updater::check_with_key(VERSION, &url, if pubkey.is_empty() { None } else { Some(pubkey.as_str()) });
            let _ = tx.send(AppEvent::UpdateChecked(res));
            ctx.request_repaint();
        });
    }

    /// Download an update payload into <profile>/updates/<version>/ and verify its SHA-256.
    pub(crate) fn start_update_download(&mut self, url: String, sha256: String, version: String) {
        if self.update_downloading { return; }
        if url.trim().is_empty() { self.toast("The manifest has no download URL"); return; }
        let name = url.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or("").trim().to_string();
        let name = if name.is_empty() || name == "http:" || name == "file:" { "update.bin".to_string() } else { name };
        let dest = self.paths.dir.join("updates").join(if version.trim().is_empty() { "latest".to_string() } else { version.trim().to_string() }).join(name);
        self.update_downloading = true;
        self.update_download = None;
        let tx = self.events_tx.clone();
        let ctx = self.events_ctx();
        std::thread::spawn(move || {
            let res = updater::download_to(&url, &dest, &sha256);
            let _ = tx.send(AppEvent::UpdateDownloaded(res));
            ctx.request_repaint();
        });
    }

    /// Replace this executable with the downloaded (SHA-256 verified) update and restart.
    pub(crate) fn install_update(&mut self, ctx: &egui::Context) {
        let report = match &self.update_download {
            Some(Ok(r)) => r.clone(),
            _ => { self.toast("Download an update first"); return; }
        };
        if !report.verified {
            self.toast("Refusing to install an update that was not SHA-256 verified");
            return;
        }
        let downloaded = std::path::PathBuf::from(&report.path);
        let work_dir = downloaded.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| self.paths.dir.clone());
        let new_exe = match updater::prepare_install_payload(&downloaded, &work_dir) {
            Ok(p) => p,
            Err(e) => { self.toast(e); return; }
        };
        let current = match std::env::current_exe() {
            Ok(p) => p,
            Err(e) => { self.toast(format!("Could not locate this executable: {e}")); return; }
        };
        if !current.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("twindesk-native.exe")).unwrap_or(false) {
            self.toast("Auto-install only replaces twindesk-native.exe");
            return;
        }
        let script = match updater::write_install_script(std::process::id(), &current, &new_exe, true) {
            Ok(p) => p,
            Err(e) => { self.toast(e); return; }
        };
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let _ = std::process::Command::new("cmd").arg("/C").arg(&script).creation_flags(CREATE_NO_WINDOW).spawn();
        }
        #[cfg(not(windows))]
        let _ = &script;
        self.data.push_activity_key("updates", "ui.act.installing_update", &[&report.path]);
        self.save();
        self.quitting = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    pub(crate) fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    /// Deliver a native OS toast for an event (when enabled).
    /// True while quiet hours are enabled and the local time is inside the window.
    pub(crate) fn quiet_now(&self) -> bool {
        self.data.settings.quiet_hours_enabled
            && crate::services::notify::in_quiet_hours(crate::services::notify::local_minutes(), self.data.settings.quiet_start, self.data.settings.quiet_end)
    }

    pub(crate) fn notify_os(&self, title: &str, body: &str) {
        // Quiet hours: events still land in the inbox, but OS toasts and mesh sharing pause.
        if self.quiet_now() {
            return;
        }
        if self.data.settings.os_toasts && self.data.settings.notifications_enabled {
            platform::show_toast(title, body);
        }
        // One notification pool across the mesh: share the event with connected computers.
        if self.data.settings.notify_mesh && self.data.settings.notifications_enabled && self.connected() {
            self.net.send_notify(title, body, "info");
        }
    }

    pub(crate) fn connected(&self) -> bool {
        self.net.active().is_some()
    }

    pub(crate) fn has_tray(&self) -> bool {
        self.tray.is_some()
    }

    pub(crate) fn set_page(&mut self, page: Page) {
        self.page = page;
    }

    pub(crate) fn toggle_theme(&mut self) {
        self.data.settings.theme = if self.data.settings.theme == "light" { "dark".into() } else { "light".into() };
        self.refresh_theme();
        self.save();
    }

    pub(crate) fn refresh_theme(&mut self) {
        self.p = Palette::new(self.data.settings.theme != "light", &self.data.settings.accent);
        theme::apply_style(&self.events_ctx(), &self.p, self.data.settings.large_targets);
    }

    fn events_ctx(&self) -> egui::Context {
        // The egui context is also held by the clipboard poller's callback; clone from the active frame is not available here,
        // so we store it lazily in `ui()`. This helper is replaced by `ctx_for_theme` below when needed.
        CTX.with(|c| c.borrow().clone().expect("egui context not set"))
    }

    pub(crate) fn copy_text(&mut self, text: &str, record: bool) {
        if let Err(e) = self.clip.set_text(text) {
            self.toast(format!("Clipboard error: {e}"));
            return;
        }
        if record {
            self.data.add_clip(text, "This PC", 50);
            self.save();
        }
    }

    pub(crate) fn allow_pairing_on(&mut self) {
        let code = crate::net::random_pairing_code();
        self.net.set_pairing(Some(code));
        self.allow_pairing = true;
        self.data.push_activity_key("connection", "ui.act.pairing_on", &[]);
        self.save();
    }

    pub(crate) fn allow_pairing_off(&mut self) {
        self.net.set_pairing(None);
        self.allow_pairing = false;
    }

    pub(crate) fn copy_address(&mut self) {
        let addr = format!("{}:{}", self.last_ip, self.net.own_port());
        self.copy_text(&addr, false);
        self.toast(format!("Address copied: {addr}"));
    }

    pub(crate) fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_focus = true;
        self.palette_query.clear();
    }

    fn process_events(&mut self) {
        while let Ok(ev) = self.events_rx.try_recv() {
            match ev {
                AppEvent::ClipboardLocal(text) => {
                    let limit = 50usize;
                    // Exclusion rules: skip copies made in password managers / listed apps.
                    let excluded: Vec<String> = self.data.settings.clipboard_excluded.split(',').map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
                    let fg = platform::foreground_process_name().unwrap_or_default();
                    if !fg.is_empty() && excluded.iter().any(|x| x == &fg) {
                        self.data.push_activity_key("clipboard", "ui.act.skip_excluded", &[&fg]);
                        self.save();
                        continue;
                    }
                    let max_bytes = (self.data.settings.clipboard_max_kb.max(16) as usize) * 1024;
                    if text.len() > max_bytes {
                        self.data.push_activity_key("clipboard", "ui.act.skip_text", &[&fmt_bytes(text.len() as u64), &self.data.settings.clipboard_max_kb.to_string()]);
                        self.save();
                        continue;
                    }
                    if self.data.add_clip(&text, "This PC", limit).is_some() {
                        if self.data.settings.clipboard_sync && self.connected() {
                            self.net.send_clip(&text);
                        }
                        if self.data.settings.clipboard_sync {
                            if let Some(u) = &self.upstream { u.send_clip(&text); }
                        }
                        // ReZume auto-offer: copied http(s) links and existing files are offered automatically when enabled.
                        if self.data.settings.rezume_enabled && self.data.settings.rezume_auto && self.connected() {
                            if let Some((kind, value, title)) = crate::services::rezume::auto_offer_target(&text) {
                                if self.net.send_rezume(kind, &value, &title) {
                                    let note = if kind == "link" { "ReZume auto-offered a copied link".to_string() } else { format!("ReZume auto-offered copied file: {title}") };
                                    self.data.push_activity("rezume", note);
                                }
                            }
                        }
                        self.save();
                    }
                }
                AppEvent::ClipboardLocalImage(img) => {
                    if img.png.len() > crate::services::clipboard::MAX_IMAGE_BYTES {
                        self.data.push_activity_key("clipboard", "ui.act.skip_image", &[&fmt_bytes(img.png.len() as u64)]);
                        self.save();
                        continue;
                    }
                    let png_hex = if img.png.len() <= 2 * 1024 * 1024 { Some(crate::net::hex_encode(&img.png)) } else { None };
                    self.data.add_clip_image(img.width, img.height, "This PC", 50, png_hex);
                    if self.data.settings.clipboard_sync && self.connected() {
                        self.net.send_clip_image(img.width, img.height, &img.png);
                    }
                    self.data.push_activity_key("clipboard", "ui.act.copied_image", &[&img.width.to_string(), &img.height.to_string()]);
                    self.save();
                }
                AppEvent::HubPaired { token, device } => {
                    self.data.settings.phone_hub_token = token;
                    if let Some(h) = &self.hub {
                        h.set_token(&self.data.settings.phone_hub_token);
                    }
                    self.save();
                    self.data.push_activity_key("phone", "ui.act.hub_paired", &[&device]);
                    self.toast(self.tf("ui.act.hub_paired", &[&device]));
                }
                AppEvent::HubConnected { device } => {
                    self.data.push_activity_key("phone", "ui.act.hub_connected", &[&device]);
                    self.toast(self.tf("ui.act.hub_connected", &[&device]));
                    self.save();
                }
                AppEvent::HubDisconnected => {
                    self.toast(self.tf("ui.toast.hub_disconnected", &[]));
                }
                AppEvent::HubNotif { app, title, text } => {
                    let dev = self.hub.as_ref().map(|h| h.status().device).unwrap_or_default();
                    let source = if dev.is_empty() { app.clone() } else { format!("{} · {}", dev, app) };
                    let head = if title.trim().is_empty() { app.clone() } else { title.clone() };
                    self.data.notify_from("info", head.clone(), text.clone(), &source);
                    if self.data.settings.notifications_enabled && self.data.settings.os_toasts && !self.quiet_now() {
                        crate::platform::show_toast(&head, &text);
                    }
                    self.data.push_activity_key("phone", "ui.act.hub_notif", &[&app, &head]);
                    self.save();
                }
                AppEvent::HubSmsResult { id: _id, to, ok, error } => {
                    if ok {
                        self.data.push_activity_key("phone", "ui.act.hub_sms_sent", &[&to]);
                        self.toast(self.tf("ui.act.hub_sms_sent", &[&to]));
                    } else {
                        self.toast(format!("SMS to {to} failed: {error}"));
                    }
                    self.save();
                }
                AppEvent::WebPaired { token } => {
                    let n = self.data.settings.web_clients.len() + 1;
                    let name = self.tf("ui.web.browser_default_name", &[&n.to_string()]);
                    self.data.settings.web_clients.push(crate::model::WebClient { name: name.clone(), token, created_at: now_ms(), read_only: false });
                    self.sync_web_tokens();
                    self.save();
                    self.data.push_activity_key("web", "ui.act.browser_paired", &[&name]);
                    self.toast(self.tf("ui.toast.web_browser_added", &[&name]));
                }
                AppEvent::WebClipImage(png) => {
                    if png.len() > crate::services::clipboard::MAX_IMAGE_BYTES {
                        self.toast(format!("Image from TwinDesk Web is too large ({} over the 10 MB limit)", fmt_bytes(png.len() as u64)));
                    } else if let Ok(dec) = image::load_from_memory(&png) {
                        let rgba = dec.to_rgba8();
                        let (w, h) = rgba.dimensions();
                        match self.clip.set_image(w as usize, h as usize, rgba.as_raw()) {
                            Ok(_) => {
                                let png_hex = if png.len() <= 2 * 1024 * 1024 { Some(crate::net::hex_encode(&png)) } else { None };
                                self.data.add_clip_image(w as usize, h as usize, "TwinDesk Web", 50, png_hex);
                                if self.data.settings.clipboard_sync && self.connected() {
                                    self.net.send_clip_image(w as usize, h as usize, &png);
                                }
                                self.data.push_activity_key("clipboard", "ui.act.copied_image_web", &[&w.to_string(), &h.to_string()]);
                                self.save();
                                self.toast("Image from TwinDesk Web put on the clipboard".to_string());
                            }
                            Err(e) => self.toast(format!("Clipboard image failed: {e}")),
                        }
                    } else {
                        self.toast("Image from TwinDesk Web could not be decoded".to_string());
                    }
                }
                AppEvent::WebClip(text) => {
                    self.copy_text(&text, true);
                    if self.data.settings.clipboard_sync && self.connected() {
                        self.net.send_clip(&text);
                    }
                    self.data.push_activity_key("clipboard", "ui.act.clip_web", &[]);
                    self.save();
                    self.toast("Clipboard set from TwinDesk Web");
                }
                AppEvent::ScrcpyFrame { width, height, rgba } => {
                    let img = egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
                    let ctx = self.events_ctx();
                    self.scrcpy_tex = Some(ctx.load_texture("scrcpy-stream", img, egui::TextureOptions::LINEAR));
                    self.scrcpy_info = Some((width as u32, height as u32, now_ms()));
                    self.scrcpy_frames = self.scrcpy_frames.wrapping_add(1);
                    if self.scrcpy_frames == 1 {
                        self.data.push_activity_key("phone", "ui.act.scrcpy_running", &[&width.to_string(), &height.to_string()]);
                        self.save();
                    }
                }
                AppEvent::ScrcpyEnded { error } => {
                    self.scrcpy = None;
                    self.scrcpy_msg = Some(match &error {
                        Some(e) => (false, e.clone()),
                        None => (true, "scrcpy stream stopped".to_string()),
                    });
                    if error.is_some() {
                        self.scrcpy_tex = None;
                    }
                    self.scrcpy_frames = 0;
                }
                AppEvent::PhoneStreamFrame { width, height, rgba } => {
                    let img = egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
                    let ctx = self.events_ctx();
                    self.phone_stream_tex = Some(ctx.load_texture("phone-stream", img, egui::TextureOptions::LINEAR));
                    self.phone_stream_info = Some((width as u32, height as u32, now_ms()));
                    self.phone_stream_frames = self.phone_stream_frames.wrapping_add(1);
                    if self.phone_stream_frames == 1 {
                        self.data.push_activity_key("phone", "ui.act.phone_stream_running", &[&width.to_string(), &height.to_string()]);
                        self.save();
                    }
                }
                AppEvent::PhoneStreamEnded { error } => {
                    self.phone_stream = None;
                    self.phone_stream_msg = Some(match &error {
                        Some(e) => (false, e.clone()),
                        None => (true, "Phone stream stopped".to_string()),
                    });
                    if error.is_some() {
                        self.phone_stream_tex = None;
                    }
                    self.phone_stream_frames = 0;
                }
                AppEvent::PhoneFrame(png) => {
                    self.phone_png = Some(png.clone());
                    if let Ok(dec) = image::load_from_memory(&png) {
                        let rgba = dec.to_rgba8();
                        let (w, h) = rgba.dimensions();
                        let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
                        let ctx = self.events_ctx();
                        self.phone_tex = Some(ctx.load_texture("phone-shot", img, egui::TextureOptions::LINEAR));
                        self.phone_tex_info = Some((w, h, now_ms()));
                        self.phone_frames = self.phone_frames.wrapping_add(1);
                    }
                }
                AppEvent::WebUpload { name, size } => {
                    let rdir = self.paths.received_dir(&self.data);
                    self.data.transfers.insert(0, TransferRecord { id: new_id("f"), name: name.clone(), direction: "in".into(), bytes: size, total: size, status: "done".into(), path: rdir.join(&name).to_string_lossy().to_string(), ts: now_ms(), error: String::new() });
                    self.data.transfers.truncate(50);
                    self.data.push_activity_key("files", "ui.act.uploaded_web", &[&name, &fmt_bytes(size)]);
                    self.save();
                    self.toast(format!("Uploaded {name} to Received"));
                }
                AppEvent::ApiConnect { addr, code } => {
                    self.connect_addr = addr.clone();
                    self.data.push_activity_key("connection", "ui.act.api_connect", &[&addr]);
                    self.save();
                    self.net.connect(&addr, code);
                }
                AppEvent::ApiPairing { on } => {
                    if on { self.allow_pairing_on(); } else { self.allow_pairing_off(); }
                }
                AppEvent::ApiSendFiles { paths, flick } => {
                    let mut added = 0usize;
                    let mut folders = 0usize;
                    let mut existing: Vec<PathBuf> = Vec::new();
                    for raw in &paths {
                        let pb = PathBuf::from(raw);
                        if !pb.exists() { continue; }
                        if flick && self.connected() {
                            if pb.is_dir() {
                                self.send_folder_to_peer(pb);
                                folders += 1;
                            } else {
                                existing.push(pb);
                            }
                        } else if !self.pending_files.contains(&pb) {
                            self.pending_files.push(pb);
                            added += 1;
                        }
                    }
                    if folders > 0 {
                        self.data.push_activity_key("files", "ui.act.shell_folders", &[&folders.to_string()]);
                    }
                    let flicked = existing.len();
                    if !existing.is_empty() {
                        self.flick_files(existing);
                        self.data.push_activity_key("files", "ui.act.shell_flicked", &[&flicked.to_string()]);
                        self.toast(format!("Flicking {flicked} item(s) to the connected computer"));
                    }
                    if added > 0 {
                        self.save_pending();
                        self.data.push_activity_key("files", "ui.act.shell_queued", &[&added.to_string()]);
                        self.toast(format!("Added {added} item(s) to the File Shelf"));
                    } else if flicked == 0 && folders == 0 && paths.is_empty() {
                        self.toast("No files to send");
                    }
                }
                AppEvent::ApiNotify { kind, title, body } => {
                    if self.data.settings.notifications_enabled {
                        self.data.notify_from(if kind.is_empty() { "info" } else { &kind }, title.clone(), body.clone(), "Local API");
                        if self.data.settings.os_toasts && !self.quiet_now() {
                            platform::show_toast(&title, &body);
                        }
                        self.data.push_activity_key("api", "ui.act.notif_api", &[&title]);
                        self.save();
                    }
                }
                AppEvent::WebNotify { kind, title, body } => {
                    if self.data.settings.notifications_enabled {
                        self.data.notify_from(&kind, title.clone(), body.clone(), "TwinDesk Web");
                        if self.data.settings.os_toasts && !self.quiet_now() {
                            platform::show_toast(&title, &body);
                        }
                        self.data.push_activity_key("web", "ui.act.notif_web", &[&title]);
                        self.save();
                    }
                }
                AppEvent::BrowserUrl(res) => {
                    match res {
                        Some(u) => {
                            self.data.push_activity_key("rezume", "ui.act.rezume_captured", &[&u]);
                            self.rezume_browser_url = Some(u.clone());
                            self.toast("Browser tab captured — press Share on the ReZume page");
                        }
                        None => {
                            self.data.push_activity_key("rezume", "ui.act.rezume_capture_failed", &[]);
                            self.toast("No browser tab captured — keep a browser window in front during the 3-second countdown");
                        }
                    }
                    self.save();
                }
                AppEvent::PointerHanded { to } => {
                    let name = self.net.actives().into_iter().find(|a| a.id == to).map(|a| a.name).unwrap_or_else(|| to.clone());
                    self.data.push_activity_key("multi", "ui.act.pointer_handed", &[&name]);
                    self.toast(format!("Pointer handed to {name} — push against the edge there to come back"));
                    self.save();
                }
                AppEvent::WebInput { kind, x, y, value } => {
                    if let Some(t) = self.route_peer("input") {
                        if self.net.send_remote_input_to(&t.id, &kind, x, y, &value) {
                            self.data.push_activity_key("web", "ui.act.remote_input_web", &[&kind, &t.name]);
                            self.save();
                        }
                    } else {
                        self.data.push_activity_key("web", "ui.act.remote_input_web_ignored", &[&kind]);
                        self.save();
                        self.toast("No computer connected for remote input");
                    }
                }
                AppEvent::LaneInput { kind, x, y, value } => {
                    if let Some(t) = self.route_peer("input") {
                        if self.net.send_remote_input_to(&t.id, &kind, x, y, &value) {
                            self.data.push_activity_key("input", "ui.act.remote_input_lane", &[&kind, &t.name]);
                            self.save();
                        }
                    } else {
                        self.data.push_activity_key("input", "ui.act.remote_input_lane_ignored", &[&kind]);
                        self.save();
                        self.toast("No computer connected for remote input");
                    }
                }
                AppEvent::UpdateChecked(res) => {
                    self.update_running = false;
                    let mut auto_download: Option<(String, String, String)> = None;
                    match &res {
                        Ok(c) => {
                            self.data.push_activity("updates", updater::summary(c));
                            if c.newer && self.data.settings.notifications_enabled {
                                self.data.notify("info", "Update available", format!("TwinDesk Native {} is available (current {})", c.latest, c.current));
                                self.notify_os("Update available", &format!("TwinDesk Native {} is available", c.latest));
                            }
                            if c.newer && self.auto_install_update && self.data.settings.update_auto_check && c.signature_ok != Some(false) && !c.url.trim().is_empty() {
                                auto_download = Some((c.url.clone(), c.sha256.clone(), c.latest.clone()));
                            } else if !c.newer {
                                self.auto_install_update = false;
                            }
                            self.save();
                        }
                        Err(e) => {
                            self.auto_install_update = false;
                            self.data.push_activity_key("updates", "ui.act.update_check_failed", &[&e.to_string()]);
                        }
                    }
                    self.update_check = Some(res);
                    if let Some((url, sha, ver)) = auto_download {
                        self.start_update_download(url, sha, ver);
                    }
                }
                AppEvent::UpdateDownloaded(res) => {
                    self.update_downloading = false;
                    match &res {
                        Ok(r) => {
                            if r.verified { self.data.push_activity_key("updates", "ui.act.update_downloaded_verified", &[&r.path, &r.bytes.to_string()]); } else { self.data.push_activity_key("updates", "ui.act.update_downloaded_unverified", &[&r.path, &r.bytes.to_string()]); }
                            self.toast(if r.verified { "Update downloaded and SHA-256 verified" } else { "Update downloaded (no SHA-256 in manifest — unverified)" });
                        }
                        Err(e) => {
                            self.data.push_activity_key("updates", "ui.act.update_download_failed", &[&e.to_string()]);
                            self.toast(format!("Update download failed: {e}"));
                        }
                    }
                    let auto_install = self.auto_install_update
                        && self.data.settings.update_auto_check
                        && matches!(&self.update_download, Some(Ok(r)) if r.verified);
                    self.update_download = Some(res);
                    self.save();
                    if auto_install {
                        // Automatic update: swap the executable and restart without user action.
                        if let Some(ctx) = CTX.with(|c| c.borrow().clone()) {
                            self.install_update(&ctx);
                        }
                    }
                }
                AppEvent::WebDrop(text) => {
                    let peer = self.net.active().map(|a| a.name);
                    let mut incoming_from_web = false;
                    if let Some(p) = peer {
                        if self.net.send_drop(&text) {
                            self.data.drop_messages.push(DropMessage { id: new_id("d"), text: text.clone(), ts: now_ms(), outgoing: true, peer: p.clone() });
                            self.data.push_activity_key("drop", "ui.act.drop_sent_web", &[&p]);
                        } else {
                            incoming_from_web = true;
                        }
                    } else {
                        incoming_from_web = true;
                    }
                    if incoming_from_web {
                        self.data.drop_messages.push(DropMessage { id: new_id("d"), text: text.clone(), ts: now_ms(), outgoing: false, peer: "Web".into() });
                        self.data.push_activity_key("drop", "ui.act.drop_recv_web", &[]);
                        if self.data.settings.notifications_enabled {
                            self.data.notify("info", "Drop from Web/API", text.chars().take(120).collect::<String>());
                        }
                    }
                    self.data.drop_messages.truncate(200);
                    self.save();
                    self.toast("Drop from TwinDesk Web / Local API");
                }
                AppEvent::TerminalDone { command, output, code, remote, ssh } => {
                    self.term_running = false;
                    self.term_log.push(TermLine { command, output, code, ts: now_ms(), remote, ssh });
                    if self.term_log.len() > 30 {
                        self.term_log.remove(0);
                    }
                }
                AppEvent::UpstreamPairCode { code, device } => {
                    if !code.is_empty() {
                        self.toast(format!("TwinDesk for Android pairing code ({device}): {code}"));
                        self.data.push_activity("phone", format!("Android pairing code for {device}: {code}"));
                        self.save();
                    }
                }
                AppEvent::UpstreamConnected { device, os } => {
                    self.connect_msg = Some((true, format!("TwinDesk for Android ({os}) connected: {device}")));
                    self.data.push_activity("phone", format!("TwinDesk for Android connected: {device}"));
                    self.data.notify("good", "Android connected", format!("{device} is now connected"));
                    self.notify_os("Android connected", &format!("{device} is now connected"));
                    self.save();
                }
                AppEvent::UpstreamDisconnected { device } => {
                    self.data.push_activity("phone", format!("TwinDesk for Android disconnected: {device}"));
                    self.save();
                }
                AppEvent::UpstreamClipRequest => {
                    if let Some(item) = self.data.clipboard.iter().find(|c| c.kind == "text") {
                        if let Some(u) = &self.upstream { u.send_clip(&item.text); }
                    }
                }
                AppEvent::UpstreamDropHi => {
                    if let Some(u) = &self.upstream {
                        u.send_drop_items(&u.drop_items(&self.data.drop_messages));
                    }
                }
                AppEvent::UpstreamPhoneInfo { model, maker, battery } => {
                    let label = if maker.is_empty() { model.clone() } else { format!("{maker} {model}") };
                    self.data.push_activity("phone", format!("Android device: {label} (battery {battery}%)"));
                    self.save();
                }
                AppEvent::Net(ev) => self.handle_net_event(ev),
            }
        }
    }

    fn handle_net_event(&mut self, ev: NetEvent) {
        match ev {
            NetEvent::PeerFound => {}
            NetEvent::Connected { peer_id, name, address } => {
                self.connect_msg = Some((true, self.tf("ui.st.connected", &[&name, &address])));
                self.data.push_activity_key("connection", "ui.act.connected", &[&name, &address]);
                if self.data.settings.notifications_enabled {
                    self.data.notify("good", "Connected", format!("{name} is now connected at {address}"));
                    self.notify_os("Connected", &format!("{name} is now connected at {address}"));
                }
                let _ = peer_id;
                self.data.peers = self.net.paired();
                // Optional Drive auto-sync on connect.
                if self.data.settings.drive_auto && !self.data.settings.drive_dir.trim().is_empty() {
                    let dir = std::path::PathBuf::from(&self.data.settings.drive_dir);
                    if dir.is_dir() {
                        self.net.set_drive_dir(dir);
                        let target = self.route_peer("drive").map(|a| a.id);
                        match self.net.start_drive_sync_to(target) {
                            Ok(_) => self.data.push_activity_key("files", "ui.act.drive_autosync_started", &[]),
                            Err(e) => self.data.push_activity_key("warn", "ui.act.drive_autosync_failed", &[&e.to_string()]),
                        }
                    }
                }
                self.save();
            }
            NetEvent::MeshPowerRes { id, ok, message } => {
                if self.mesh_power_pending.as_deref() == Some(id.as_str()) {
                    self.mesh_power_pending = None;
                }
                let who = self.net.actives().iter().map(|a| a.name.clone()).collect::<Vec<_>>().join(", ");
                let text = if ok { format!("Mesh manager action done: {message}") } else { format!("Mesh manager action refused: {message}") };
                self.mesh_power_msg = Some((ok, text.clone()));
                self.data.push_activity("multi", format!("{text}{}", if who.is_empty() { String::new() } else { format!(" ({who})") }));
                self.save();
                self.toast(text);
            }
            NetEvent::Disconnected { peer_id: _, reason } => {
                self.data.push_activity_key("connection", "ui.act.disconnected", &[&reason]);
                if self.data.settings.notifications_enabled {
                    self.data.notify("warn", "Disconnected", reason.clone());
                    self.notify_os("Disconnected", &reason);
                }
                self.connect_msg = Some((false, self.tf("ui.st.disconnected", &[&reason])));
                self.save();
            }
            NetEvent::Paired(peer) => {
                self.data.peers = self.net.paired();
                self.data.push_activity_key("connection", "ui.act.paired", &[&peer.name, &peer.endpoint()]);
                self.save();
            }
            NetEvent::PairingResult { ok, message } => {
                self.connect_msg = Some((ok, message.clone()));
                if ok {
                    self.connect_code.clear();
                    self.allow_pairing_off();
                }
                self.data.push_activity("connection", message);
                self.save();
            }
            NetEvent::ClipReceived { from, text } => {
                if self.data.settings.clipboard_sync {
                    self.data.add_clip(&text, &from, 50);
                    if self.data.settings.clipboard_auto_apply {
                        let _ = self.clip.set_text(&text);
                    }
                    self.data.push_activity_key("clipboard", "ui.act.clip_received", &[&from]);
                    self.save();
                }
            }
            NetEvent::DriveTrashed { path } => {
                self.data.push_activity_key("files", "ui.act.drive_trashed", &[&path]);
                self.save();
            }
            NetEvent::DriveFileReceived { path, size, ok } => {
                if ok {
                    self.data.push_activity_key("files", "ui.act.drive_synced", &[&path, &fmt_bytes(size)]);
                    if self.data.settings.notifications_enabled {
                        self.data.notify("good", "Drive file synced", path.clone());
                    }
                    self.save();
                } else {
                    self.data.push_activity_key("warn", "ui.act.drive_incomplete", &[&path]);
                    self.save();
                }
            }
            NetEvent::PointerReceived { from, x, y } => {
                self.peer_pointers.insert(from, (x, y, Instant::now()));
                self.peer_pointers.retain(|_, (_, _, t)| t.elapsed() < Duration::from_secs(30));
            }
            NetEvent::NotifyReceived { from, kind, title, body } => {
                if self.data.settings.notifications_enabled {
                    self.data.notify_from(if kind.is_empty() { "info" } else { &kind }, title.clone(), body.clone(), &from);
                    if self.data.settings.os_toasts && !self.quiet_now() {
                        platform::show_toast(&format!("{} (from {})", title, from), &body);
                    }
                    self.data.push_activity_key("notifications", "ui.act.notif_shared", &[&from, &title]);
                    self.save();
                }
            }
            NetEvent::RezumeReceived { from, kind, value, title } => {
                if self.data.settings.rezume_enabled {
                    self.data.rezume_offer = Some(RezumeOffer { kind: kind.clone(), value: value.clone(), title: title.clone(), from: from.clone(), ts: now_ms() });
                    self.data.push_activity_key("rezume", "ui.act.rezume_offer", &[&from, &title]);
                    if self.data.settings.notifications_enabled {
                        self.data.notify("info", format!("ReZume from {from}"), title.clone());
                        self.notify_os(&format!("ReZume from {from}"), &title);
                    }
                    self.save();
                }
            }
            NetEvent::ScreenFrameReceived { width: _width, height: _height, png } => {
                if let Ok(dec) = image::load_from_memory(&png) {
                    let rgba = dec.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
                    let ctx = self.events_ctx();
                    self.remote_tex = Some(ctx.load_texture("remote-screen", img, egui::TextureOptions::LINEAR));
                    self.remote_info = Some((w, h, now_ms()));
                    self.remote_frames = self.remote_frames.wrapping_add(1);
                    self.remote_codec = "PNG";
                    if self.remote_frames == 1 {
                        self.data.push_activity_key("screen", "ui.act.screen_recv_preview", &[&w.to_string(), &h.to_string()]);
                        self.save();
                    }
                }
            }
            NetEvent::AudioFrameReceived { from, data } => {
                if self.data.settings.audio_receive {
                    if self.audio_player.is_none() {
                        match crate::services::audio_share::AudioPlayer::start() {
                            Ok(p) => {
                                self.audio_player = Some(p);
                                self.audio_share_err = None;
                            }
                            Err(e) => self.audio_share_err = Some(e),
                        }
                    }
                    if let Some(p) = &self.audio_player {
                        let peer_vol = self.data.settings.audio_peer_volumes.get(&from).copied().unwrap_or(100);
                        let gain = crate::services::audio_share::combined_gain(self.data.settings.audio_volume, self.data.settings.audio_muted, peer_vol);
                        p.play(data, gain);
                        self.audio_recv_packets = self.audio_recv_packets.wrapping_add(1);
                        if !from.is_empty() && !self.audio_peers_heard.iter().any(|n| n == &from) && self.audio_peers_heard.len() < 12 {
                            self.audio_peers_heard.push(from);
                        }
                    }
                }
            }
            NetEvent::VideoFrameReceived { width, height, key: _key, pts_ms: _pts_ms, data, codec } => {
                let is_hevc = codec.eq_ignore_ascii_case("h265") || codec.eq_ignore_ascii_case("hevc");
                let label = if is_hevc { "H.265" } else { "H.264" };
                let switched = self.remote_codec != label;
                let decoded = if is_hevc {
                    let need_new = switched || match &self.video_dec_h265 { Some(d) => d.width() != width || d.height() != height, None => true };
                    if need_new {
                        match crate::services::h265::H265Decoder::new(width, height) {
                            Ok(d) => self.video_dec_h265 = Some(d),
                            Err(e) => {
                                self.video_dec_h265 = None;
                                self.toast(format!("H.265 decoder: {e}"));
                            }
                        }
                    }
                    match self.video_dec_h265.as_mut() {
                        Some(dec) => dec.decode(&data),
                        None => Ok(None),
                    }
                } else {
                    let need_new = switched || match &self.video_dec { Some(d) => d.width() != width || d.height() != height, None => true };
                    if need_new {
                        match crate::services::video::H264Decoder::new(width, height, 10) {
                            Ok(d) => self.video_dec = Some(d),
                            Err(e) => {
                                self.video_dec = None;
                                self.toast(format!("H.264 decoder: {e}"));
                            }
                        }
                    }
                    match self.video_dec.as_mut() {
                        Some(dec) => dec.decode(&data),
                        None => Ok(None),
                    }
                };
                match decoded {
                    Ok(Some(frame)) => {
                        let img = egui::ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
                        let ctx = self.events_ctx();
                        self.remote_tex = Some(ctx.load_texture("remote-screen", img, egui::TextureOptions::LINEAR));
                        self.remote_info = Some((frame.width as u32, frame.height as u32, now_ms()));
                        self.remote_frames = self.remote_frames.wrapping_add(1);
                        self.remote_codec = label;
                        if self.remote_frames == 1 {
                            let key = if is_hevc { "ui.act.screen_recv_h265" } else { "ui.act.screen_recv_h264" };
                            self.data.push_activity_key("screen", key, &[&frame.width.to_string(), &frame.height.to_string()]);
                            self.save();
                        }
                    }
                    Ok(None) => {}
                    Err(e) => self.toast(format!("{label} decode: {e}")),
                }
            }
            NetEvent::ClipImageReceived { from, width, height, png } => {
                if self.data.settings.clipboard_sync {
                    let mut applied = false;
                    if self.data.settings.clipboard_auto_apply {
                        if let Ok(dec) = image::load_from_memory(&png) {
                            let rgba = dec.to_rgba8();
                            let (w, h) = rgba.dimensions();
                            if self.clip.set_image(w as usize, h as usize, rgba.as_raw()).is_ok() {
                                applied = true;
                            }
                        }
                    }
                    let png_hex = if png.len() <= 2 * 1024 * 1024 { Some(crate::net::hex_encode(&png)) } else { None };
                    self.data.add_clip_image(width, height, &from, 50, png_hex);
                    if applied { self.data.push_activity_key("clipboard", "ui.act.image_received_applied", &[&width.to_string(), &height.to_string(), &from]); } else { self.data.push_activity_key("clipboard", "ui.act.image_received", &[&width.to_string(), &height.to_string(), &from]); }
                    if self.data.settings.notifications_enabled {
                        self.data.notify("info", format!("Image clipboard from {from}"), format!("{width}×{height} picture"));
                    self.notify_os(&format!("Image clipboard from {from}"), &format!("{width}×{height} picture"));
                    }
                    self.save();
                }
            }
            NetEvent::TerminalResult { command, output, code, ok } => {
                self.term_running = false;
                self.term_pending_remote = None;
                let out = if ok { output } else { format!("{output}") };
                self.term_log.push(TermLine { command, output: out, code, ts: now_ms(), remote: true, ssh: false });
                if self.term_log.len() > 30 {
                    self.term_log.remove(0);
                }
                self.data.push_activity_key("terminal", "ui.act.remote_cmd_done", &[]);
                self.save();
            }
            NetEvent::DropReceived { from, text } => {
                self.data.drop_messages.push(DropMessage { id: new_id("d"), text: text.clone(), ts: now_ms(), outgoing: false, peer: from.clone() });
                self.data.drop_messages.truncate(200);
                self.data.push_activity_key("drop", "ui.act.drop_msg", &[&from]);
                if self.data.settings.notifications_enabled {
                    let snippet: String = text.chars().take(120).collect();
                    self.data.notify("info", format!("Drop from {from}"), snippet.clone());
                    self.notify_os(&format!("Drop from {from}"), &snippet);
                }
                self.save();
            }
            NetEvent::FileIncoming { id, name, size, path } => {
                if !self.data.transfers.iter().any(|t| t.id == id) {
                    self.data.transfers.insert(0, TransferRecord { id, name: name.clone(), direction: "in".into(), bytes: 0, total: size, status: "sending".into(), path: path.clone(), ts: now_ms(), error: String::new() });
                }
                self.data.push_activity_key("files", "ui.act.receiving_file", &[&name, &fmt_bytes(size)]);
                self.save();
            }
            NetEvent::FileProgress { id, received, total, outgoing: _ } => {
                if let Some(t) = self.data.transfers.iter_mut().find(|t| t.id == id) {
                    t.bytes = received;
                    t.total = total;
                    t.status = "sending".into();
                }
            }
            NetEvent::FileDone { id, name, path, outgoing, error } => {
                if let Some(t) = self.data.transfers.iter_mut().find(|t| t.id == id) {
                    if let Some(e) = &error {
                        t.error = e.clone();
                        t.status = if e == "Canceled" { "canceled".into() } else { "failed".into() };
                    } else {
                        t.status = "done".into();
                        t.bytes = t.total;
                        if !path.is_empty() {
                            t.path = path.clone();
                        }
                    }
                } else if let Some(e) = &error {
                    self.data.transfers.insert(0, TransferRecord { id, name: name.clone(), direction: if outgoing { "out".into() } else { "in".into() }, bytes: 0, total: 0, status: "failed".into(), path, ts: now_ms(), error: e.clone() });
                }
                self.data.transfers.truncate(50);
                if let Some(e) = &error {
                    if outgoing { self.data.push_activity_key("files", "ui.act.send_failed", &[&name, &e.to_string()]); } else { self.data.push_activity_key("files", "ui.act.receive_failed", &[&name, &e.to_string()]); }
                } else {
                    if outgoing { self.data.push_activity_key("files", "ui.act.file_sent", &[&name]); } else { self.data.push_activity_key("files", "ui.act.file_received", &[&name]); }
                    if self.data.settings.notifications_enabled {
                        let nbody = if outgoing { name.clone() } else { format!("{name} → {}", self.paths.received_dir(&self.data).display()) };
                        self.data.notify("good", if outgoing { "File sent" } else { "File received" }, nbody.clone());
                        self.notify_os(if outgoing { "File sent" } else { "File received" }, &nbody);
                    }
                    self.toast(format!("{} {name}", if outgoing { "Sent" } else { "Received" }));
                }
                self.save();
            }
            NetEvent::Error(e) => {
                self.data.push_activity("warn", e.clone());
                self.toast(e);
                self.save();
            }
        }
    }

    fn show_main(ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    /// Build the tray menu with Electron's `shared/traymenu.js` structure: a disabled status line,
    /// Connect To (nearby devices, Connect by Address…, Look Again), and — when connected — Cursor
    /// Sharing plus Mouse and Keyboard / Screen / Clipboard and Sound / Files / Connection submenus,
    /// then File Shelf, Open TwinDesk… and Quit TwinDesk.
    fn tray_menu(&self) -> tray_icon::menu::Menu {
        use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
        let menu = Menu::new();
        let s = &self.data.settings;
        let active = self.net.active();
        let connected = active.is_some();
        let sep = || PredefinedMenuItem::separator();
        let status = match &active {
            Some(a) => format!("Connected to {}", a.name),
            None => "Not connected".to_string(),
        };
        let _ = menu.append(&MenuItem::with_id("status", status.as_str(), false, None));
        if !connected {
            if self.allow_pairing {
                let label = match self.net.pairing_code() {
                    Some(c) => format!("Pairing mode is on · code {c}"),
                    None => "Pairing mode is on".to_string(),
                };
                let _ = menu.append(&MenuItem::with_id("pairing_status", label.as_str(), false, None));
            }
        }
        let connect_sub = || {
            let sub = Submenu::with_id("connect_to", "Connect To", true);
            let paired = self.net.paired();
            let nearby: Vec<_> = self.net.discovered().into_iter().filter(|d| !paired.iter().any(|p| p.id == d.id)).collect();
            if nearby.is_empty() {
                let _ = sub.append(&MenuItem::with_id("nearby_none", "Nobody nearby", false, None));
            }
            for d in &nearby {
                let id = format!("nearby|{}:{}", d.address, d.tcp_port);
                let label = format!("{} ({}{})", d.name, d.address, if d.pairing { " · pairing" } else { "" });
                let _ = sub.append(&MenuItem::with_id(id, label, true, None));
            }
            let _ = sub.append(&sep());
            let _ = sub.append(&MenuItem::with_id("connect_addr", "Connect by Address…", true, None));
            let _ = sub.append(&MenuItem::with_id("look_again", "Look Again", true, None));
            sub
        };
        if !connected {
            let _ = menu.append(&connect_sub());
            let _ = menu.append(&sep());
        } else {
            // Cursor Sharing (Electron's checkbox above the submenus)
            let _ = menu.append(&CheckMenuItem::with_id("t_cursor", "Cursor Sharing", true, s.pointer_handoff, None));
            let _ = menu.append(&sep());

            // Mouse and Keyboard
            let mk = Submenu::with_id("m_mouse", "Mouse and Keyboard", true);
            let _ = mk.append(&CheckMenuItem::with_id("t_remote_control", "Allow Remote Control", true, s.allow_remote_control, None));
            let _ = mk.append(&CheckMenuItem::with_id("t_remote_term", "Allow Remote Terminal", true, s.allow_remote_terminal, None));
            let _ = mk.append(&sep());
            let _ = mk.append(&CheckMenuItem::with_id("t_flick", "Flick Dropped Files Immediately", true, s.flick_auto_send, None));
            let _ = mk.append(&sep());
            let _ = mk.append(&MenuItem::with_id("go_cursor", "Open Cursor & Input", true, None));
            let _ = mk.append(&MenuItem::with_id("go_keyboard", "Open Keyboard", true, None));
            let _ = menu.append(&mk);

            // Screen
            let scr = Submenu::with_id("m_screen", "Screen", true);
            let _ = scr.append(&CheckMenuItem::with_id("t_screen", "Share Screen", true, s.screen_share, None));
            let _ = scr.append(&CheckMenuItem::with_id("t_h264", "H.264 Stream", true, s.screen_h264, None));
            let _ = scr.append(&sep());
            let _ = scr.append(&MenuItem::with_id("go_screen", "Open Screen", true, None));
            let _ = menu.append(&scr);

            // Clipboard and Sound
            let cs = Submenu::with_id("m_clip_sound", "Clipboard and Sound", true);
            let _ = cs.append(&CheckMenuItem::with_id("t_clip", "Share Clipboard", true, s.clipboard_sync, None));
            let _ = cs.append(&CheckMenuItem::with_id("t_sound", "Send Sound", true, s.audio_share, None));
            let _ = cs.append(&CheckMenuItem::with_id("t_recv_sound", "Receive Sound", true, s.audio_receive, None));
            let _ = cs.append(&sep());
            let _ = cs.append(&MenuItem::with_id("go_audio", "Open Audio", true, None));
            let _ = menu.append(&cs);

            // Files
            let files = Submenu::with_id("m_files", "Files", true);
            let _ = files.append(&MenuItem::with_id("go_files", "Open File Sharing", true, None));
            let _ = files.append(&MenuItem::with_id("open_received", "Open Received Folder", true, None));
            let _ = menu.append(&files);

            // Connection
            let conn = Submenu::with_id("m_connection", "Connection", true);
            let _ = conn.append(&MenuItem::with_id("t_disconnect", "Disconnect", true, None));
            let _ = conn.append(&sep());
            let _ = conn.append(&connect_sub());
            let _ = conn.append(&sep());
            let _ = conn.append(&CheckMenuItem::with_id("t_pairing", "Pairing Mode", true, self.allow_pairing, None));
            let _ = menu.append(&conn);
            let _ = menu.append(&sep());
        }
        let _ = menu.append(&MenuItem::with_id("file_shelf", "File Shelf", true, None));
        let _ = menu.append(&MenuItem::with_id("open", "Open TwinDesk…", true, None));
        let _ = menu.append(&MenuItem::with_id("quit", "Quit TwinDesk", true, None));
        menu
    }

    /// Keep the tray icon, tooltip and context menu in step with the app state; the menu is only
    /// rebuilt when something it shows changed (Electron's `trayKey`).
    fn sync_tray(&mut self) {
        let active = self.net.active();
        let connected = active.is_some();
        if connected != self.tray_connected {
            if let Some((rgba, w, h)) = tray_icon_rgba(connected) {
                if let Ok(icon) = tray_icon::Icon::from_rgba(rgba, w, h) {
                    if let Some(tray) = &self.tray {
                        let _ = tray.set_icon(Some(icon));
                    }
                    self.tray_connected = connected;
                }
            }
        }
        let name = active.as_ref().map(|a| a.name.clone()).unwrap_or_default();
        let tooltip = if connected { format!("TwinDesk: Connected to {name}") } else { "TwinDesk: Not connected".to_string() };
        if let Some(tray) = &self.tray {
            let _ = tray.set_tooltip(Some(tooltip.as_str()));
        }
        let s = &self.data.settings;
        let paired = self.net.paired();
        let disc_key: Vec<String> = self.net.discovered().iter().filter(|d| !paired.iter().any(|p| p.id == d.id)).map(|d| format!("{}@{}:{}:{}", d.name, d.address, d.tcp_port, d.pairing)).collect();
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            connected, name, self.allow_pairing, self.net.pairing_code().unwrap_or_default(), paired.len(), disc_key.join(","),
            s.pointer_handoff, s.allow_remote_control, s.allow_remote_terminal, s.flick_auto_send, s.screen_share, s.screen_h264, s.clipboard_sync, s.audio_share, s.audio_receive, s.flick_auto_send, s.screen_h264
        );
        if key != self.tray_key {
            self.tray_key = key;
            let menu = self.tray_menu();
            if let Some(tray) = &self.tray {
                tray.set_menu(Some(Box::new(menu)));
            }
        }
    }

    fn on_tray_menu(&mut self, id: &str, ctx: &egui::Context) {
        use std::sync::atomic::Ordering;
        match id {
            "open" | "show" => Self::show_main(ctx),
            "quit" => {
                self.quitting = true;
                self.save();
                std::process::exit(0);
            }
            "look_again" => {
                self.toast("Listening for nearby devices…");
            }
            "connect_addr" => {
                self.connect_addr.clear();
                self.connect_code.clear();
                self.connect_msg = None;
                self.page = Page::Connection;
                Self::show_main(ctx);
                self.toast("Enter the address and code to connect");
            }
            "go_files" | "file_shelf" => {
                self.page = Page::Files;
                Self::show_main(ctx);
            }
            "go_cursor" => {
                self.page = Page::Cursor;
                Self::show_main(ctx);
            }
            "go_keyboard" => {
                self.page = Page::Keyboard;
                Self::show_main(ctx);
            }
            "go_screen" => {
                self.page = Page::Screen;
                Self::show_main(ctx);
            }
            "go_audio" => {
                self.page = Page::Audio;
                Self::show_main(ctx);
            }
            "open_received" => {
                let d = self.paths.received_dir(&self.data);
                crate::store::open_folder(&d);
            }
            "t_disconnect" => {
                self.net.disconnect();
                self.toast("Disconnected");
            }
            "t_pairing" => {
                if self.allow_pairing { self.allow_pairing_off() } else { self.allow_pairing_on() }
            }
            "t_cursor" => {
                let v = !self.data.settings.pointer_handoff;
                self.data.settings.pointer_handoff = v;
                self.pointer_handoff.store(v, Ordering::Relaxed);
                self.data.push_activity_key("general", if v { "ui.act.pointer_on" } else { "ui.act.pointer_off" }, &[]);
                self.save();
            }
            "t_remote_control" => {
                let v = !self.data.settings.allow_remote_control;
                self.data.settings.allow_remote_control = v;
                self.net.set_allow_remote_control(v);
                self.save();
            }
            "t_remote_term" => {
                let v = !self.data.settings.allow_remote_terminal;
                self.data.settings.allow_remote_terminal = v;
                self.net.set_allow_remote_terminal(v);
                self.save();
            }
            "t_flick" => {
                self.data.settings.flick_auto_send = !self.data.settings.flick_auto_send;
                self.save();
            }
            "t_screen" => {
                let v = !self.data.settings.screen_share;
                self.data.settings.screen_share = v;
                self.screen_share.store(v, Ordering::Relaxed);
                self.data.push_activity_key("screen", if v { "ui.act.screen_on" } else { "ui.act.screen_off" }, &[]);
                self.save();
            }
            "t_h264" => {
                let v = !self.data.settings.screen_h264;
                self.data.settings.screen_h264 = v;
                self.screen_h264.store(v, Ordering::Relaxed);
                self.data.push_activity_key("screen", if v { "ui.act.screen_h264_on" } else { "ui.act.screen_h264_off" }, &[]);
                self.save();
            }
            "t_clip" => {
                let v = !self.data.settings.clipboard_sync;
                self.data.settings.clipboard_sync = v;
                self.data.push_activity_key("clipboard", if v { "ui.act.clip_sync_on" } else { "ui.act.clip_sync_off" }, &[]);
                self.save();
            }
            "t_sound" => {
                let v = !self.data.settings.audio_share;
                self.data.settings.audio_share = v;
                self.audio_share.store(v, Ordering::Relaxed);
                if !v { self.audio_share_err = None; }
                self.save();
            }
            "t_recv_sound" => {
                let v = !self.data.settings.audio_receive;
                self.data.settings.audio_receive = v;
                if !v { self.audio_player = None; }
                self.save();
            }
            _ => {
                if let Some(addr) = id.strip_prefix("nearby|") {
                    self.connect_addr = addr.to_string();
                    self.connect_code.clear();
                    self.connect_msg = Some((true, format!("Connecting to {addr}…")));
                    self.net.connect(addr, None);
                    self.page = Page::Connection;
                    Self::show_main(ctx);
                }
            }
        }
    }

    fn handle_tray_events(&mut self, ctx: &egui::Context) {
        // Electron: left-clicking the tray icon shows the window.
        while let Ok(ev) = tray_icon::TrayIconEvent::receiver().try_recv() {
            if let tray_icon::TrayIconEvent::Click { button: tray_icon::MouseButton::Left, button_state: tray_icon::MouseButtonState::Up, .. } = ev {
                Self::show_main(ctx);
            }
        }
        while let Ok(ev) = tray_icon::menu::MenuEvent::receiver().try_recv() {
            self.tray_key.clear();
            let id = ev.id.0.clone();
            self.on_tray_menu(&id, ctx);
        }
        self.sync_tray();
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if dropped.is_empty() {
            return;
        }
        let mut ready: Vec<PathBuf> = Vec::new();
        for path in dropped {
            if path.is_dir() {
                self.toast("Folders are not supported yet — pick files instead");
                continue;
            }
            ready.push(path);
        }
        if ready.is_empty() {
            return;
        }
        self.page = Page::Files;
        if self.data.settings.flick_auto_send && self.connected() {
            self.flick_files(ready);
        } else {
            for path in ready {
                if !self.pending_files.contains(&path) {
                    self.pending_files.push(path);
                }
            }
            self.save_pending();
            self.toast("Files added to the send queue");
        }
    }

    /// Flick files to the connected computer: send now, show the native fly-across animation, log it.
    pub(crate) fn flick_files(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        if !self.connected() {
            for path in paths {
                if !self.pending_files.contains(&path) {
                    self.pending_files.push(path);
                }
            }
            self.save_pending();
            self.toast("No computer connected — files wait on the File Shelf");
            return;
        }
        let peer = self.net.active().map(|a| a.name).unwrap_or_default();
        let label = if paths.len() == 1 {
            paths[0].file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into())
        } else {
            format!("{} files", paths.len())
        };
        let n = self.send_files_to_peer(paths);
        self.flick_anim = Some((label, Instant::now()));
        self.data.push_activity_key("files", "ui.act.flicked_to", &[&n.to_string(), &peer]);
        self.save();
        self.toast(format!("Flicked {n} file(s) to {peer}"));
    }

    /// Collect files under a folder recursively (deterministic order, capped).
    pub(crate) fn collect_folder_files(dir: &std::path::Path, out: &mut Vec<PathBuf>, max: usize) {
        if out.len() >= max { return; }
        let rd = match std::fs::read_dir(dir) { Ok(r) => r, Err(_) => return };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            if out.len() >= max { break; }
            let p = e.path();
            match e.file_type() {
                Ok(ft) if ft.is_dir() => Self::collect_folder_files(&p, out, max),
                Ok(ft) if ft.is_file() => out.push(p),
                _ => {}
            }
        }
    }

    /// Send every file in a folder (recursively, max 200) to the connected peer.
    pub(crate) fn send_folder_to_peer(&mut self, dir: PathBuf) {
        if !self.connected() {
            self.toast("Connect a computer to send a folder");
            return;
        }
        let mut files = Vec::new();
        Self::collect_folder_files(&dir, &mut files, 200);
        if files.is_empty() {
            self.toast("That folder has no files");
            return;
        }
        let n = self.send_files_to_peer(files);
        let name = dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| dir.display().to_string());
        self.data.push_activity_key("files", "ui.act.sending_folder", &[&name, &n.to_string()]);
        self.save();
        self.toast(format!("Sending {n} file(s) from {name}"));
    }

    /// Queue paths and send them to the connected peer right away (used by the Send button).
    pub(crate) fn send_files_to_peer(&mut self, paths: Vec<PathBuf>) -> usize {
        let mut count = 0usize;
        for path in paths {
            let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
            let total = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let id = new_id("f");
            self.data.transfers.insert(0, TransferRecord { id: id.clone(), name: name.clone(), direction: "out".into(), bytes: 0, total, status: "sending".into(), path: path.to_string_lossy().to_string(), ts: now_ms(), error: String::new() });
            self.data.push_activity_key("files", "ui.act.sending_file", &[&name, &fmt_bytes(total)]);
            let target = self.route_peer("files").map(|a| a.id);
            self.net.send_file_to(target, id, path);
            count += 1;
        }
        self.data.transfers.truncate(50);
        self.save();
        count
    }

    pub(crate) fn capture_screen(&mut self, ctx: &egui::Context) {
        match platform::capture_primary_monitor() {
            Ok(Capture { width, height, rgb, full_width, full_height, took_ms, monitors }) => {
                let img = egui::ColorImage::from_rgb([width as usize, height as usize], &rgb);
                self.screen_tex = Some(ctx.load_texture("screen-capture", img, egui::TextureOptions::LINEAR));
                self.screen_info = Some(ScreenInfo { width, height, full_width, full_height, took_ms, monitors, captured_at: now_ms() });
                self.screen_error = None;
            }
            Err(e) => {
                self.screen_error = Some(e);
            }
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let p = self.p;
        // Brand — 60 px app mark, 18 px name, gradient mode pill, status dot (Electron Aether sidebar).
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.add_space(2.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(58.0), egui::Sense::hover());
            if let Some(tex) = &self.icon_tex {
                ui.painter().image(tex.id(), rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            } else {
                ui.painter().rect_filled(rect, CornerRadius::same(14), p.accent);
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "TD", FontId::new(20.0, egui::FontFamily::Proportional), Color32::WHITE);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(theme::strong("TwinDesk", 18.0, p.text));
                    // Mode pill: Electron's purple gradient MESH pill (flat mid-tone here).
                    let pill_w = 40.0;
                    let (pr, _) = ui.allocate_exact_size(Vec2::new(pill_w, 15.0), egui::Sense::hover());
                    ui.painter().rect_filled(pr, CornerRadius::same(255), Color32::from_rgb(0x4b, 0x49, 0xd6));
                    ui.painter().text(pr.center(), egui::Align2::CENTER_CENTER, "MESH", FontId::new(8.5, egui::FontFamily::Proportional), Color32::WHITE);
                });
                let (dot, line) = if let Some(a) = self.net.active() {
                    (p.good, format!("Connected · {}", a.name))
                } else if self.allow_pairing {
                    (p.warn, "Pairing mode on".to_string())
                } else {
                    (p.faint, "Not paired".to_string())
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, dot);
                    let short: String = line.chars().take(19).collect();
                    ui.label(RichText::new(short).size(12.0).color(p.muted));
                });
            });
        });
        ui.add_space(10.0);

        let unread = self.data.unread_notifications();
        let active = self.net.active();
        let mut go: Option<Page> = None;
        let ui_lang = self.data.settings.language.clone();
        let nav_h = (ui.available_height() - 86.0).max(200.0);
        egui::ScrollArea::vertical().id_salt("nav-scroll").max_height(nav_h).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (gi, (group, pages)) in crate::pages::NAV_GROUPS.iter().enumerate() {
                if gi > 0 {
                    // Electron separates groups with breathing room; System gets a hairline.
                    if *group == "System" {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), egui::Sense::hover());
                        let y = r.center().y;
                        ui.painter().rect_filled(Rect::from_min_max(egui::pos2(r.left() + 6.0, y), egui::pos2(r.right() - 6.0, y + 1.0)), 0.0, p.border);
                    } else {
                        ui.add_space(10.0);
                    }
                }
                for &page in pages.iter() {
                    let selected = self.page == page;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 35.0), egui::Sense::click());
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if selected {
                        ui.painter().rect_filled(rect, CornerRadius::same(14), p.accent_soft);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(rect, CornerRadius::same(14), p.card_hi);
                    }
                    // 26 px glass-tile icon from Electron's icon set, 8 px inset, 11 px gap.
                    let icon_rect = Rect::from_min_size(egui::pos2(rect.left() + 8.0, rect.center().y - 13.0), Vec2::splat(26.0));
                    if let Some(tex) = self.nav_icons.get(&page) {
                        ui.painter().image(tex.id(), icon_rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    } else {
                        ui.painter().text(icon_rect.center(), egui::Align2::CENTER_CENTER, page.glyph(), FontId::new(15.0, egui::FontFamily::Proportional), p.text);
                    }
                    ui.painter().text(egui::pos2(icon_rect.right() + 11.0, rect.center().y), egui::Align2::LEFT_CENTER, crate::services::i18n::page_title(page, &ui_lang), FontId::new(13.0, egui::FontFamily::Proportional), p.text);
                    // Right-side state: unread count, connected dot, queued files.
                    if page == Page::Notifications && unread > 0 {
                        ui.painter().text(egui::pos2(rect.right() - 10.0, rect.center().y), egui::Align2::RIGHT_CENTER, unread.to_string(), FontId::new(11.0, egui::FontFamily::Proportional), p.muted);
                    } else if (page == Page::Connection && active.is_some()) || (page == Page::Devices && active.is_some()) {
                        ui.painter().circle_filled(egui::pos2(rect.right() - 14.0, rect.center().y), 3.0, p.good);
                    } else if page == Page::Files {
                        let n = self.pending_files.len();
                        if n > 0 {
                            ui.painter().text(egui::pos2(rect.right() - 10.0, rect.center().y), egui::Align2::RIGHT_CENTER, n.to_string(), FontId::new(11.0, egui::FontFamily::Proportional), p.warn);
                        }
                    }
                    if resp.clicked() {
                        go = Some(page);
                    }
                }
            }
        });
        if let Some(page) = go {
            self.page = page;
        }

        // Footer: quiet one-line RAM meter (native keeps Electron's memory baseline visible).
        let ws_mb = self.mem.working_set as f64 / 1_048_576.0;
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("RAM").size(10.0).color(p.muted).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("{ws_mb:.0} MB")).size(11.0).color(p.text).strong());
            });
        });
        theme::progress_bar(ui, &p, (ws_mb / ELECTRON_BASELINE_WS_MB) as f32, ui.available_width(), p.good);
        ui.label(RichText::new(format!("{:.0}% under Electron · v{VERSION}", (1.0 - ws_mb / ELECTRON_BASELINE_WS_MB).clamp(0.0, 1.0) * 100.0)).size(10.0).color(p.faint));
    }

    #[allow(dead_code)]
    fn top_bar(&mut self, ui: &mut Ui) {
        let p = self.p;
        let h = 54.0;
        ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), h), Layout::left_to_right(Align::Center), |ui| {
            ui.add_space(24.0);
            // Search / command palette button
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(330.0, 34.0), egui::Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.painter().rect_filled(rect, CornerRadius::same(9), if resp.hovered() { p.card_hi } else { p.card });
            ui.painter().rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0, if resp.hovered() { p.border_hi } else { p.border }), egui::StrokeKind::Inside);
            ui.painter().text(egui::pos2(rect.left() + 12.0, rect.center().y), egui::Align2::LEFT_CENTER, "⌕  Search pages, settings, actions…", FontId::new(12.5, egui::FontFamily::Proportional), p.faint);
            let key = Rect::from_min_size(egui::pos2(rect.right() - 58.0, rect.top() + 6.0), Vec2::new(48.0, 22.0));
            ui.painter().rect_filled(key, CornerRadius::same(6), p.inset);
            ui.painter().text(key.center(), egui::Align2::CENTER_CENTER, "Ctrl K", FontId::new(10.5, egui::FontFamily::Proportional), p.muted);
            if resp.clicked() {
                self.open_palette();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(22.0);
                let theme_glyph = if self.data.settings.theme == "light" { "☾" } else { "☀" };
                if ui.add(egui::Button::new(RichText::new(theme_glyph).size(15.0).color(p.muted)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).min_size(Vec2::splat(32.0))).on_hover_text("Toggle light / dark theme").clicked() {
                    self.toggle_theme();
                }
                if crate::services::applock::has_pin(&self.data.settings.lock_pin_hash) {
                    ui.add_space(6.0);
                    if ui.add(egui::Button::new(RichText::new("Lock").size(11.5).color(p.muted)).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, p.border)).corner_radius(CornerRadius::same(8)).min_size(Vec2::new(46.0, 32.0))).on_hover_text("Lock TwinDesk Native (Ctrl+L)").clicked() {
                        let c = ui.ctx().clone();
                        self.lock_now(&c);
                    }
                }
                ui.add_space(6.0);
                // Peer pill
                let actives_now = self.net.actives();
                let target_name = self.target_peer().map(|a| a.name).unwrap_or_default();
                let (text, dot) = if actives_now.len() > 1 {
                    (format!("{} connected · → {}", actives_now.len(), target_name), p.good)
                } else if let Some(a) = actives_now.first() {
                    (format!("Connected · {}", a.name), p.good)
                } else if self.allow_pairing {
                    ("Pairing mode".to_string(), p.warn)
                } else {
                    ("Not paired".to_string(), p.faint)
                };
                let galley = ui.painter().layout_no_wrap(text.clone(), FontId::new(12.0, egui::FontFamily::Proportional), p.muted);
                let pill_w = galley.size().x + 34.0;
                let (prect, presp) = ui.allocate_exact_size(Vec2::new(pill_w, 28.0), egui::Sense::click());
                let presp = presp.on_hover_cursor(egui::CursorIcon::PointingHand);
                ui.painter().rect_filled(prect, CornerRadius::same(14), p.card);
                ui.painter().rect_stroke(prect, CornerRadius::same(14), Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
                ui.painter().circle_filled(egui::pos2(prect.left() + 14.0, prect.center().y), 4.0, dot);
                ui.painter().text(egui::pos2(prect.left() + 24.0, prect.center().y), egui::Align2::LEFT_CENTER, text, FontId::new(12.0, egui::FontFamily::Proportional), p.muted);
                if presp.clicked() {
                    self.page = Page::Connection;
                }
            });
        });
        // bottom divider
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 0.0, p.border);
    }

    fn page_body(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Home => self.page_home(ui),
            Page::Deck => self.page_deck(ui),
            Page::Connection => self.page_connection(ui),
            Page::Explore => self.page_explore(ui),
            Page::Devices => self.page_devices(ui),
            Page::Overview => self.page_overview(ui),
            Page::Phone => self.page_phone(ui),
            Page::PhoneFiles => self.page_phone_files(ui),
            Page::Drop => self.page_drop(ui),
            Page::Screen => self.page_screen(ui),
            Page::Cursor => self.page_cursor(ui),
            Page::Keyboard => self.page_keyboard(ui),
            Page::Clipboard => self.page_clipboard(ui),
            Page::Files => self.page_files(ui),
            Page::Notifications => self.page_notifications(ui),
            Page::Activity => self.page_activity(ui),
            Page::Rezume => self.page_rezume(ui),
            Page::Web => self.page_web(ui),
            Page::Api => self.page_api(ui),
            Page::Mesh => self.page_mesh(ui),
            Page::MeshManager => self.page_mesh_manager(ui),
            Page::Remote => self.page_remote(ui),
            Page::Papps => self.page_phone_apps(ui),
            Page::Mirror => self.page_mirror(ui),
            Page::Media => self.page_media(ui),
            Page::Mount => self.page_mount(ui),
            Page::Messages => self.page_messages(ui),
            Page::Apps => self.page_apps(ui),
            Page::Calls => self.page_calls(ui),
            Page::Camera => self.page_camera(ui),
            Page::Biounlock => self.page_biounlock(ui),
            Page::Audio => self.page_audio(ui),
            Page::Fullkvm => self.page_fullkvm(ui),
            Page::AncsHome => self.page_ancs_home(ui),
            Page::IosPapps => self.page_ios_papps(ui),
            Page::IosCalls => self.page_ios_calls(ui),
            Page::IosOverview => self.page_ios_overview(ui),
            Page::AndroidOverview => self.page_android_overview(ui),
            Page::TvOverview => self.page_tv_overview(ui),
            Page::IosMirror => self.page_ios_mirror(ui),
            Page::IosMessages => self.page_ios_messages(ui),
            Page::Iphone => self.page_iphone(ui),
            Page::Terminal => self.page_terminal(ui),
            Page::Roadmap => self.page_roadmap(ui),
            Page::Debug => self.page_diagnostics(ui),
            Page::Settings => self.page_settings(ui),
            Page::About => self.page_about(ui),
        }
    }

    fn palette_results(&self) -> Vec<(String, String, Action)> {
        let q = self.palette_query.trim().to_lowercase();
        let mut out: Vec<(String, String, Action)> = Vec::new();
        for page in Page::all() {
            let hay = format!("{} {} {} {}", page.title(), crate::services::i18n::page_title(page, &self.data.settings.language), page.subtitle(), crate::services::i18n_subtitles::page_subtitle(page, &self.data.settings.language)).to_lowercase();
            if q.is_empty() || hay.contains(&q) || page.id().contains(&q) {
                out.push((crate::services::i18n::page_title(page, &self.data.settings.language), crate::services::i18n_subtitles::page_subtitle(page, &self.data.settings.language), Action::Go(page)));
            }
        }
        let mut actions: Vec<(&str, &str, Action)> = vec![
            ("Toggle light / dark theme", "Appearance", Action::ToggleTheme),
            ("Copy this computer's address", "Connection", Action::CopyAddress),
            ("Refresh nearby devices", "Connection", Action::RefreshDiscovery),
            ("Open Received folder", "Files", Action::OpenReceived),
            ("Open data folder", "Settings", Action::OpenData),
            ("Lock TwinDesk Native", "App lock", Action::Lock),
        ];
        if self.allow_pairing {
            actions.insert(0, ("Turn off pairing mode", "Connection", Action::TogglePairing));
        } else {
            actions.insert(0, ("Turn on pairing mode", "Connection", Action::TogglePairing));
        }
        actions.push(("Quit TwinDesk Native", "Application", Action::Quit));
        for (title, sub, act) in actions {
            if q.is_empty() || title.to_lowercase().contains(&q) || sub.to_lowercase().contains(&q) {
                out.push((title.to_string(), sub.to_string(), act));
            }
        }
        out.truncate(12);
        out
    }

    fn run_action(&mut self, ctx: &egui::Context, action: Action) {
        self.palette_open = false;
        match action {
            Action::Go(page) => self.page = page,
            Action::ToggleTheme => self.toggle_theme(),
            Action::TogglePairing => {
                if self.allow_pairing { self.allow_pairing_off() } else { self.allow_pairing_on() }
            }
            Action::CopyAddress => self.copy_address(),
            Action::RefreshDiscovery => { self.toast("Listening for nearby devices…"); }
            Action::OpenReceived => { let d = self.paths.received_dir(&self.data); store::open_folder(&d); }
            Action::OpenData => store::open_folder(&self.paths.dir),
            Action::Lock => { if let Some(c) = CTX.with(|c| c.borrow().clone()) { self.lock_now(&c); } }
            Action::Quit => { self.quitting = true; self.save(); ctx.send_viewport_cmd(ViewportCommand::Close); }
        }
    }

    /// ReZume: wait 3 seconds (so the user can switch to a browser window), then read the active
    /// tab URL from the browser in front and report it back as AppEvent::BrowserUrl.
    pub(crate) fn start_browser_capture(&mut self, ctx: &egui::Context) {
        self.toast("Switch to your browser window — capturing the active tab in 3 seconds…");
        let tx = self.events_tx.clone();
        let cx = ctx.clone();
        let _ = std::thread::Builder::new().name("td-browser-capture".into()).spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            let res = platform::foreground_browser_url_via_clipboard();
            let _ = tx.send(AppEvent::BrowserUrl(res));
            cx.request_repaint();
        });
    }

    /// Lock the window now (requires a PIN to be set). Network services and transfers keep running.
    pub(crate) fn lock_now(&mut self, ctx: &egui::Context) {
        if !crate::services::applock::has_pin(&self.data.settings.lock_pin_hash) {
            self.toast("Set an app-lock PIN first (Settings → App lock)");
            return;
        }
        if self.locked {
            return;
        }
        self.locked = true;
        self.lock_input.clear();
        self.lock_error = None;
        self.lock_fails = 0;
        self.lock_wait_until = None;
        self.lock_focus = true;
        self.palette_open = false;
        self.data.push_activity_key("security", "ui.act.locked", &[]);
        self.save();
        ctx.request_repaint();
    }

    /// Check the entered PIN and unlock, or count the failure (with a short wait after 5 misses).
    pub(crate) fn try_unlock(&mut self, ctx: &egui::Context) {
        if let Some(t) = self.lock_wait_until {
            if t > Instant::now() {
                return;
            }
            self.lock_wait_until = None;
        }
        let pin = self.lock_input.clone();
        if crate::services::applock::verify_pin(&self.data.settings.lock_pin_hash, &pin) {
            self.locked = false;
            self.lock_input.clear();
            self.lock_error = None;
            self.lock_fails = 0;
            self.last_activity = Instant::now();
            self.data.push_activity_key("security", "ui.act.unlocked", &[]);
            self.save();
            ctx.request_repaint();
        } else {
            self.lock_fails += 1;
            self.lock_input.clear();
            self.lock_focus = true;
            if self.lock_fails % 5 == 0 {
                self.lock_wait_until = Some(Instant::now() + Duration::from_secs(10));
                self.lock_error = Some(format!("Wrong PIN ({0} attempts). Too many tries — wait 10 seconds.", self.lock_fails));
            } else {
                self.lock_error = Some(format!("Wrong PIN (attempt {}). Try again.", self.lock_fails));
            }
            ctx.request_repaint();
        }
    }

    /// Full-window lock screen: the app UI is not drawn at all while locked.
    fn lock_screen(&mut self, ctx: &egui::Context) {
        let p = self.p;
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::new("lock-backdrop")).order(egui::Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(rect, 0.0, p.bg);
        });
        let wait_left = self.lock_wait_until.and_then(|t| t.checked_duration_since(Instant::now())).filter(|d| !d.is_zero());
        let mut unlock = false;
        let mut quit = false;
        egui::Window::new("lock-card")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .movable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([420.0, 300.0])
            .frame(egui::Frame::new().fill(p.card).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(16)).inner_margin(Margin::same(26)))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_width(368.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("TWINDESK NATIVE").size(11.0).color(p.accent).strong());
                    ui.add_space(6.0);
                    ui.label(theme::strong("TwinDesk Native is locked", 20.0, p.text));
                    ui.add_space(2.0);
                    ui.label(RichText::new("Enter your PIN to unlock. Incoming files, clipboard and remote sessions keep running in the background.").size(12.0).color(p.muted));
                    ui.add_space(14.0);
                    let edit = egui::TextEdit::singleline(&mut self.lock_input)
                        .password(true)
                        .hint_text("PIN")
                        .font(FontId::new(20.0, egui::FontFamily::Proportional))
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(12, 10));
                    let resp = ui.add(edit);
                    if self.lock_focus {
                        resp.request_focus();
                        self.lock_focus = false;
                    }
                    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if let Some(err) = &self.lock_error {
                        ui.add_space(6.0);
                        ui.label(RichText::new(err.clone()).size(12.0).color(p.bad));
                    } else if let Some(w) = wait_left {
                        ui.add_space(6.0);
                        ui.label(RichText::new(format!("Too many attempts — try again in {} s", w.as_secs() + 1)).size(12.0).color(p.warn));
                    }
                    ui.add_space(12.0);
                    ui.add_enabled_ui(wait_left.is_none(), |ui| {
                        if theme::button(ui, &p, "Unlock", true, false).clicked() || (enter && wait_left.is_none()) {
                            unlock = true;
                        }
                    });
                    ui.add_space(6.0);
                    if theme::button(ui, &p, "Quit TwinDesk Native", false, false).clicked() {
                        quit = true;
                    }
                });
            });
        if unlock {
            self.try_unlock(ctx);
        }
        if quit {
            self.quitting = true;
            self.save();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn palette_ui(&mut self, ctx: &egui::Context) {
        if !self.palette_open {
            return;
        }
        let p = self.p;
        // Dim backdrop
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::new("palette-dim")).order(egui::Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(120));
            if resp.clicked() {
                self.palette_open = false;
            }
        });
        let results = self.palette_results();
        let mut chosen: Option<Action> = None;
        let mut close = false;
        egui::Window::new("command-palette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 86.0])
            .fixed_size([580.0, 430.0])
            .frame(egui::Frame::new().fill(p.card).stroke(Stroke::new(1.0, p.border_hi)).corner_radius(CornerRadius::same(16)).inner_margin(Margin::same(14)))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_width(552.0);
                let edit = egui::TextEdit::singleline(&mut self.palette_query)
                    .hint_text("Search pages, settings and actions…")
                    .font(FontId::new(16.0, egui::FontFamily::Proportional))
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(10, 9));
                let resp = ui.add(edit);
                if self.palette_focus {
                    resp.request_focus();
                    self.palette_focus = false;
                }
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if esc {
                    close = true;
                }
                ui.add_space(6.0);
                theme::hline(ui, &p);
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                    if results.is_empty() {
                        ui.add_space(18.0);
                        ui.label(RichText::new("No matches. Try 'clipboard', 'theme' or 'pairing'.").size(13.0).color(p.muted));
                    }
                    for (i, (title, sub, act)) in results.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), egui::Sense::click());
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        if i == 0 || resp.hovered() {
                            ui.painter().rect_filled(rect, CornerRadius::same(8), if i == 0 { p.accent_soft } else { p.card_hi });
                        }
                        ui.painter().text(egui::pos2(rect.left() + 12.0, rect.center().y), egui::Align2::LEFT_CENTER, title, FontId::new(13.5, egui::FontFamily::Proportional), p.text);
                        ui.painter().text(egui::pos2(rect.right() - 12.0, rect.center().y), egui::Align2::RIGHT_CENTER, sub, FontId::new(11.0, egui::FontFamily::Proportional), p.faint);
                        if resp.clicked() || (enter && i == 0) {
                            chosen = Some(match act { Action::Go(x) => Action::Go(*x), Action::ToggleTheme => Action::ToggleTheme, Action::TogglePairing => Action::TogglePairing, Action::CopyAddress => Action::CopyAddress, Action::RefreshDiscovery => Action::RefreshDiscovery, Action::OpenReceived => Action::OpenReceived, Action::OpenData => Action::OpenData, Action::Lock => Action::Lock, Action::Quit => Action::Quit });
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new("↑↓ not needed: click a result or press Enter for the first · Esc closes").size(10.5).color(p.faint));
            });
        if close {
            self.palette_open = false;
        }
        if let Some(a) = chosen {
            self.run_action(ctx, a);
        }
    }

    fn tick_automation(&mut self, ctx: &egui::Context) {
        self.frames += 1;
        if let Some(secs) = self.opts.exit_after {
            if self.started.elapsed() >= Duration::from_secs(secs) {
                self.save();
                std::process::exit(0);
            }
        }
        if self.opts.smoke && self.frames >= 4 {
            self.save();
            std::process::exit(0);
        }
        if let Some(path) = self.opts.screenshot.clone() {
            if !self.screenshot_taken && self.frames >= 4 {
                self.screenshot_taken = true;
                let cb = egui::ScreenshotCallback::new(move |img| {
                    let (w, h) = (img.size()[0] as u32, img.size()[1] as u32);
                    let mut rgba = Vec::with_capacity(img.pixels().len() * 4);
                    for px in img.pixels() {
                        rgba.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
                    }
                    match image::save_buffer(&path, &rgba, w, h, image::ColorType::Rgba8) {
                        Ok(_) => eprintln!("screenshot saved: {} ({w}x{h})", path.display()),
                        Err(e) => eprintln!("screenshot save failed: {e}"),
                    }
                    std::process::exit(0);
                });
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(cb));
            }
        }
    }
}

impl eframe::App for TwinDeskApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        CTX.with(|c| *c.borrow_mut() = Some(ctx.clone()));
        self.process_events();
        self.handle_tray_events(ctx);
        if self.last_mem.elapsed() >= Duration::from_secs(1) {
            self.mem = platform::mem_info();
            self.last_mem = Instant::now();
            if let Some(w) = &self.web {
                let activity: Vec<String> = self.data.activity.iter().take(5).map(|a| a.display(&self.data.settings.language)).collect();
                let peer = self.net.active().map(|a| a.name).unwrap_or_default();
                let done = self.data.transfers.iter().filter(|t| t.status == "done").count();
                let clip_preview: Vec<String> = self.data.clipboard.iter().filter(|c| c.kind == "text").take(5).map(|c| c.text.replace(['\n', '\r'], " ").chars().take(80).collect()).collect();
                let rdir = self.paths.received_dir(&self.data);
                let mut rfiles: Vec<(String, u64)> = std::fs::read_dir(&rdir).ok().map(|rd| rd.filter_map(|e| e.ok()).filter_map(|e| {
                    let md = e.metadata().ok()?;
                    if md.is_file() { Some((e.file_name().to_string_lossy().to_string(), md.len())) } else { None }
                }).collect()).unwrap_or_default();
                rfiles.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
                rfiles.truncate(50);
                let clip_image: Option<Vec<u8>> = self.data.clipboard.iter().find(|c| c.kind == "image").and_then(|c| c.image_png.as_ref()).and_then(|h| crate::net::hex_decode(h).ok());
                w.update(&self.data.settings.device_name, &peer, self.data.clipboard.len(), done, activity, clip_preview, rdir.clone(), rfiles.clone(), clip_image);
                let primary_id = self.net.active().map(|a| a.id).unwrap_or_default();
                let wpeers: Vec<(String, String, bool)> = self.net.actives().into_iter().map(|a| { let pr = a.id == primary_id; (a.name, a.address, pr) }).collect();
                w.set_topology(wpeers, vec![self.data.settings.route_files.clone(), self.data.settings.route_terminal.clone(), self.data.settings.route_input.clone(), self.data.settings.route_drive.clone()], ["files", "terminal", "input", "drive"].iter().map(|ch| self.route_peer(ch).map(|a| a.name).unwrap_or_default()).collect());
            }
            if let Some(a) = &self.api {
                a.update(self.build_api_snapshot());
            }
            if self.data.settings.share_pointer && self.connected() {
                if let Some((x, y)) = platform::cursor_pos_norm() {
                    self.net.send_pointer(x, y);
                }
            }
            *self.handoff_target.lock().unwrap() = if self.connected() { self.route_peer("input").map(|a| a.id) } else { None };
            if !self.update_auto_done && self.data.settings.update_auto_check && !self.data.settings.update_url.trim().is_empty() {
                self.update_auto_done = true;
                self.auto_install_update = true;
                self.start_update_check();
            }
        }
        ctx.request_repaint_after(Duration::from_secs(1));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        CTX.with(|c| *c.borrow_mut() = Some(ctx.clone()));
        self.process_events();
        self.handle_tray_events(&ctx);
        self.handle_dropped_files(&ctx);
        // App lock: any keyboard/mouse event counts as activity; lock when idle too long, and
        // while locked draw only the lock screen (the app UI is not drawn at all).
        if ctx.input(|i| !i.events.is_empty() || i.pointer.any_down()) {
            self.last_activity = Instant::now();
        }
        let auto_min = self.data.settings.lock_auto_minutes;
        if !self.locked && auto_min > 0 && crate::services::applock::has_pin(&self.data.settings.lock_pin_hash) && self.last_activity.elapsed() >= Duration::from_secs(auto_min as u64 * 60) {
            self.lock_now(&ctx);
        }
        if self.locked {
            self.lock_screen(&ctx);
            self.tick_automation(&ctx);
            ctx.request_repaint_after(Duration::from_secs(1));
            return;
        }
        if self.last_mem.elapsed() >= Duration::from_secs(1) {
            self.mem = platform::mem_info();
            self.last_mem = Instant::now();
            let ip = platform::local_ip();
            if ip != self.last_ip {
                self.last_ip = ip;
            }
            if let Some(w) = &self.web {
                let activity: Vec<String> = self.data.activity.iter().take(5).map(|a| a.display(&self.data.settings.language)).collect();
                let peer = self.net.active().map(|a| a.name).unwrap_or_default();
                let done = self.data.transfers.iter().filter(|t| t.status == "done").count();
                let clip_preview: Vec<String> = self.data.clipboard.iter().filter(|c| c.kind == "text").take(5).map(|c| {
                    let s: String = c.text.replace(['\n', '\r'], " ").chars().take(80).collect();
                    s
                }).collect();
                let rdir = self.paths.received_dir(&self.data);
                let mut rfiles: Vec<(String, u64)> = std::fs::read_dir(&rdir).ok().map(|rd| rd.filter_map(|e| e.ok()).filter_map(|e| {
                    let md = e.metadata().ok()?;
                    if md.is_file() { Some((e.file_name().to_string_lossy().to_string(), md.len())) } else { None }
                }).collect()).unwrap_or_default();
                rfiles.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
                rfiles.truncate(50);
                let clip_image: Option<Vec<u8>> = self.data.clipboard.iter().find(|c| c.kind == "image").and_then(|c| c.image_png.as_ref()).and_then(|h| crate::net::hex_decode(h).ok());
                w.update(&self.data.settings.device_name, &peer, self.data.clipboard.len(), done, activity, clip_preview, rdir.clone(), rfiles.clone(), clip_image);
                let primary_id = self.net.active().map(|a| a.id).unwrap_or_default();
                let wpeers: Vec<(String, String, bool)> = self.net.actives().into_iter().map(|a| { let pr = a.id == primary_id; (a.name, a.address, pr) }).collect();
                w.set_topology(wpeers, vec![self.data.settings.route_files.clone(), self.data.settings.route_terminal.clone(), self.data.settings.route_input.clone(), self.data.settings.route_drive.clone()], ["files", "terminal", "input", "drive"].iter().map(|ch| self.route_peer(ch).map(|a| a.name).unwrap_or_default()).collect());
            }
            if let Some(a) = &self.api {
                a.update(self.build_api_snapshot());
            }
            if !self.update_auto_done && self.data.settings.update_auto_check && !self.data.settings.update_url.trim().is_empty() {
                self.update_auto_done = true;
                self.auto_install_update = true;
                self.start_update_check();
            }
        }
        // Close-to-tray
        if ctx.input(|i| i.viewport().close_requested()) && self.data.settings.minimize_on_close && !self.quitting && self.tray.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.toast("Still running in the tray");
        }
        // Shortcuts
        let ctrl_k = ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K));
        if ctrl_k {
            self.open_palette();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::L)) && crate::services::applock::has_pin(&self.data.settings.lock_pin_hash) {
            self.lock_now(&ctx);
            self.lock_screen(&ctx);
            self.tick_automation(&ctx);
            return;
        }
        if self.page == Page::Home && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::E)) {
            self.home_edit = !self.home_edit;
        }

        let p = self.p;
        // Aether shell: 220 px sidebar (16/10 padding), content 28 px padding and a 920 px page column
        // (864 px inner width), no top bar — search is a small pill at the right of the page header.
        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(220.0)
            .frame(egui::Frame::new().fill(p.sidebar).inner_margin(Margin { left: 10, right: 10, top: 16, bottom: 10 }))
            .show(ui, |ui| self.sidebar(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::same(0)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("page-scroll").auto_shrink([false, false]).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(28.0);
                        ui.vertical(|ui| {
                            let w = (ui.available_width() - 28.0).clamp(320.0, 864.0);
                            ui.set_width(w);
                            // Page header: 24 px title + 13 px muted subtitle; search pill on the right.
                            ui.add_space(18.0);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(theme::strong(crate::services::i18n::page_title(self.page, &self.data.settings.language), 24.0, p.text));
                                    ui.label(RichText::new(crate::services::i18n_subtitles::page_subtitle(self.page, &self.data.settings.language)).size(13.0).color(p.muted));
                                });
                                let rest_w = ui.available_width();
                                ui.allocate_ui_with_layout(Vec2::new(rest_w.max(0.0), 30.0), Layout::right_to_left(Align::Min), |ui| {
                                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(84.0, 30.0), egui::Sense::click());
                                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                    let fill = if resp.hovered() { theme::lerp_color(p.card_hi, p.text, if p.dark { 0.05 } else { 0.02 }) } else { p.card_hi };
                                    ui.painter().rect_filled(rect, CornerRadius::same(255), fill);
                                    // magnifier glyph
                                    let c = egui::pos2(rect.left() + 15.0, rect.center().y - 0.5);
                                    ui.painter().circle_stroke(c, 4.0, Stroke::new(1.4, p.muted));
                                    ui.painter().line_segment([egui::pos2(c.x + 3.0, c.y + 3.0), egui::pos2(c.x + 6.0, c.y + 6.0)], Stroke::new(1.4, p.muted));
                                    // key caps Ctrl / K
                                    let kc = |ui: &Ui, x: f32, w: f32, label: &str| {
                                        let r = Rect::from_min_size(egui::pos2(x, rect.center().y - 9.0), Vec2::new(w, 18.0));
                                        ui.painter().rect_filled(r, CornerRadius::same(5), p.inset);
                                        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, FontId::new(10.0, egui::FontFamily::Proportional), p.muted);
                                    };
                                    kc(ui, rect.left() + 31.0, 26.0, "Ctrl");
                                    kc(ui, rect.left() + 60.0, 16.0, "K");
                                    if resp.clicked() {
                                        self.open_palette();
                                    }
                                });
                            });
                            ui.add_space(16.0);
                            self.page_body(ui);
                            ui.add_space(28.0);
                        });
                    });
                });
            });

        self.palette_ui(&ctx);

        // Flick fly-across animation
        if let Some((name, started)) = self.flick_anim.clone() {
            let t = started.elapsed().as_secs_f32() / 0.95;
            if t >= 1.0 {
                self.flick_anim = None;
            } else {
                let screen = ctx.content_rect();
                let ease = 1.0 - (1.0 - t).powi(3);
                let x = screen.left() + 250.0 + (screen.right() - screen.left() - 430.0) * ease;
                let y = screen.center().y - 70.0 - t * 36.0;
                let alpha = if t > 0.72 { (((1.0 - t) / 0.28) * 255.0).clamp(0.0, 255.0) as u8 } else { 255 };
                let bg = Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), alpha.saturating_sub(10));
                let fg = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
                egui::Area::new(egui::Id::new("flick-anim")).order(egui::Order::Tooltip).fixed_pos(egui::pos2(x, y)).show(&ctx, |ui| {
                    egui::Frame::new().fill(bg).stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, alpha / 2))).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("⇧").size(18.0).color(fg).strong());
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(RichText::new(name.clone()).size(13.0).color(fg).strong());
                                ui.label(RichText::new("Flicked to the other computer").size(11.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, alpha.saturating_sub(50))));
                            });
                        });
                    });
                });
                ctx.request_repaint();
            }
        }

        // Toast
        if let Some((msg, at)) = self.toast.clone() {
            if at.elapsed() < Duration::from_secs(4) {
                egui::Area::new(egui::Id::new("toast")).order(egui::Order::Tooltip).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0]).show(&ctx, |ui| {
                    egui::Frame::new().fill(if p.dark { Color32::from_rgb(0x2a, 0x2a, 0x2e) } else { Color32::from_rgb(0x1d, 0x1d, 0x1f) }).stroke(Stroke::new(1.0, if p.dark { p.border_hi } else { p.border })).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                        ui.label(RichText::new(msg).size(13.0).color(if p.dark { p.text } else { Color32::WHITE }));
                    });
                });
            } else {
                self.toast = None;
            }
        }

        self.tick_automation(&ctx);
        ctx.request_repaint_after(Duration::from_secs(1));
    }
}

// The egui context is needed by `refresh_theme` outside of a frame; keep a thread-local clone.
thread_local! {
    static CTX: std::cell::RefCell<Option<egui::Context>> = const { std::cell::RefCell::new(None) };
}

/// Sidebar icons copied from Electron's shared/gi glass-tile set (GPL-3.0, same project).
fn load_nav_icons(ctx: &egui::Context) -> std::collections::HashMap<Page, egui::TextureHandle> {
    fn bytes(key: &str) -> &'static [u8] {
        match key {
            "home" => include_bytes!("../assets/nav/home.png"),
            "connection" => include_bytes!("../assets/nav/connection.png"),
            "receive" => include_bytes!("../assets/nav/receive.png"),
            "share" => include_bytes!("../assets/nav/share.png"),
            "apps" => include_bytes!("../assets/nav/apps.png"),
            "mouse" => include_bytes!("../assets/nav/mouse.png"),
            "keyboard" => include_bytes!("../assets/nav/keyboard.png"),
            "activity" => include_bytes!("../assets/nav/activity.png"),
            "clipboard" => include_bytes!("../assets/nav/clipboard.png"),
            "notifications" => include_bytes!("../assets/nav/notifications.png"),
            "files" => include_bytes!("../assets/nav/files.png"),
            "deck" => include_bytes!("../assets/nav/deck.png"),
            "drop" => include_bytes!("../assets/nav/drop.png"),
            "audio" => include_bytes!("../assets/nav/audio.png"),
            "camera" => include_bytes!("../assets/nav/camera.png"),
            "rezume" => include_bytes!("../assets/nav/rezume.png"),
            "terminal" => include_bytes!("../assets/nav/terminal.png"),
            "web" => include_bytes!("../assets/nav/web.png"),
            "iphone" => include_bytes!("../assets/nav/iphone.png"),
            "multi" => include_bytes!("../assets/nav/multi.png"),
            "lock" => include_bytes!("../assets/nav/lock.png"),
            "plugins" => include_bytes!("../assets/nav/plugins.png"),
            "settings" => include_bytes!("../assets/nav/settings.png"),
            "about" => include_bytes!("../assets/nav/about.png"),
            "display" => include_bytes!("../assets/nav/display.png"),
            "remote" => include_bytes!("../assets/nav/remote.png"),
            "bell" => include_bytes!("../assets/nav/bell.png"),
            _ => include_bytes!("../assets/nav/home.png"),
        }
    }
    let mut shared: std::collections::HashMap<&'static str, egui::TextureHandle> = std::collections::HashMap::new();
    let mut out = std::collections::HashMap::new();
    for page in Page::all() {
        let key = page.nav_icon();
        let tex = shared.entry(key).or_insert_with(|| {
            let img = image::load_from_memory(bytes(key)).expect("embedded nav icon").to_rgba8();
            let (w, h) = img.dimensions();
            let ci = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
            ctx.load_texture(format!("nav-{key}"), ci, egui::TextureOptions::LINEAR)
        });
        out.insert(page, tex.clone());
    }
    out
}

pub fn load_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

/// Electron's tray icon (colour `tray.ico`, `tray-connected.ico` when connected), 32 px PNGs
/// extracted from `upstream/windows/assets`.
fn tray_icon_rgba(connected: bool) -> Option<(Vec<u8>, u32, u32)> {
    let bytes: &[u8] = if connected { include_bytes!("../assets/tray/tray-connected.png") } else { include_bytes!("../assets/tray/tray.png") };
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

fn make_tray() -> Result<tray_icon::TrayIcon, String> {
    use tray_icon::menu::Menu;
    let (rgba, w, h) = tray_icon_rgba(false).ok_or("no tray icon")?;
    let icon = tray_icon::Icon::from_rgba(rgba, w, h).map_err(|e| e.to_string())?;
    // The menu is filled in by `sync_tray` on the first frame (it depends on app state).
    tray_icon::TrayIconBuilder::new()
        .with_tooltip("TwinDesk: Not connected")
        .with_icon(icon)
        .with_menu(Box::new(Menu::new()))
        .with_menu_on_left_click(false)
        .build()
        .map_err(|e| e.to_string())
}

// Allow dead code for helper kept for future pages.
#[allow(dead_code)]
fn _unused(p: &Palette) -> Color32 { p.card }


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_folder_files_recursively_with_cap() {
        let dir = std::env::temp_dir().join(format!("tdn-folder-{}", now_ms()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("b.txt"), b"b").unwrap();
        std::fs::write(dir.join("a.txt"), b"a").unwrap();
        std::fs::write(dir.join("sub").join("c.txt"), b"c").unwrap();
        let mut out = Vec::new();
        TwinDeskApp::collect_folder_files(&dir, &mut out, 200);
        let names: Vec<String> = out.iter().map(|p| p.file_name().unwrap().to_string_lossy().to_string()).collect();
        assert_eq!(names, vec!["a.txt", "b.txt", "c.txt"]);
        let mut capped = Vec::new();
        TwinDeskApp::collect_folder_files(&dir, &mut capped, 2);
        assert_eq!(capped.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
