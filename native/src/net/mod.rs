// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Native-to-native LAN protocol v1: UDP discovery + plain TCP newline-JSON session.
// PROTOTYPE ONLY: no TLS, no certificate pinning. Use on trusted LANs for testing.
pub mod api;
pub mod phone_hub;
pub mod tls;
pub mod udp_lane;
pub mod upstream;
pub mod web;

use crate::events::{AppEvent, NetEvent};
use crate::model::{new_id, now_ms, Peer};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const DISCOVERY_MAGIC: &str = "TWINDESK_NATIVE_DISCOVER_V1";
pub const PROTOCOL_VERSION: &str = "twindesk-native/1";
const CHUNK: usize = 128 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Announce {
    pub magic: String,
    pub id: String,
    pub name: String,
    pub platform: String,
    pub version: String,
    pub tcp_port: u16,
    pub pairing: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DriveEntry {
    pub path: String,
    pub size: u64,
    pub mtime: u64,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct DriveIndex {
    #[serde(default)]
    files: HashMap<String, u64>,
    #[serde(default)]
    tombstones: Vec<DriveEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Wire {
    Hello { device_id: String, name: String, platform: String, version: String, tcp_port: u16 },
    HelloAck { device_id: String, name: String, platform: String, version: String, tcp_port: u16, paired: bool, pairing: bool },
    PairReq { code: String, device_id: String, name: String, tcp_port: u16 },
    PairOk { device_id: String, name: String, tcp_port: u16 },
    PairErr { reason: String },
    Clip { text: String },
    ClipImage { width: u32, height: u32, png: String },
    ScreenFrame { width: u32, height: u32, png: String },
    /// One H.264 access unit (Annex-B, hex) of the shared screen stream.
    VideoFrame { width: u32, height: u32, key: bool, pts_ms: u64, data: String, #[serde(default)] codec: String },
    /// One Opus packet (48 kHz stereo, 20 ms, hex) of the shared computer sound.
    AudioFrame { data: String },
    RemoteInput { kind: String, x: f32, y: f32, value: String },
    Rezume { kind: String, value: String, title: String },
    Notify { kind: String, title: String, body: String },
    Pointer { x: f32, y: f32 },
    DriveManifest { entries: Vec<DriveEntry>, reply: bool },
    DriveRequest { path: String },
    DriveFileStart { path: String, size: u64, mtime: u64 },
    DriveFileChunk { data: String },
    DriveFileEnd,
    Drop { text: String },
    TerminalReq { id: String, command: String },
    TerminalRes { id: String, command: String, ok: bool, output: String, code: i32 },
    MeshPower { id: String, action: String },
    MeshPowerRes { id: String, ok: bool, message: String },
    FileStart { id: String, name: String, size: u64 },
    FileChunk { id: String, data: String },
    FileEnd { id: String },
    /// Receiver's answer to FileStart: how many bytes of this file it already has (0 = fresh).
    FileResume { id: String, offset: u64 },
    Ping,
    Pong,
    Bye,
}

#[derive(Clone, Debug)]
pub struct DiscoveredPeer {
    pub id: String,
    pub name: String,
    pub address: String,
    pub tcp_port: u16,
    pub platform: String,
    pub pairing: bool,
    pub last_seen: Instant,
}

#[derive(Clone, Debug)]
pub struct ActivePeer {
    pub id: String,
    pub name: String,
    pub address: String,
    pub since: Instant,
}

/// Resolve which active peer a channel should use: the channel's chosen peer if it is
/// still connected, otherwise the global target, otherwise the first (primary) link.
pub fn resolve_route<'a>(actives: &'a [ActivePeer], chosen: &str, global: Option<&str>) -> Option<&'a ActivePeer> {
    if !chosen.is_empty() {
        if let Some(a) = actives.iter().find(|a| a.id == chosen) {
            return Some(a);
        }
    }
    if let Some(g) = global {
        if !g.is_empty() {
            if let Some(a) = actives.iter().find(|a| a.id == g) {
                return Some(a);
            }
        }
    }
    actives.first()
}

pub struct NetShared {
    pub paired: Vec<Peer>,
    pub discovered: HashMap<String, DiscoveredPeer>,
    pub actives: Vec<ActivePeer>,
    pub pairing_code: Option<String>,
    pub tcp_port: u16,
    pub udp_port: u16,
    pub discovery_enabled: bool,
    pub discovery_error: Option<String>,
    pub bind_error: Option<String>,
    pub allow_remote_terminal: bool,
    pub allow_remote_control: bool,
    pub allow_mesh_manager: bool,
    pub rezume_enabled: bool,
    pub drive_dir: PathBuf,
    pub device_name: String,
    pub received_dir: PathBuf,
}

pub struct NetStart {
    pub device_id: String,
    pub device_name: String,
    pub tcp_port: u16,
    pub udp_port: u16,
    pub discovery_enabled: bool,
    pub pairing_code: Option<String>,
    pub paired: Vec<Peer>,
    pub received_dir: PathBuf,
    pub allow_remote_terminal: bool,
    pub allow_remote_control: bool,
    pub rezume_enabled: bool,
    pub drive_dir: PathBuf,
    pub data_dir: PathBuf,
}

type Writer = Arc<Mutex<tls::ConnStream>>;

struct Ctx {
    shared: Arc<Mutex<NetShared>>,
    writers: Arc<Mutex<HashMap<String, Writer>>>,
    events: Sender<AppEvent>,
    ctx: egui::Context,
    own_id: String,
    own_name: String,
    own_port: u16,
    tls: Arc<tls::Identity>,
    cancel: Arc<Mutex<HashMap<String, bool>>>,
    /// Resume offsets reported by receivers (keyed by transfer id).
    resume: Arc<Mutex<HashMap<String, u64>>>,
}

impl Ctx {
    fn emit(&self, ev: NetEvent) {
        let _ = self.events.send(AppEvent::Net(ev));
        self.ctx.request_repaint();
    }

    fn send_wire(&self, msg: &Wire) -> Result<(), String> {
        let primary = { self.shared.lock().unwrap().actives.first().map(|a| a.id.clone()) };
        match primary {
            Some(id) => self.send_wire_to(&id, msg),
            None => Err("Not connected".into()),
        }
    }

    fn send_wire_to(&self, peer_id: &str, msg: &Wire) -> Result<(), String> {
        let w = { self.writers.lock().unwrap().get(peer_id).cloned() };
        match w {
            Some(w) => {
                let mut s = w.lock().unwrap();
                send_line(&mut s, msg)
            }
            None => Err("Not connected".into()),
        }
    }

    fn send_wire_target(&self, target: &Option<String>, msg: &Wire) -> Result<(), String> {
        match target {
            Some(id) => self.send_wire_to(id, msg),
            None => self.send_wire(msg),
        }
    }

    /// Broadcast a message to every connected peer; returns Ok if at least one write succeeded.
    fn send_wire_all(&self, msg: &Wire) -> Result<(), String> {
        let writers: Vec<Writer> = { self.writers.lock().unwrap().values().cloned().collect() };
        if writers.is_empty() { return Err("Not connected".into()); }
        let mut ok = false;
        let mut last = String::new();
        for w in writers {
            let mut s = w.lock().unwrap();
            match send_line(&mut s, msg) {
                Ok(_) => ok = true,
                Err(e) => last = e,
            }
        }
        if ok { Ok(()) } else { Err(last) }
    }

    fn set_active(&self, peer: &Peer, address: &str, writer: &Writer) {
        self.writers.lock().unwrap().insert(peer.id.clone(), writer.clone());
        {
            let mut sh = self.shared.lock().unwrap();
            let ap = ActivePeer { id: peer.id.clone(), name: peer.name.clone(), address: address.to_string(), since: Instant::now() };
            if let Some(existing) = sh.actives.iter_mut().find(|a| a.id == peer.id) {
                *existing = ap;
            } else {
                sh.actives.push(ap);
            }
        }
        self.emit(NetEvent::Connected { peer_id: peer.id.clone(), name: peer.name.clone(), address: address.to_string() });
    }

    fn clear_active(&self, peer_id: &str, reason: &str) {
        self.writers.lock().unwrap().remove(peer_id);
        let was = {
            let mut sh = self.shared.lock().unwrap();
            let before = sh.actives.len();
            sh.actives.retain(|a| a.id != peer_id);
            sh.actives.len() != before
        };
        if was {
            self.emit(NetEvent::Disconnected { peer_id: peer_id.to_string(), reason: reason.to_string() });
        }
    }

    fn upsert_paired(&self, peer: Peer) {
        {
            let mut sh = self.shared.lock().unwrap();
            if let Some(p) = sh.paired.iter_mut().find(|p| p.id == peer.id) {
                *p = peer.clone();
            } else {
                sh.paired.push(peer.clone());
            }
        }
        self.emit(NetEvent::Paired(peer));
    }
}

#[derive(Clone)]
pub struct NetHandle {
    ctx: Arc<Ctx>,
}

impl NetHandle {
    pub fn start(cfg: NetStart, events: Sender<AppEvent>, ctx: egui::Context) -> Result<Self, String> {
        let (listener, actual_port, bind_error) = match TcpListener::bind(("0.0.0.0", cfg.tcp_port)) {
            Ok(l) => (l, cfg.tcp_port, None),
            Err(e) => {
                let l = TcpListener::bind(("0.0.0.0", 0)).map_err(|e2| format!("Cannot open any TCP port: {e2}"))?;
                let p = l.local_addr().map(|a| a.port()).unwrap_or(0);
                let msg = format!("TCP port {} is already in use ({e}); listening on {p} instead", cfg.tcp_port);
                (l, p, Some(msg))
            }
        };
        let cfg_tcp_port = actual_port;
        let udp = UdpSocket::bind(("0.0.0.0", cfg.udp_port)).ok();
        let discovery_error = if udp.is_none() {
            Some(format!("UDP port {} is already in use; discovery is off (connect by address instead)", cfg.udp_port))
        } else {
            None
        };
        let shared = Arc::new(Mutex::new(NetShared {
            paired: cfg.paired,
            discovered: HashMap::new(),
            actives: Vec::new(),
            pairing_code: cfg.pairing_code,
            tcp_port: cfg_tcp_port,
            udp_port: cfg.udp_port,
            discovery_enabled: cfg.discovery_enabled,
            discovery_error,
            bind_error,
            allow_remote_terminal: cfg.allow_remote_terminal,
            allow_remote_control: cfg.allow_remote_control,
            allow_mesh_manager: false,
            rezume_enabled: cfg.rezume_enabled,
            drive_dir: cfg.drive_dir,
            device_name: cfg.device_name.clone(),
            received_dir: cfg.received_dir,
        }));
        let tls_identity = Arc::new(tls::Identity::load_or_create(&cfg.data_dir)?);
        let ctx_arc = Arc::new(Ctx {
            shared,
            writers: Arc::new(Mutex::new(HashMap::new())),
            events,
            ctx,
            own_id: cfg.device_id,
            own_name: cfg.device_name,
            own_port: cfg_tcp_port,
            tls: tls_identity,
            cancel: Arc::new(Mutex::new(HashMap::new())),
            resume: Arc::new(Mutex::new(HashMap::new())),
        });
        let handle = Self { ctx: ctx_arc.clone() };

        // TCP accept loop
        {
            let c = ctx_arc.clone();
            thread::Builder::new().name("td-tcp-accept".into()).spawn(move || {
                for stream in listener.incoming() {
                    match stream {
                        Ok(s) => {
                            let c2 = c.clone();
                            thread::spawn(move || {
                                let _ = s.set_nodelay(true);
                                let _ = s.set_read_timeout(Some(Duration::from_secs(120)));
                                handle_connection(c2, s, false, None, None);
                            });
                        }
                        Err(e) => {
                            c.emit(NetEvent::Error(format!("TCP accept failed: {e}")));
                            thread::sleep(Duration::from_millis(300));
                        }
                    }
                }
            }).map_err(|e| e.to_string())?;
        }
        // UDP discovery loop
        if let Some(sock) = udp {
            let c = ctx_arc.clone();
            thread::Builder::new().name("td-discovery".into()).spawn(move || discovery_loop(c, sock))
                .map_err(|e| e.to_string())?;
        }
        Ok(handle)
    }

    pub fn paired(&self) -> Vec<Peer> { self.ctx.shared.lock().unwrap().paired.clone() }
    pub fn discovered(&self) -> Vec<DiscoveredPeer> {
        let now = Instant::now();
        let mut v: Vec<_> = self.ctx.shared.lock().unwrap().discovered.values()
            .filter(|d| now.duration_since(d.last_seen) < Duration::from_secs(10)).cloned().collect();
        v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        v
    }
    pub fn active(&self) -> Option<ActivePeer> { self.ctx.shared.lock().unwrap().actives.first().cloned() }
    pub fn actives(&self) -> Vec<ActivePeer> { self.ctx.shared.lock().unwrap().actives.clone() }
    pub fn pairing_code(&self) -> Option<String> { self.ctx.shared.lock().unwrap().pairing_code.clone() }
    pub fn discovery_error(&self) -> Option<String> { self.ctx.shared.lock().unwrap().discovery_error.clone() }
    pub fn bind_error(&self) -> Option<String> { self.ctx.shared.lock().unwrap().bind_error.clone() }
    pub fn own_port(&self) -> u16 { self.ctx.shared.lock().unwrap().tcp_port }
    pub fn set_pairing(&self, code: Option<String>) { self.ctx.shared.lock().unwrap().pairing_code = code; }
    pub fn set_discovery(&self, on: bool) { self.ctx.shared.lock().unwrap().discovery_enabled = on; }
    pub fn set_allow_remote_terminal(&self, on: bool) { self.ctx.shared.lock().unwrap().allow_remote_terminal = on; }
    pub fn set_allow_remote_control(&self, on: bool) { self.ctx.shared.lock().unwrap().allow_remote_control = on; }
    pub fn set_allow_mesh_manager(&self, on: bool) { self.ctx.shared.lock().unwrap().allow_mesh_manager = on; }

    /// Ask a connected computer to lock, sleep, restart or shut down. Returns the request id when sent.
    pub fn send_mesh_power(&self, peer_id: &str, action: &str) -> Option<String> {
        let id = new_id("mp");
        if self.ctx.send_wire_to(peer_id, &Wire::MeshPower { id: id.clone(), action: action.to_string() }).is_ok() { Some(id) } else { None }
    }
    pub fn set_rezume_enabled(&self, on: bool) { self.ctx.shared.lock().unwrap().rezume_enabled = on; }
    pub fn set_drive_dir(&self, dir: PathBuf) { self.ctx.shared.lock().unwrap().drive_dir = dir; }

    /// Start a two-way Drive sync: send our manifest; the peer replies with its own and requests missing/newer files.
    pub fn start_drive_sync(&self) -> Result<(), String> {
        self.start_drive_sync_to(None)
    }

    /// Drive sync to a specific active peer (None = primary).
    pub fn start_drive_sync_to(&self, target: Option<String>) -> Result<(), String> {
        let dir = self.ctx.shared.lock().unwrap().drive_dir.clone();
        if dir.as_os_str().is_empty() || !dir.is_dir() {
            return Err("Choose an existing Drive folder first".into());
        }
        let entries = scan_drive(&dir);
        self.ctx.send_wire_target(&target, &Wire::DriveManifest { entries, reply: false })?;
        Ok(())
    }
    #[allow(dead_code)]
    pub fn allow_remote_terminal(&self) -> bool { self.ctx.shared.lock().unwrap().allow_remote_terminal }
    pub fn set_received_dir(&self, dir: PathBuf) { self.ctx.shared.lock().unwrap().received_dir = dir; }
    #[allow(dead_code)]
    pub fn is_paired(&self, id: &str) -> bool { self.ctx.shared.lock().unwrap().paired.iter().any(|p| p.id == id) }

    pub fn forget(&self, id: &str) -> Vec<Peer> {
        let list = {
            let mut sh = self.ctx.shared.lock().unwrap();
            sh.paired.retain(|p| p.id != id);
            sh.paired.clone()
        };
        if self.actives().iter().any(|a| a.id == id) {
            self.disconnect_peer(id);
        }
        list
    }

    pub fn connect(&self, address: &str, code: Option<String>) {
        let c = self.ctx.clone();
        let addr = address.trim().to_string();
        let port = self.ctx.shared.lock().unwrap().tcp_port;
        thread::spawn(move || {
            let endpoint = normalize_endpoint(&addr, port);
            let sock: SocketAddr = match endpoint.parse() {
                Ok(a) => a,
                Err(_) => {
                    // try DNS resolution
                    use std::net::ToSocketAddrs;
                    match endpoint.to_socket_addrs().ok().and_then(|mut it| it.next()) {
                        Some(a) => a,
                        None => {
                            c.emit(NetEvent::PairingResult { ok: false, message: format!("'{endpoint}' is not a valid address") });
                            return;
                        }
                    }
                }
            };
            let stream = match TcpStream::connect_timeout(&sock, Duration::from_secs(4)) {
                Ok(s) => s,
                Err(e) => {
                    c.emit(NetEvent::PairingResult { ok: false, message: format!("Cannot reach {endpoint}: {e}. Is TwinDesk Native running there?") });
                    return;
                }
            };
            let _ = stream.set_nodelay(true);
            let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
            let pinned = {
                let sh = c.shared.lock().unwrap();
                sh.paired.iter().find(|p| p.endpoint() == endpoint).and_then(|p| {
                    if p.cert_fp.is_empty() { None } else { hex_decode(&p.cert_fp).ok() }
                })
            };
            handle_connection(c, stream, true, code.filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_string()), pinned);
        });
    }

    pub fn disconnect(&self) {
        if let Some(a) = self.active() {
            self.disconnect_peer(&a.id);
        }
    }

    pub fn disconnect_peer(&self, peer_id: &str) {
        let _ = self.ctx.send_wire_to(peer_id, &Wire::Bye);
        self.ctx.clear_active(peer_id, "Disconnected");
    }

    pub fn send_clip(&self, text: &str) -> bool {
        self.ctx.send_wire_all(&Wire::Clip { text: text.to_string() }).is_ok()
    }

    pub fn send_drop(&self, text: &str) -> bool {
        self.ctx.send_wire_all(&Wire::Drop { text: text.to_string() }).is_ok()
    }

    /// Broadcast this computer's normalised cursor position to every connected peer (pointer map).
    pub fn send_pointer(&self, x: f32, y: f32) -> bool {
        self.ctx.send_wire_all(&Wire::Pointer { x: x.clamp(0.0, 1.0), y: y.clamp(0.0, 1.0) }).is_ok()
    }

    /// Share a notification with every connected peer (one notification pool across the mesh).
    pub fn send_notify(&self, title: &str, body: &str, kind: &str) -> bool {
        self.ctx.send_wire_all(&Wire::Notify { kind: kind.to_string(), title: title.chars().take(200).collect(), body: body.chars().take(1000).collect() }).is_ok()
    }

    pub fn send_clip_image(&self, width: usize, height: usize, png: &[u8]) -> bool {
        self.ctx.send_wire_all(&Wire::ClipImage { width: width as u32, height: height as u32, png: hex_encode(png) }).is_ok()
    }

    /// Send one screen-preview frame (PNG) to the connected peer. Returns false when not connected.
    pub fn send_screen_frame(&self, width: usize, height: usize, png: &[u8]) -> bool {
        self.ctx.send_wire_all(&Wire::ScreenFrame { width: width as u32, height: height as u32, png: hex_encode(png) }).is_ok()
    }

    /// Send one access unit of the shared screen stream ("h264" or "h265"). Returns false when not connected.
    pub fn send_video_frame(&self, width: usize, height: usize, key: bool, pts_ms: u64, data: &[u8], codec: &str) -> bool {
        self.ctx.send_wire_all(&Wire::VideoFrame { width: width as u32, height: height as u32, key, pts_ms, data: hex_encode(data), codec: codec.to_string() }).is_ok()
    }

    /// Send one Opus packet of this computer's shared sound. Returns false when not connected.
    pub fn send_audio_frame(&self, packet: &[u8]) -> bool {
        self.ctx.send_wire_all(&Wire::AudioFrame { data: hex_encode(packet) }).is_ok()
    }

    /// Offer what this computer is doing (link, file or window title) to the connected peer via ReZume.
    pub fn send_rezume(&self, kind: &str, value: &str, title: &str) -> bool {
        self.ctx.send_wire_all(&Wire::Rezume { kind: kind.to_string(), value: value.to_string(), title: title.to_string() }).is_ok()
    }

    /// Send a remote mouse/text input event to the connected peer (only honoured if the peer allowed remote control).
    pub fn send_remote_input(&self, kind: &str, x: f32, y: f32, value: &str) -> bool {
        self.ctx.send_wire(&Wire::RemoteInput { kind: kind.to_string(), x, y, value: value.to_string() }).is_ok()
    }

    pub fn send_remote_input_to(&self, peer_id: &str, kind: &str, x: f32, y: f32, value: &str) -> bool {
        self.ctx.send_wire_to(peer_id, &Wire::RemoteInput { kind: kind.to_string(), x, y, value: value.to_string() }).is_ok()
    }

    /// Ask the connected peer to run a shell command there. The reply arrives as NetEvent::TerminalResult.
    pub fn run_remote(&self, command: &str) -> bool {
        self.ctx.send_wire(&Wire::TerminalReq { id: new_id("t"), command: command.to_string() }).is_ok()
    }

    pub fn run_remote_to(&self, peer_id: &str, command: &str) -> bool {
        self.ctx.send_wire_to(peer_id, &Wire::TerminalReq { id: new_id("t"), command: command.to_string() }).is_ok()
    }

    pub fn cancel_file(&self, id: &str) {
        self.ctx.cancel.lock().unwrap().insert(id.to_string(), true);
    }

    pub fn send_file(&self, id: String, path: PathBuf) {
        self.send_file_to(None, id, path);
    }

    pub fn send_file_to(&self, target: Option<String>, id: String, path: PathBuf) {
        let c = self.ctx.clone();
        if self.active().is_none() || target.as_ref().map(|t| !self.actives().iter().any(|a| &a.id == t)).unwrap_or(false) {
            c.emit(NetEvent::FileDone { id, name: file_name(&path), path: String::new(), outgoing: true, error: Some("No device connected".into()) });
            return;
        }
        c.cancel.lock().unwrap().remove(&id);
        thread::spawn(move || {
            let name = file_name(&path);
            let total = match fs::metadata(&path) {
                Ok(m) => m.len(),
                Err(e) => {
                    c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: Some(format!("Cannot read file: {e}")) });
                    return;
                }
            };
            let mut file = match File::open(&path) {
                Ok(f) => f,
                Err(e) => {
                    c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: Some(format!("Cannot open file: {e}")) });
                    return;
                }
            };
            if let Err(e) = c.send_wire_target(&target, &Wire::FileStart { id: id.clone(), name: name.clone(), size: total }) {
                c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: Some(e) });
                return;
            }
            // Resumable transfers: the receiver answers FileStart with the number of bytes it already has
            // (0 for a new file, or the size of its .part file). Wait briefly, then skip those bytes.
            let mut start_at: u64 = 0;
            for _ in 0..40 {
                if let Some(off) = c.resume.lock().unwrap().remove(&id) {
                    if off <= total { start_at = off; }
                    break;
                }
                thread::sleep(std::time::Duration::from_millis(25));
            }
            if start_at > 0 && file.seek(SeekFrom::Start(start_at)).is_err() {
                c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: Some("Cannot seek for resume".into()) });
                return;
            }
            let mut buf = vec![0u8; CHUNK];
            let mut sent: u64 = start_at;
            let mut chunks = 0u32;
            if start_at > 0 {
                c.emit(NetEvent::FileProgress { id: id.clone(), received: sent, total, outgoing: true });
            }
            loop {
                if c.cancel.lock().unwrap().get(&id).copied().unwrap_or(false) {
                    let _ = c.send_wire_target(&target, &Wire::FileEnd { id: id.clone() });
                    c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: Some("Canceled".into()) });
                    return;
                }
                let n = match file.read(&mut buf) {
                    Ok(n) => n,
                    Err(e) => {
                        c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: Some(format!("Read error: {e}")) });
                        return;
                    }
                };
                if n == 0 { break; }
                let data = hex_encode(&buf[..n]);
                if let Err(e) = c.send_wire_target(&target, &Wire::FileChunk { id: id.clone(), data }) {
                    c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: Some(e) });
                    return;
                }
                sent += n as u64;
                chunks += 1;
                if chunks % 4 == 0 || sent >= total {
                    c.emit(NetEvent::FileProgress { id: id.clone(), received: sent, total, outgoing: true });
                }
            }
            let _ = c.send_wire_target(&target, &Wire::FileEnd { id: id.clone() });
            c.cancel.lock().unwrap().remove(&id);
            c.emit(NetEvent::FileDone { id, name, path: String::new(), outgoing: true, error: None });
        });
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into())
}

fn normalize_endpoint(addr: &str, default_port: u16) -> String {
    let a = addr.trim().trim_start_matches("tcp://");
    if a.contains(':') {
        // IPv6 in brackets is not handled in v0.1
        a.to_string()
    } else {
        format!("{a}:{default_port}")
    }
}

fn send_line(stream: &mut tls::ConnStream, msg: &Wire) -> Result<(), String> {
    let mut s = serde_json::to_string(msg).map_err(|e| e.to_string())?;
    s.push('\n');
    stream.write_all(s.as_bytes()).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())
}

/// Read one newline-delimited JSON message during the handshake (blocking socket timeout).
fn read_wire_sync(stream: &mut tls::ConnStream) -> Result<Wire, String> {
    let mut line: Vec<u8> = Vec::new();
    let mut b = [0u8; 1];
    loop {
        match stream.read(&mut b) {
            Ok(0) => return Err("Connection closed".into()),
            Ok(_) => {
                if b[0] == b'\n' {
                    break;
                }
                line.push(b[0]);
                if line.len() > 24 * 1024 * 1024 {
                    return Err("Handshake message too large".into());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    let text = String::from_utf8_lossy(&line);
    serde_json::from_str(text.trim()).map_err(|e| format!("Bad message: {e}"))
}

/// Read the next newline-delimited JSON message from a TLS stream shared with the writer.
/// Uses a short socket read timeout so the writer can interleave frames without blocking.
fn read_wire_tls(stream: &Writer, buf: &mut Vec<u8>) -> Result<Wire, String> {
    let mut chunk = [0u8; 8192];
    loop {
        if let Some(pos) = buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = buf.drain(..=pos).collect();
            let text = String::from_utf8_lossy(&line);
            let t = text.trim();
            if t.is_empty() {
                continue;
            }
            return serde_json::from_str(t).map_err(|e| format!("Bad message: {e}"));
        }
        let res = {
            let mut g = stream.lock().unwrap();
            g.read(&mut chunk)
        };
        match res {
            Ok(0) => return Err("Connection closed".into()),
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > 32 * 1024 * 1024 {
                    return Err("Message too large".into());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => continue,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
}

fn discovery_loop(c: Arc<Ctx>, sock: UdpSocket) {
    let _ = sock.set_broadcast(true);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(400)));
    let mut last_announce = Instant::now() - Duration::from_secs(10);
    let mut buf = [0u8; 2048];
    loop {
        let (enabled, udp_port) = {
            let sh = c.shared.lock().unwrap();
            (sh.discovery_enabled, sh.udp_port)
        };
        if enabled && last_announce.elapsed() >= Duration::from_secs(2) {
            let pairing = c.shared.lock().unwrap().pairing_code.is_some();
            let msg = Announce {
                magic: DISCOVERY_MAGIC.into(),
                id: c.own_id.clone(),
                name: c.own_name.clone(),
                platform: std::env::consts::OS.into(),
                version: PROTOCOL_VERSION.into(),
                tcp_port: c.own_port,
                pairing,
            };
            if let Ok(json) = serde_json::to_vec(&msg) {
                let _ = sock.send_to(&json, ("255.255.255.255", udp_port));
                let _ = sock.send_to(&json, ("127.0.0.1", udp_port));
            }
            last_announce = Instant::now();
        }
        match sock.recv_from(&mut buf) {
            Ok((n, from)) => {
                if let Ok(a) = serde_json::from_slice::<Announce>(&buf[..n]) {
                    if a.magic != DISCOVERY_MAGIC || a.id == c.own_id {
                        continue;
                    }
                    let is_new = {
                        let mut sh = c.shared.lock().unwrap();
                        let is_new = !sh.discovered.contains_key(&a.id);
                        sh.discovered.insert(a.id.clone(), DiscoveredPeer {
                            id: a.id,
                            name: a.name,
                            address: from.ip().to_string(),
                            tcp_port: a.tcp_port,
                            platform: a.platform,
                            pairing: a.pairing,
                            last_seen: Instant::now(),
                        });
                        is_new
                    };
                    if is_new {
                        c.emit(NetEvent::PeerFound);
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {}
            Err(_) => thread::sleep(Duration::from_millis(200)),
        }
    }
}

fn handle_connection(c: Arc<Ctx>, tcp: TcpStream, outgoing: bool, code: Option<String>, pinned: Option<Vec<u8>>) {
    let remote_ip = tcp.peer_addr().map(|a| a.ip().to_string()).unwrap_or_else(|_| "?".into());
    let (mut stream, seen_fp) = if outgoing {
        match tls::connect(tcp, pinned) {
            Ok((s, fp)) => (s, fp),
            Err(e) => { c.emit(NetEvent::PairingResult { ok: false, message: e }); return; }
        }
    } else {
        match tls::accept(&c.tls, tcp) {
            Ok(s) => (s, Vec::new()),
            Err(e) => { c.emit(NetEvent::Error(e)); return; }
        }
    };
    let seen_fp_hex = tls::fp_hex(&seen_fp);
    let hello = Wire::Hello {
        device_id: c.own_id.clone(),
        name: c.own_name.clone(),
        platform: std::env::consts::OS.into(),
        version: PROTOCOL_VERSION.into(),
        tcp_port: c.own_port,
    };

    if outgoing {
        if let Err(e) = send_line(&mut stream, &hello) {
            c.emit(NetEvent::PairingResult { ok: false, message: format!("Handshake failed: {e}") });
            return;
        }
        let ack = match read_wire_sync(&mut stream) {
            Ok(w) => w,
            Err(e) => { c.emit(NetEvent::PairingResult { ok: false, message: format!("No answer from device: {e}") }); return; }
        };
        let (rid, rname, rport, rpaired, rpairing) = match ack {
            Wire::HelloAck { device_id, name, tcp_port, paired, pairing, .. } => (device_id, name, tcp_port, paired, pairing),
            Wire::PairErr { reason } => { c.emit(NetEvent::PairingResult { ok: false, message: reason }); return; }
            _ => { c.emit(NetEvent::PairingResult { ok: false, message: "Unexpected handshake reply".into() }); return; }
        };
        let known = c.shared.lock().unwrap().paired.iter().find(|p| p.id == rid).cloned();
        if rpaired || known.is_some() {
            let mut p = known.unwrap_or(Peer { id: rid.clone(), name: rname.clone(), address: String::new(), tcp_port: rport, platform: String::new(), paired_at: now_ms(), last_seen: now_ms(), cert_fp: seen_fp_hex.clone() });
            p.name = rname;
            p.address = remote_ip.clone();
            p.tcp_port = rport;
            p.last_seen = now_ms();
            if !seen_fp_hex.is_empty() { p.cert_fp = seen_fp_hex.clone(); }
            c.upsert_paired(p.clone());
            let writer = Arc::new(Mutex::new(stream));
            c.set_active(&p, &format!("{remote_ip}:{rport}"), &writer);
            c.emit(NetEvent::PairingResult { ok: true, message: format!("Connected to {}", p.name) });
            read_loop(c, writer, p.id);
        } else if rpairing {
            let code = match code {
                Some(c0) => c0,
                None => { c.emit(NetEvent::PairingResult { ok: false, message: "This device is in pairing mode. Enter its 6-digit code.".into() }); return; }
            };
            if let Err(e) = send_line(&mut stream, &Wire::PairReq { code, device_id: c.own_id.clone(), name: c.own_name.clone(), tcp_port: c.own_port }) {
                c.emit(NetEvent::PairingResult { ok: false, message: e });
                return;
            }
            match read_wire_sync(&mut stream) {
                Ok(Wire::PairOk { device_id, name, tcp_port }) => {
                    let p = Peer { id: device_id, name, address: remote_ip.clone(), tcp_port, platform: String::new(), paired_at: now_ms(), last_seen: now_ms(), cert_fp: seen_fp_hex.clone() };
                    c.upsert_paired(p.clone());
                    let writer = Arc::new(Mutex::new(stream));
                    c.set_active(&p, &format!("{remote_ip}:{tcp_port}"), &writer);
                    c.emit(NetEvent::PairingResult { ok: true, message: format!("Paired with {}", p.name) });
                    read_loop(c, writer, p.id);
                }
                Ok(Wire::PairErr { reason }) => c.emit(NetEvent::PairingResult { ok: false, message: reason }),
                Ok(_) => c.emit(NetEvent::PairingResult { ok: false, message: "Unexpected pairing reply".into() }),
                Err(e) => c.emit(NetEvent::PairingResult { ok: false, message: format!("Pairing failed: {e}") }),
            }
        } else {
            c.emit(NetEvent::PairingResult { ok: false, message: "This device is not accepting pairing. Turn on 'Allow pairing' there first.".into() });
        }
    } else {
        // Incoming: expect Hello
        let hello_msg = match read_wire_sync(&mut stream) {
            Ok(w) => w,
            Err(_) => return,
        };
        let (did, dname, dport) = match hello_msg {
            Wire::Hello { device_id, name, tcp_port, .. } => (device_id, name, tcp_port),
            _ => { let _ = send_line(&mut stream, &Wire::PairErr { reason: "Expected hello".into() }); return; }
        };
        if did == c.own_id {
            return;
        }
        let known = c.shared.lock().unwrap().paired.iter().find(|p| p.id == did).cloned();
        let (pairing_code, pairing_on) = {
            let sh = c.shared.lock().unwrap();
            (sh.pairing_code.clone(), sh.pairing_code.is_some())
        };
        let ack = Wire::HelloAck {
            device_id: c.own_id.clone(),
            name: c.own_name.clone(),
            platform: std::env::consts::OS.into(),
            version: PROTOCOL_VERSION.into(),
            tcp_port: c.own_port,
            paired: known.is_some(),
            pairing: pairing_on,
        };
        if send_line(&mut stream, &ack).is_err() {
            return;
        }
        if let Some(mut p) = known {
            p.name = dname;
            p.address = remote_ip.clone();
            p.tcp_port = dport;
            p.last_seen = now_ms();
            c.upsert_paired(p.clone());
            let writer = Arc::new(Mutex::new(stream));
            c.set_active(&p, &format!("{remote_ip}:{dport}"), &writer);
            read_loop(c, writer, p.id);
        } else if let Some(expected) = pairing_code {
            match read_wire_sync(&mut stream) {
                Ok(Wire::PairReq { code, device_id, name, tcp_port }) => {
                    if device_id != did || code.trim() != expected {
                        let _ = send_line(&mut stream, &Wire::PairErr { reason: "That code is not right. Check the 6 digits on the other computer.".into() });
                        c.emit(NetEvent::PairingResult { ok: false, message: format!("Pairing failed for {name}: wrong code") });
                        return;
                    }
                    let p = Peer { id: did, name, address: remote_ip.clone(), tcp_port, platform: String::new(), paired_at: now_ms(), last_seen: now_ms(), cert_fp: String::new() };
                    let _ = send_line(&mut stream, &Wire::PairOk { device_id: c.own_id.clone(), name: c.own_name.clone(), tcp_port: c.own_port });
                    c.upsert_paired(p.clone());
                    let writer = Arc::new(Mutex::new(stream));
                    c.set_active(&p, &format!("{remote_ip}:{tcp_port}"), &writer);
                    c.emit(NetEvent::PairingResult { ok: true, message: format!("Paired with {}", p.name) });
                    read_loop(c, writer, p.id);
                }
                _ => { let _ = send_line(&mut stream, &Wire::PairErr { reason: "Pairing was canceled".into() }); }
            }
        } else {
            let _ = send_line(&mut stream, &Wire::PairErr { reason: "Not paired. Turn on 'Allow pairing' on this computer and try again.".into() });
        }
    }
}

fn read_loop(c: Arc<Ctx>, stream: Arc<Mutex<tls::ConnStream>>, peer_id: String) {
    let mut incoming: HashMap<String, (File, u64, u64, String)> = HashMap::new();
    let mut drive_in: Option<(File, u64, u64, String)> = None;
    let mut buf: Vec<u8> = Vec::new();
    let reason;
    loop {
        let msg = match read_wire_tls(&stream, &mut buf) {
            Ok(m) => m,
            Err(e) => { reason = e; break; }
        };
        match msg {
            Wire::Clip { text } => {
                let from = c.shared.lock().unwrap().actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
                c.emit(NetEvent::ClipReceived { from, text });
            }
            Wire::ClipImage { width, height, png } => {
                match hex_decode(&png) {
                    Ok(bytes) => {
                        let from = c.shared.lock().unwrap().actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
                        c.emit(NetEvent::ClipImageReceived { from, width: width as usize, height: height as usize, png: bytes });
                    }
                    Err(e) => c.emit(NetEvent::Error(format!("Bad clipboard image: {e}"))),
                }
            }
            Wire::ScreenFrame { width, height, png } => {
                match hex_decode(&png) {
                    Ok(bytes) => c.emit(NetEvent::ScreenFrameReceived { width: width as usize, height: height as usize, png: bytes }),
                    Err(e) => c.emit(NetEvent::Error(format!("Bad screen frame: {e}"))),
                }
            }
            Wire::VideoFrame { width, height, key, pts_ms, data, codec } => {
                match hex_decode(&data) {
                    Ok(bytes) => c.emit(NetEvent::VideoFrameReceived { width: width as usize, height: height as usize, key, pts_ms, data: bytes, codec }),
                    Err(e) => c.emit(NetEvent::Error(format!("Bad video frame: {e}"))),
                }
            }
            Wire::AudioFrame { data } => {
                match hex_decode(&data) {
                    Ok(bytes) => {
                        let from = c.shared.lock().unwrap().actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
                        c.emit(NetEvent::AudioFrameReceived { from, data: bytes });
                    }
                    Err(e) => c.emit(NetEvent::Error(format!("Bad audio frame: {e}"))),
                }
            }
            Wire::RemoteInput { kind, x, y, value } => {
                let allowed = c.shared.lock().unwrap().allow_remote_control;
                if allowed {
                    crate::platform::inject_remote_input(&kind, x, y, &value);
                }
            }
            Wire::Pointer { x, y } => {
                let from = c.shared.lock().unwrap().actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
                c.emit(NetEvent::PointerReceived { from, x, y });
            }
            Wire::Notify { kind, title, body } => {
                let from = c.shared.lock().unwrap().actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
                c.emit(NetEvent::NotifyReceived { from, kind, title, body });
            }
            Wire::Rezume { kind, value, title } => {
                let (enabled, from) = {
                    let sh = c.shared.lock().unwrap();
                    (sh.rezume_enabled, sh.actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into()))
                };
                if enabled {
                    c.emit(NetEvent::RezumeReceived { from, kind, value, title });
                }
            }
            Wire::DriveManifest { entries, reply } => {
                let dir = c.shared.lock().unwrap().drive_dir.clone();
                if dir.as_os_str().is_empty() || !dir.is_dir() {
                    // No Drive folder configured here: ignore the manifest.
                } else {
                    let local = scan_drive(&dir);
                    for e in &entries {
                        if e.deleted {
                            if let Some(target) = safe_drive_path(&dir, &e.path) {
                                if target.is_file() {
                                    let local_m = fs::metadata(&target).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                                    if local_m <= e.mtime {
                                        let trash = dir.join(".trash");
                                        let _ = fs::create_dir_all(&trash);
                                        let fname = target.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
                                        let dest = unique_path(&trash, &format!("{}_{}", e.mtime, fname));
                                        if fs::rename(&target, &dest).is_err() {
                                            if fs::copy(&target, &dest).is_ok() { let _ = fs::remove_file(&target); }
                                        } else {
                                            c.emit(NetEvent::DriveTrashed { path: e.path.clone() });
                                        }
                                    }
                                }
                            }
                            continue;
                        }
                        let need = match local.iter().find(|l| l.path == e.path && !l.deleted) {
                            None => true,
                            Some(l) => e.mtime > l.mtime || (e.mtime == l.mtime && e.size != l.size && e.size > l.size),
                        };
                        if need {
                            let _ = c.send_wire(&Wire::DriveRequest { path: e.path.clone() });
                        }
                    }
                    if !reply {
                        let _ = c.send_wire(&Wire::DriveManifest { entries: local, reply: true });
                    }
                }
            }
            Wire::DriveRequest { path } => {
                let dir = c.shared.lock().unwrap().drive_dir.clone();
                let target = match safe_drive_path(&dir, &path) { Some(t) if t.is_file() => t, _ => continue };
                let md = fs::metadata(&target).ok();
                let size = md.as_ref().map(|m| m.len()).unwrap_or(0);
                let mtime = md.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                let c2 = c.clone();
                thread::spawn(move || {
                    let mut f = match File::open(&target) { Ok(f) => f, Err(_) => return };
                    if c2.send_wire(&Wire::DriveFileStart { path: path.clone(), size, mtime }).is_err() { return; }
                    let mut buf = vec![0u8; CHUNK];
                    loop {
                        match f.read(&mut buf) {
                            Ok(0) => break,
                            Ok(n) => {
                                if c2.send_wire(&Wire::DriveFileChunk { data: hex_encode(&buf[..n]) }).is_err() { return; }
                            }
                            Err(_) => return,
                        }
                    }
                    let _ = c2.send_wire(&Wire::DriveFileEnd);
                });
            }
            Wire::DriveFileStart { path, size, mtime } => {
                let dir = c.shared.lock().unwrap().drive_dir.clone();
                if let Some(mut target) = safe_drive_path(&dir, &path) {
                    // Conflict guard: if the local file is newer than the incoming copy, keep both.
                    let mut final_rel = path.clone();
                    if target.exists() {
                        let local_m = fs::metadata(&target).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                        if mtime > 0 && local_m > mtime {
                            let fname = target.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
                            let conflict = unique_path(target.parent().unwrap_or(&dir), &format!("{fname} (conflict)"));
                            final_rel = conflict.strip_prefix(&dir).unwrap_or(&conflict).to_string_lossy().replace('\\', "/");
                            target = conflict;
                        }
                    }
                    if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
                    match OpenOptions::new().create(true).write(true).truncate(true).open(&target) {
                        Ok(f) => { drive_in = Some((f, 0, size, final_rel)); }
                        Err(e) => { drive_in = None; c.emit(NetEvent::Error(format!("Drive write failed: {e}"))); }
                    }
                } else {
                    drive_in = None;
                }
            }
            Wire::DriveFileChunk { data } => {
                if let Some((f, received, _total, _path)) = drive_in.as_mut() {
                    if let Ok(bytes) = hex_decode(&data) {
                        if f.write_all(&bytes).is_ok() { *received += bytes.len() as u64; }
                    }
                }
            }
            Wire::DriveFileEnd => {
                if let Some((mut f, received, total, path)) = drive_in.take() {
                    let _ = f.flush();
                    c.emit(NetEvent::DriveFileReceived { path, size: received, ok: received == total });
                }
            }
            Wire::Drop { text } => {
                let from = c.shared.lock().unwrap().actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
                c.emit(NetEvent::DropReceived { from, text });
            }
            Wire::TerminalReq { id, command } => {
                let allowed = c.shared.lock().unwrap().allow_remote_terminal;
                if !allowed {
                    let _ = c.send_wire(&Wire::TerminalRes { id, command, ok: false, output: "Remote terminal is turned off on this computer (Terminal → Allow remote commands).".into(), code: -1 });
                } else {
                    let c2 = c.clone();
                    thread::spawn(move || {
                        let (output, code) = crate::services::terminal::run_blocking(&command);
                        let _ = c2.send_wire(&Wire::TerminalRes { id, command, ok: true, output, code });
                    });
                }
            }
            Wire::MeshPower { id, action } => {
                let allowed = c.shared.lock().unwrap().allow_mesh_manager;
                let (ok, message) = if !allowed {
                    (false, "Mesh manager actions are switched off on this computer".to_string())
                } else if !crate::platform::is_power_action(&action) {
                    (false, format!("Unknown power action: {action}"))
                } else {
                    let from = c.shared.lock().unwrap().actives.iter().find(|a| a.id == peer_id).map(|a| a.name.clone()).unwrap_or_else(|| "peer".into());
                    c.emit(NetEvent::NotifyReceived { from: from.clone(), kind: "warn".into(), title: "Mesh manager".into(), body: format!("{from} asked this computer to {action}") });
                    match crate::platform::run_power_action(&action) {
                        Ok(_) => (true, format!("{action} requested")),
                        Err(e) => (false, e),
                    }
                };
                let _ = c.send_wire(&Wire::MeshPowerRes { id, ok, message });
            }
            Wire::MeshPowerRes { id, ok, message } => {
                c.emit(NetEvent::MeshPowerRes { id, ok, message });
            }
            Wire::TerminalRes { id: _, command, ok, output, code } => {
                c.emit(NetEvent::TerminalResult { command, output, code, ok });
            }
            Wire::Ping => { let _ = c.send_wire(&Wire::Pong); }
            Wire::Pong => {}
            Wire::FileStart { id, name, size } => {
                let dir = c.shared.lock().unwrap().received_dir.clone();
                let _ = fs::create_dir_all(&dir);
                // Resumable receive: data goes into "<name>.part" and is renamed to the final name when complete.
                // An existing partial with 0 < len < size is continued instead of starting over.
                let safe = file_name(Path::new(&name));
                let part = dir.join(format!("{safe}.part"));
                let existing = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                let resume_at = if existing > 0 && existing < size { existing } else { 0 };
                let opened = if resume_at > 0 {
                    OpenOptions::new().append(true).open(&part).map_err(|e| e.to_string())
                } else {
                    OpenOptions::new().create(true).write(true).truncate(true).open(&part).map_err(|e| e.to_string())
                };
                match opened {
                    Ok(f) => {
                        let pstr = part.to_string_lossy().to_string();
                        incoming.insert(id.clone(), (f, resume_at, size, pstr.clone()));
                        let _ = c.send_wire_to(&peer_id, &Wire::FileResume { id: id.clone(), offset: resume_at });
                        c.emit(NetEvent::FileIncoming { id, name: safe, size, path: pstr });
                    }
                    Err(e) => {
                        c.emit(NetEvent::FileDone { id, name: safe, path: String::new(), outgoing: false, error: Some(format!("Cannot create file: {e}")) });
                    }
                }
            }
            Wire::FileChunk { id, data } => {
                if let Some((f, received, total, path)) = incoming.get_mut(&id) {
                    let bytes = match hex_decode(&data) {
                        Ok(b) => b,
                        Err(e) => {
                            c.emit(NetEvent::FileDone { id: id.clone(), name: file_name(Path::new(path)), path: path.clone(), outgoing: false, error: Some(format!("Corrupt chunk: {e}")) });
                            incoming.remove(&id);
                            continue;
                        }
                    };
                    if let Err(e) = f.write_all(&bytes) {
                        c.emit(NetEvent::FileDone { id: id.clone(), name: file_name(Path::new(path)), path: path.clone(), outgoing: false, error: Some(format!("Write error: {e}")) });
                        incoming.remove(&id);
                        continue;
                    }
                    *received += bytes.len() as u64;
                    let (r, t) = (*received, *total);
                    c.emit(NetEvent::FileProgress { id: id.clone(), received: r, total: t, outgoing: false });
                }
            }
            Wire::FileEnd { id } => {
                if let Some((mut f, received, total, path)) = incoming.remove(&id) {
                    let _ = f.flush();
                    drop(f);
                    let part = PathBuf::from(&path);
                    let dir = part.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| c.shared.lock().unwrap().received_dir.clone());
                    let raw = path.strip_suffix(".part").unwrap_or(&path).to_string();
                    let name = file_name(Path::new(&raw));
                    if received >= total {
                        let dest = unique_path(&dir, &name);
                        match fs::rename(&part, &dest) {
                            Ok(_) => c.emit(NetEvent::FileDone { id, name, path: dest.to_string_lossy().to_string(), outgoing: false, error: None }),
                            Err(e) => c.emit(NetEvent::FileDone { id, name, path, outgoing: false, error: Some(format!("Cannot finalise file: {e}")) }),
                        }
                    } else {
                        // Keep the partial file so the next attempt resumes where this one stopped.
                        c.emit(NetEvent::FileDone { id, name, path, outgoing: false, error: Some(format!("Incomplete: got {} of {} bytes (partial kept for resume)", received, total)) });
                    }
                }
            }
            Wire::FileResume { id, offset } => {
                c.resume.lock().unwrap().insert(id, offset);
            }
            Wire::Bye => { reason = "The other device disconnected".into(); break; }
            Wire::Hello { .. } | Wire::HelloAck { .. } | Wire::PairReq { .. } | Wire::PairOk { .. } | Wire::PairErr { .. } => {}
        }
    }
    for (_, (_, received, _, path)) in incoming {
        // Empty partials are deleted; non-empty ones stay so the next attempt can resume from them.
        if received == 0 {
            let _ = fs::remove_file(&path);
        }
    }
    c.clear_active(&peer_id, &reason);
}

/// Relative paths of files in a Drive folder (max 500), with size and mtime seconds.
pub fn scan_drive(dir: &Path) -> Vec<DriveEntry> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<DriveEntry>, max: usize) {
        if out.len() >= max { return; }
        let rd = match fs::read_dir(dir) { Ok(r) => r, Err(_) => return };
        let mut items: Vec<_> = rd.flatten().collect();
        items.sort_by_key(|e| e.file_name());
        for e in items {
            if out.len() >= max { break; }
            let p = e.path();
            match e.file_type() {
                Ok(ft) if ft.is_dir() => {
                    if e.file_name().to_string_lossy().starts_with('.') { continue; }
                    walk(base, &p, out, max);
                }
                Ok(ft) if ft.is_file() => {
                    if let Ok(md) = e.metadata() {
                        let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                        let mtime = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                        out.push(DriveEntry { path: rel, size: md.len(), mtime, deleted: false });
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out, 500);
    // Tombstones: compare against the last index so deletions propagate once as `.trash` moves.
    let idx_path = dir.join(".tdn-drive-index.json");
    let mut idx: DriveIndex = fs::read_to_string(&idx_path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let current: HashMap<String, u64> = out.iter().map(|e| (e.path.clone(), e.mtime)).collect();
    let now = now_ms() as u64 / 1000;
    for prev in idx.files.keys() {
        if !current.contains_key(prev) && !idx.tombstones.iter().any(|t| &t.path == prev) {
            idx.tombstones.push(DriveEntry { path: prev.clone(), size: 0, mtime: now, deleted: true });
        }
    }
    // If a path exists again, drop its old tombstone.
    idx.tombstones.retain(|t| !current.contains_key(&t.path));
    idx.files = current;
    if let Ok(js) = serde_json::to_string(&idx) { let _ = fs::write(&idx_path, js); }
    for t in &idx.tombstones {
        if !out.iter().any(|e| e.path == t.path) { out.push(t.clone()); }
    }
    out
}

/// Resolve a relative Drive path safely under base (rejects absolute paths, drive letters and ..).
pub fn safe_drive_path(base: &Path, rel: &str) -> Option<PathBuf> {
    let r = rel.replace('\\', "/");
    if r.is_empty() || r.starts_with('/') || r.contains(':') { return None; }
    let mut out = base.to_path_buf();
    for part in r.split('/') {
        if part.is_empty() || part == "." { continue; }
        if part == ".." { return None; }
        out.push(part);
    }
    Some(out)
}

pub fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let safe: String = Path::new(name).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into())
        .chars().map(|ch| if ch.is_control() { '_' } else { ch }).collect();
    let safe = if safe.trim().is_empty() { "file".to_string() } else { safe };
    let mut p = dir.join(&safe);
    if !p.exists() {
        return p;
    }
    let path = Path::new(&safe);
    let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let ext = path.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    for i in 1..10000 {
        p = dir.join(format!("{stem} ({i}){ext}"));
        if !p.exists() {
            return p;
        }
    }
    dir.join(format!("{}-{}{}", stem, new_id("f"), ext))
}

pub fn hex_encode(data: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(data.len() * 2);
    for &b in data {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0xf) as usize] as char);
    }
    s
}

pub fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let bytes = s.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let val = |c: u8| -> Result<u8, String> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            b'A'..=b'F' => Ok(c - b'A' + 10),
            _ => Err("invalid hex digit".into()),
        }
    };
    for pair in bytes.chunks(2) {
        out.push((val(pair[0])? << 4) | val(pair[1])?);
    }
    Ok(out)
}

pub fn random_pairing_code() -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let c = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let t = now_ms() as u64;
    let mixed = t.wrapping_mul(6364136223846793005).wrapping_add(c.wrapping_mul(1442695040888963407));
    let h = (mixed ^ ((std::process::id() as u64) << 13)) % 900_000 + 100_000;
    format!("{h:06}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let data: Vec<u8> = (0u8..=255).collect();
        let enc = hex_encode(&data);
        assert_eq!(enc.len(), 512);
        assert_eq!(hex_decode(&enc).unwrap(), data);
        assert!(hex_decode("abc").is_err());
        assert!(hex_decode("zz").is_err());
    }

    #[test]
    fn wire_roundtrip() {
        let msgs = vec![
            Wire::Clip { text: "hello\nworld".into() },
            Wire::FileChunk { id: "f1".into(), data: "00ff".into() },
            Wire::PairReq { code: "123456".into(), device_id: "d".into(), name: "n".into(), tcp_port: 47801 },
            Wire::ClipImage { width: 2, height: 2, png: "89504e47".into() },
            Wire::ScreenFrame { width: 4, height: 4, png: "89504e47".into() },
            Wire::RemoteInput { kind: "click_left".into(), x: 0.5, y: 0.5, value: String::new() },
            Wire::Rezume { kind: "link".into(), value: "https://example.com".into(), title: "Example".into() },
            Wire::Notify { kind: "info".into(), title: "Hello".into(), body: "World".into() },
            Wire::Pointer { x: 0.25, y: 0.75 },
            Wire::DriveManifest { entries: vec![DriveEntry { path: "a.txt".into(), size: 1, mtime: 2, deleted: false }], reply: false },
            Wire::DriveRequest { path: "a.txt".into() },
            Wire::DriveFileStart { path: "a.txt".into(), size: 1, mtime: 2 },
            Wire::TerminalReq { id: "t1".into(), command: "echo hi".into() },
            Wire::TerminalRes { id: "t1".into(), command: "echo hi".into(), ok: true, output: "hi\n".into(), code: 0 },
        ];
        for m in msgs {
            let s = serde_json::to_string(&m).unwrap();
            let back: Wire = serde_json::from_str(&s).unwrap();
            assert_eq!(format!("{m:?}"), format!("{back:?}"));
        }
    }

    #[test]
    fn endpoints() {
        assert_eq!(normalize_endpoint("192.168.1.5", 47801), "192.168.1.5:47801");
        assert_eq!(normalize_endpoint("192.168.1.5:5000", 47801), "192.168.1.5:5000");
        assert_eq!(normalize_endpoint(" tcp://10.0.0.2 ", 47801), "10.0.0.2:47801");
    }

    fn wait_for<F: Fn(&NetEvent) -> bool>(rx: &std::sync::mpsc::Receiver<AppEvent>, secs: u64, pred: F) -> Option<NetEvent> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(secs) {
            while let Ok(ev) = rx.try_recv() {
                if let AppEvent::Net(ne) = ev {
                    if pred(&ne) {
                        return Some(ne);
                    }
                }
            }
            thread::sleep(Duration::from_millis(20));
        }
        None
    }

    #[test]
    fn resumable_file_transfer_continues_from_partial() {
        let ctx = egui::Context::default();
        let (tx_a, rx_a) = std::sync::mpsc::channel::<AppEvent>();
        let (tx_b, rx_b) = std::sync::mpsc::channel::<AppEvent>();
        let dir_a = std::env::temp_dir().join(format!("tdn-res-a-{}", now_ms()));
        let dir_b = std::env::temp_dir().join(format!("tdn-res-b-{}", now_ms()));
        fs::create_dir_all(&dir_a).unwrap();
        fs::create_dir_all(&dir_b).unwrap();
        let a = NetHandle::start(NetStart {
            device_id: "res-a".into(), device_name: "Resume A".into(), tcp_port: 47960, udp_port: 47962,
            discovery_enabled: false, pairing_code: Some("123456".into()), paired: vec![], received_dir: dir_a.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: false, drive_dir: dir_a.join("drive"), data_dir: dir_a.clone(),
        }, tx_a, ctx.clone()).unwrap();
        let b = NetHandle::start(NetStart {
            device_id: "res-b".into(), device_name: "Resume B".into(), tcp_port: 47961, udp_port: 47963,
            discovery_enabled: false, pairing_code: None, paired: vec![], received_dir: dir_b.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: false, drive_dir: dir_b.join("drive"), data_dir: dir_b.clone(),
        }, tx_b, ctx.clone()).unwrap();
        b.connect("127.0.0.1:47960", Some("123456".into()));
        assert!(wait_for(&rx_a, 5, |e| matches!(e, NetEvent::Connected { .. })).is_some(), "A did not connect");
        assert!(wait_for(&rx_b, 5, |e| matches!(e, NetEvent::Connected { .. })).is_some(), "B did not connect");

        // 300 KB source file; B already holds the first 120 KB in a .part file (an interrupted earlier attempt).
        let data: Vec<u8> = (0..300_000usize).map(|i| ((i * 37 + 11) % 251) as u8).collect();
        let src = dir_a.join("resume-src.bin");
        fs::write(&src, &data).unwrap();
        let partial = dir_b.join("resume-src.bin.part");
        fs::write(&partial, &data[..120_000]).unwrap();

        a.send_file("f-resume".into(), src.clone());
        let done = wait_for(&rx_b, 15, |e| matches!(e, NetEvent::FileDone { outgoing: false, .. }));
        match done {
            Some(NetEvent::FileDone { error, .. }) => assert!(error.is_none(), "resume transfer failed: {error:?}"),
            other => panic!("no FileDone for resumed transfer: {other:?}"),
        }
        let final_path = dir_b.join("resume-src.bin");
        assert!(final_path.exists(), "final file should be renamed from .part");
        assert!(!partial.exists(), ".part should be gone after completion");
        assert_eq!(fs::read(&final_path).unwrap(), data, "resumed file content must match the source byte-for-byte");

        // A fresh transfer (no partial) still completes and reports the full size.
        let small: Vec<u8> = (0..50_000usize).map(|i| (i % 239) as u8).collect();
        let src2 = dir_a.join("fresh-src.bin");
        fs::write(&src2, &small).unwrap();
        a.send_file("f-fresh".into(), src2.clone());
        let done2 = wait_for(&rx_b, 15, |e| matches!(e, NetEvent::FileDone { outgoing: false, .. }));
        match done2 {
            Some(NetEvent::FileDone { error, .. }) => assert!(error.is_none(), "fresh transfer failed: {error:?}"),
            other => panic!("no FileDone for fresh transfer: {other:?}"),
        }
        assert_eq!(fs::read(dir_b.join("fresh-src.bin")).unwrap(), small);
        assert!(!dir_b.join("fresh-src.bin.part").exists());
        let _ = (&rx_a, &rx_b);
    }

    #[test]
    fn two_peers_pair_sync_clip_drop_and_file() {
        let ctx = egui::Context::default();
        let (tx_a, rx_a) = std::sync::mpsc::channel::<AppEvent>();
        let (tx_b, rx_b) = std::sync::mpsc::channel::<AppEvent>();
        let dir_a = std::env::temp_dir().join(format!("tdn-net-a-{}", now_ms()));
        let dir_b = std::env::temp_dir().join(format!("tdn-net-b-{}", now_ms()));
        fs::create_dir_all(&dir_a).unwrap();
        fs::create_dir_all(&dir_b).unwrap();
        let a = NetHandle::start(NetStart {
            device_id: "peer-a".into(), device_name: "Computer A".into(), tcp_port: 47920, udp_port: 47922,
            discovery_enabled: false, pairing_code: Some("123456".into()), paired: vec![], received_dir: dir_a.clone(), allow_remote_terminal: true, allow_remote_control: false, rezume_enabled: true, drive_dir: dir_a.join("drive_a"), data_dir: dir_a.clone(),
        }, tx_a, ctx.clone()).unwrap();
        let b = NetHandle::start(NetStart {
            device_id: "peer-b".into(), device_name: "Computer B".into(), tcp_port: 47921, udp_port: 47923,
            discovery_enabled: false, pairing_code: None, paired: vec![], received_dir: dir_b.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: true, drive_dir: dir_b.join("drive_b"), data_dir: dir_b.clone(),
        }, tx_b, ctx.clone()).unwrap();
        b.connect("127.0.0.1:47920", Some("123456".into()));
        assert!(wait_for(&rx_a, 5, |e| matches!(e, NetEvent::Connected { .. })).is_some(), "A did not connect");
        assert!(wait_for(&rx_b, 5, |e| matches!(e, NetEvent::Connected { .. })).is_some(), "B did not connect");
        assert!(a.is_paired("peer-b"));
        assert!(b.is_paired("peer-a"));
        assert!(a.active().is_some() && b.active().is_some());

        assert!(b.send_clip("hello from B"));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::ClipReceived { .. })) {
            Some(NetEvent::ClipReceived { text, .. }) => assert_eq!(text, "hello from B"),
            other => panic!("no clip: {other:?}"),
        }
        assert!(a.send_drop("hi B"));
        match wait_for(&rx_b, 5, |e| matches!(e, NetEvent::DropReceived { .. })) {
            Some(NetEvent::DropReceived { text, .. }) => assert_eq!(text, "hi B"),
            other => panic!("no drop: {other:?}"),
        }

        // Clipboard image (PNG over the wire).
        let rgba = vec![200u8; 4 * 4 * 4];
        let png = crate::services::clipboard::encode_png(4, 4, &rgba).unwrap();
        assert!(b.send_clip_image(4, 4, &png));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::ClipImageReceived { .. })) {
            Some(NetEvent::ClipImageReceived { width, height, png, .. }) => {
                assert_eq!((width, height), (4, 4));
                let dec = image::load_from_memory(&png).unwrap().to_rgba8();
                assert_eq!(dec.dimensions(), (4, 4));
            }
            other => panic!("no clip image: {other:?}"),
        }

        // Screen preview frame over TLS.
        let rgb = vec![90u8; 4 * 4 * 3];
        let spng = crate::services::clipboard::encode_rgb_png(4, 4, &rgb).unwrap();
        assert!(b.send_screen_frame(4, 4, &spng));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::ScreenFrameReceived { .. })) {
            Some(NetEvent::ScreenFrameReceived { width, height, png }) => {
                assert_eq!((width, height), (4, 4));
                assert_eq!(image::load_from_memory(&png).unwrap().to_rgba8().dimensions(), (4, 4));
            }
            other => panic!("no screen frame: {other:?}"),
        }

        // H.264 video stream frame over TLS: an encoded access unit arrives byte-for-byte and decodes.
        let (vw, vh) = (160usize, 120usize);
        let mut venc = crate::services::video::H264Encoder::new(vw, vh, 10, 300).expect("h264 encoder");
        let vrgb = vec![128u8; vw * vh * 3];
        let au = venc.encode_rgb(&vrgb).expect("encode");
        assert!(!au.is_empty());
        assert!(b.send_video_frame(vw, vh, crate::services::video::is_keyframe(&au), 0, &au, "h264"));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::VideoFrameReceived { .. })) {
            Some(NetEvent::VideoFrameReceived { width, height, key, pts_ms, data, codec }) => {
                assert_eq!((width, height), (vw, vh));
                assert!(key);
                assert_eq!(pts_ms, 0);
                assert_eq!(codec, "h264");
                assert_eq!(data, au);
                let mut vdec = crate::services::video::H264Decoder::new(vw, vh, 10).expect("h264 decoder");
                let frame = vdec.decode(&data).expect("decode").expect("frame");
                assert_eq!((frame.width, frame.height), (vw, vh));
                assert_eq!(frame.rgba.len(), vw * vh * 4);
            }
            other => panic!("no video frame: {other:?}"),
        }

        // An H.265-tagged access unit keeps its codec tag on the wire (hardware HEVC screen stream).
        assert!(b.send_video_frame(vw, vh, true, 100, &[0, 0, 0, 1, 0x26, 0x01, 0xaf], "h265"));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::VideoFrameReceived { .. })) {
            Some(NetEvent::VideoFrameReceived { width, height, pts_ms, codec, data, .. }) => {
                assert_eq!((width, height, pts_ms), (vw, vh, 100));
                assert_eq!(codec, "h265");
                assert_eq!(data, vec![0, 0, 0, 1, 0x26, 0x01, 0xaf]);
            }
            other => panic!("no h265 video frame: {other:?}"),
        }

        // Sound sharing: an Opus packet of B's system sound arrives at A byte-for-byte and decodes.
        let mut aenc = crate::services::audio_share::new_encoder().expect("opus encoder");
        let pcm: Vec<i16> = (0..crate::services::audio_share::FRAME_INTERLEAVED).map(|i| ((i as f32 * 0.2).sin() * 8000.0) as i16).collect();
        let mut abuf = Vec::new();
        let an = crate::services::audio_share::encode_frame(&mut aenc, &pcm, &mut abuf).expect("encode");
        assert!(b.send_audio_frame(&abuf[..an]));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::AudioFrameReceived { .. })) {
            Some(NetEvent::AudioFrameReceived { from, data }) => {
                assert!(!from.is_empty(), "audio frame should name its sender");
                assert_eq!(data, &abuf[..an]);
                let mut adec = crate::services::phone_audio::OpusStreamDecoder::new().expect("opus decoder");
                let mut pcm_out = Vec::new();
                assert_eq!(adec.decode_into(&data, &mut pcm_out).expect("decode"), crate::services::audio_share::FRAME_SAMPLES);
                assert_eq!(pcm_out.len(), crate::services::audio_share::FRAME_INTERLEAVED);
            }
            other => panic!("no audio frame: {other:?}"),
        }

        // ReZume offer: B sends a link to A (A has ReZume enabled).
        assert!(b.send_rezume("link", "https://example.com/continue", "Example tab"));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::RezumeReceived { .. })) {
            Some(NetEvent::RezumeReceived { kind, value, title, .. }) => {
                assert_eq!(kind, "link");
                assert_eq!(value, "https://example.com/continue");
                assert_eq!(title, "Example tab");
            }
            other => panic!("no rezume offer: {other:?}"),
        }

        // Pointer map: B shares its cursor position; A receives the sender name and coordinates.
        assert!(b.send_pointer(0.25, 0.75));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::PointerReceived { .. })) {
            Some(NetEvent::PointerReceived { from, x, y }) => {
                assert_eq!(from, "Computer B");
                assert!((x - 0.25).abs() < 0.001 && (y - 0.75).abs() < 0.001);
            }
            other => panic!("no pointer position: {other:?}"),
        }

        // Mesh notification pool: B shares a notification; A receives it with the sender name.
        assert!(b.send_notify("File received", "report.pdf", "good"));
        match wait_for(&rx_a, 5, |e| matches!(e, NetEvent::NotifyReceived { .. })) {
            Some(NetEvent::NotifyReceived { from, kind, title, body }) => {
                assert_eq!(from, "Computer B");
                assert_eq!(kind, "good");
                assert_eq!(title, "File received");
                assert_eq!(body, "report.pdf");
            }
            other => panic!("no shared notification: {other:?}"),
        }

        // Remote terminal: B asks A (which allows it) to run a command.
        assert!(b.run_remote("echo twin-remote-ok"));
        match wait_for(&rx_b, 8, |e| matches!(e, NetEvent::TerminalResult { .. })) {
            Some(NetEvent::TerminalResult { ok, output, code, .. }) => {
                assert!(ok, "remote terminal failed: {output}");
                assert_eq!(code, 0);
                assert!(output.to_lowercase().contains("twin-remote-ok"), "output: {output}");
            }
            other => panic!("no terminal result: {other:?}"),
        }

        let src = std::env::temp_dir().join(format!("tdn-src-{}.bin", now_ms()));
        let data: Vec<u8> = (0..300_000u32).map(|i| (i * 31 % 251) as u8).collect();
        fs::write(&src, &data).unwrap();
        b.send_file("file-1".into(), src.clone());
        let mut got_path = String::new();
        let done = wait_for(&rx_a, 10, |e| matches!(e, NetEvent::FileDone { outgoing: false, .. }));
        match done {
            Some(NetEvent::FileDone { path, error, .. }) => {
                assert!(error.is_none(), "receive error: {error:?}");
                got_path = path;
            }
            other => panic!("no file done: {other:?}"),
        }
        let received = fs::read(&got_path).unwrap();
        assert_eq!(received.len(), data.len());
        assert_eq!(received, data);
        let _ = fs::remove_file(&src);
        let _ = fs::remove_file(&got_path);

        // Two-way Drive sync: A has a file B lacks; B has a file A lacks.
        let drive_a = dir_a.join("drive_a");
        let drive_b = dir_b.join("drive_b");
        fs::create_dir_all(drive_a.join("sub")).unwrap();
        fs::create_dir_all(&drive_b).unwrap();
        fs::write(drive_a.join("sub").join("from-a.txt"), b"hello from A drive").unwrap();
        fs::write(drive_b.join("from-b.txt"), b"hello from B drive").unwrap();
        assert!(a.start_drive_sync().is_ok());
        assert!(wait_for(&rx_b, 10, |e| matches!(e, NetEvent::DriveFileReceived { path, ok: true, .. } if path == "sub/from-a.txt")).is_some(), "B did not receive A's drive file");
        assert!(wait_for(&rx_a, 10, |e| matches!(e, NetEvent::DriveFileReceived { path, ok: true, .. } if path == "from-b.txt")).is_some(), "A did not receive B's drive file");
        assert_eq!(fs::read(drive_b.join("sub").join("from-a.txt")).unwrap(), b"hello from A drive");
        assert_eq!(fs::read(drive_a.join("from-b.txt")).unwrap(), b"hello from B drive");
        assert!(safe_drive_path(&drive_a, "../evil").is_none());
        assert!(safe_drive_path(&drive_a, "/abs").is_none());
        // Deletion tombstone: remove the file on A, sync again; B moves its copy to .trash.
        let _ = fs::remove_file(drive_a.join("sub").join("from-a.txt"));
        assert!(a.start_drive_sync().is_ok());
        assert!(wait_for(&rx_b, 10, |e| matches!(e, NetEvent::DriveTrashed { path } if path == "sub/from-a.txt")).is_some(), "B did not trash A's deleted file");
        assert!(!drive_b.join("sub").join("from-a.txt").exists());
        assert!(fs::read_dir(drive_b.join(".trash")).map(|d| d.count() > 0).unwrap_or(false));
        let _ = fs::remove_dir_all(&dir_a);
        let _ = fs::remove_dir_all(&dir_b);
    }

    #[test]
    fn wrong_pairing_code_is_rejected() {
        let ctx = egui::Context::default();
        let (tx_a, _rx_a) = std::sync::mpsc::channel::<AppEvent>();
        let (tx_b, rx_b) = std::sync::mpsc::channel::<AppEvent>();
        let dir = std::env::temp_dir().join(format!("tdn-net-c-{}", now_ms()));
        fs::create_dir_all(&dir).unwrap();
        let a = NetHandle::start(NetStart {
            device_id: "peer-a2".into(), device_name: "A2".into(), tcp_port: 47930, udp_port: 47932,
            discovery_enabled: false, pairing_code: Some("654321".into()), paired: vec![], received_dir: dir.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: true, drive_dir: dir.join("drive"), data_dir: dir.clone(),
        }, tx_a, ctx.clone()).unwrap();
        let _b = NetHandle::start(NetStart {
            device_id: "peer-b2".into(), device_name: "B2".into(), tcp_port: 47931, udp_port: 47933,
            discovery_enabled: false, pairing_code: None, paired: vec![], received_dir: dir.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: true, drive_dir: dir.join("drive"), data_dir: dir.clone(),
        }, tx_b, ctx.clone()).unwrap();
        _b.connect("127.0.0.1:47930", Some("000000".into()));
        let res = wait_for(&rx_b, 5, |e| matches!(e, NetEvent::PairingResult { .. }));
        match res {
            Some(NetEvent::PairingResult { ok, .. }) => assert!(!ok),
            other => panic!("expected pairing failure, got {other:?}"),
        }
        assert!(!a.is_paired("peer-b2"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pinned_certificate_mismatch_is_rejected() {
        let ctx = egui::Context::default();
        let (tx_a, rx_a) = std::sync::mpsc::channel::<AppEvent>();
        let (tx_b, rx_b) = std::sync::mpsc::channel::<AppEvent>();
        let dir = std::env::temp_dir().join(format!("tdn-net-pin-{}", now_ms()));
        fs::create_dir_all(&dir).unwrap();
        let a = NetHandle::start(NetStart {
            device_id: "peer-pin-a".into(), device_name: "Pin A".into(), tcp_port: 47940, udp_port: 47942,
            discovery_enabled: false, pairing_code: Some("111222".into()), paired: vec![], received_dir: dir.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: true, drive_dir: dir.join("drive"), data_dir: dir.join("a"),
        }, tx_a, ctx.clone()).unwrap();
        let b = NetHandle::start(NetStart {
            device_id: "peer-pin-b".into(), device_name: "Pin B".into(), tcp_port: 47941, udp_port: 47943,
            discovery_enabled: false, pairing_code: None, paired: vec![], received_dir: dir.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: true, drive_dir: dir.join("drive"), data_dir: dir.join("b"),
        }, tx_b, ctx.clone()).unwrap();
        b.connect("127.0.0.1:47940", Some("111222".into()));
        assert!(wait_for(&rx_a, 8, |e| matches!(e, NetEvent::Connected { .. })).is_some());
        assert!(wait_for(&rx_b, 8, |e| matches!(e, NetEvent::Connected { .. })).is_some());
        let fp = b.ctx.shared.lock().unwrap().paired.iter().find(|p| p.id == "peer-pin-a").map(|p| p.cert_fp.clone()).unwrap_or_default();
        assert_eq!(fp.len(), 64, "expected a SHA-256 cert fingerprint");
        b.disconnect();
        thread::sleep(Duration::from_millis(150));
        {
            let mut sh = b.ctx.shared.lock().unwrap();
            for p in sh.paired.iter_mut() {
                if p.id == "peer-pin-a" { p.cert_fp = "00".repeat(32); }
            }
        }
        b.connect("127.0.0.1:47940", None);
        match wait_for(&rx_b, 8, |e| matches!(e, NetEvent::PairingResult { ok: false, .. })) {
            Some(NetEvent::PairingResult { ok, .. }) => assert!(!ok),
            other => panic!("expected pinned cert rejection, got {other:?}"),
        }
        let _ = a;
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn three_peers_broadcast_clipboard() {
        let ctx = egui::Context::default();
        let (tx_a, rx_a) = std::sync::mpsc::channel::<AppEvent>();
        let (tx_b, rx_b) = std::sync::mpsc::channel::<AppEvent>();
        let (tx_c, rx_c) = std::sync::mpsc::channel::<AppEvent>();
        let dir = std::env::temp_dir().join(format!("tdn-net-tri-{}", now_ms()));
        fs::create_dir_all(&dir).unwrap();
        let a = NetHandle::start(NetStart {
            device_id: "tri-a".into(), device_name: "Tri A".into(), tcp_port: 47950, udp_port: 47952,
            discovery_enabled: false, pairing_code: Some("111222".into()), paired: vec![], received_dir: dir.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: false, drive_dir: dir.join("da"), data_dir: dir.join("a"),
        }, tx_a, ctx.clone()).unwrap();
        let b = NetHandle::start(NetStart {
            device_id: "tri-b".into(), device_name: "Tri B".into(), tcp_port: 47951, udp_port: 47953,
            discovery_enabled: false, pairing_code: None, paired: vec![], received_dir: dir.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: false, drive_dir: dir.join("db"), data_dir: dir.join("b"),
        }, tx_b, ctx.clone()).unwrap();
        let c = NetHandle::start(NetStart {
            device_id: "tri-c".into(), device_name: "Tri C".into(), tcp_port: 47954, udp_port: 47955,
            discovery_enabled: false, pairing_code: None, paired: vec![], received_dir: dir.clone(), allow_remote_terminal: false, allow_remote_control: false, rezume_enabled: false, drive_dir: dir.join("dc"), data_dir: dir.join("c"),
        }, tx_c, ctx.clone()).unwrap();
        b.connect("127.0.0.1:47950", Some("111222".into()));
        assert!(wait_for(&rx_a, 8, |e| matches!(e, NetEvent::Connected { .. })).is_some());
        assert!(wait_for(&rx_b, 8, |e| matches!(e, NetEvent::Connected { .. })).is_some());
        a.set_pairing(Some("333444".into()));
        c.connect("127.0.0.1:47950", Some("333444".into()));
        assert!(wait_for(&rx_a, 8, |e| matches!(e, NetEvent::Connected { .. })).is_some());
        assert!(wait_for(&rx_c, 8, |e| matches!(e, NetEvent::Connected { .. })).is_some());
        assert_eq!(a.actives().len(), 2, "A should hold two simultaneous peers");
        assert!(a.send_clip("mesh broadcast"));
        for (label, rx) in [("B", &rx_b), ("C", &rx_c)] {
            match wait_for(rx, 8, |e| matches!(e, NetEvent::ClipReceived { .. })) {
                Some(NetEvent::ClipReceived { text, .. }) => assert_eq!(text, "mesh broadcast", "peer {label}"),
                other => panic!("peer {label} did not get broadcast: {other:?}"),
            }
        }
        a.disconnect_peer("tri-c");
        assert_eq!(a.actives().len(), 1);
        let _ = (b, c);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn endpoint_and_pairing_code_helpers() {
        assert_eq!(normalize_endpoint("192.168.1.5", 47801), "192.168.1.5:47801");
        assert_eq!(normalize_endpoint("192.168.1.5:50000", 47801), "192.168.1.5:50000");
        let c1 = random_pairing_code();
        assert_eq!(c1.len(), 6);
        assert!(c1.chars().all(|c| c.is_ascii_digit()));
        let c2 = random_pairing_code();
        assert_eq!(c2.len(), 6);
        assert!(c2.chars().all(|c| c.is_ascii_digit()));
        assert_ne!(c1, c2, "consecutive pairing codes must differ");
    }

    #[test]
    fn wire_rejects_unknown_variant() {
        assert!(serde_json::from_str::<Wire>("{\"t\":\"nope\"}").is_err());
        let w = Wire::Clip { text: "x".into() };
        let js = serde_json::to_string(&w).unwrap();
        assert!(matches!(serde_json::from_str::<Wire>(&js).unwrap(), Wire::Clip { .. }));
    }

    #[test]
    fn scan_drive_records_tombstones_and_safe_paths() {
        let dir = std::env::temp_dir().join(format!("tdn-scan-{}", now_ms()));
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("keep.txt"), b"k").unwrap();
        fs::write(dir.join("sub").join("gone.txt"), b"g").unwrap();
        let first = scan_drive(&dir);
        assert!(first.iter().any(|e| e.path == "keep.txt" && !e.deleted));
        assert!(first.iter().any(|e| e.path == "sub/gone.txt" && !e.deleted));
        fs::remove_file(dir.join("sub").join("gone.txt")).unwrap();
        let second = scan_drive(&dir);
        assert!(second.iter().any(|e| e.path == "sub/gone.txt" && e.deleted), "deletion should produce a tombstone");
        assert!(second.iter().any(|e| e.path == "keep.txt" && !e.deleted));
        assert!(safe_drive_path(&dir, "a/b/c.txt").unwrap().ends_with("a/b/c.txt") || safe_drive_path(&dir, "a/b/c.txt").unwrap().ends_with("a\\b\\c.txt"));
        assert!(safe_drive_path(&dir, "../x").is_none());
        assert!(safe_drive_path(&dir, "/abs").is_none());
        assert!(safe_drive_path(&dir, "C:/x").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn route_resolution_prefers_channel_then_global_then_primary() {
        let mk = |id: &str| ActivePeer { id: id.into(), name: format!("PC {id}"), address: "127.0.0.1:1".into(), since: Instant::now() };
        let actives = vec![mk("a"), mk("b"), mk("c")];
        assert_eq!(resolve_route(&actives, "c", Some("b")).map(|p| p.id.as_str()), Some("c"));
        // Chosen peer is gone -> global target.
        assert_eq!(resolve_route(&actives, "gone", Some("b")).map(|p| p.id.as_str()), Some("b"));
        // No channel/global -> primary (first).
        assert_eq!(resolve_route(&actives, "", None).map(|p| p.id.as_str()), Some("a"));
        assert_eq!(resolve_route(&actives, "", Some("missing")).map(|p| p.id.as_str()), Some("a"));
        assert!(resolve_route(&[], "a", Some("a")).is_none());
    }

    #[test]
    fn unique_names() {
        let dir = std::env::temp_dir().join(format!("tdn-test-{}", now_ms()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.txt"), b"x").unwrap();
        let p = unique_path(&dir, "a.txt");
        assert_eq!(p.file_name().unwrap().to_string_lossy(), "a (1).txt");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn mesh_power_wire_messages_roundtrip() {
        let req = Wire::MeshPower { id: "mp1".into(), action: "lock".into() };
        let js = serde_json::to_string(&req).unwrap();
        assert!(js.contains("\"t\":\"mesh_power\""), "{js}");
        let back: Wire = serde_json::from_str(&js).unwrap();
        match back { Wire::MeshPower { id, action } => { assert_eq!(id, "mp1"); assert_eq!(action, "lock"); } _ => panic!("wrong variant") }
        let res = Wire::MeshPowerRes { id: "mp1".into(), ok: false, message: "off".into() };
        let js2 = serde_json::to_string(&res).unwrap();
        assert!(js2.contains("\"t\":\"mesh_power_res\""), "{js2}");
        let back2: Wire = serde_json::from_str(&js2).unwrap();
        match back2 { Wire::MeshPowerRes { ok, message, .. } => { assert!(!ok); assert_eq!(message, "off"); } _ => panic!("wrong variant") }
    }
}
