// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Upstream TwinDesk Android protocol bridge: the real TwinDesk for Android app discovers this PC
// over UDP 47801, pairs with SAS numeric comparison over WSS, and exchanges clipboard,
// notifications, Drop messages and device info with the native desktop.
//
// Wire protocol (upstream/shared/protocol.js v1):
//   UDP 47801: {"t":"beacon","v":1,"id","name","port","fp","os":"win","role":"host"}
//              {"t":"probe","v":1,"id"} -> unicast beacon back to sender
//   WSS (TLS + RFC 6455 text JSON): pair.start -> pair.nonce -> pair.reveal -> pair.confirm
//              -> pair.ok -> hello -> welcome, then ping/pong and session messages.
//   SAS code: sha256("macshare-sas-v1" || fp || nw || nm)[0..4] as u32 BE % 1_000_000.
use crate::events::AppEvent;
use crate::net::tls::Identity;
use eframe::egui;
use ring::digest::{digest, SHA1_FOR_LEGACY_USE_ONLY, SHA256};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const PROTOCOL_VERSION: u32 = 1;
pub const DISCOVERY_PORT: u16 = 47801;
/// Default WSS port for the Android bridge. 47800 is upstream's default, but TwinDesk Native's
/// own UDP port already uses 47800, so we advertise 47840 in our beacon (Android uses the beacon's
/// `port` field). Both apps can therefore run side by side without fighting over a port.
pub const DEFAULT_PORT: u16 = 47840;
pub const SAS_LABEL: &str = "macshare-sas-v1";
const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_PAYLOAD: usize = 16 * 1024 * 1024;
const PAIR_TIMEOUT_MS: u64 = 60_000;

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

fn bytes_hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}

fn hex_bytes(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

fn random_hex(nbytes: usize) -> String {
    let mut b = vec![0u8; nbytes];
    SystemRandom::new().fill(&mut b).unwrap_or(());
    bytes_hex(&b)
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let d = digest(&SHA256, data);
    let mut out = [0u8; 32];
    out.copy_from_slice(d.as_ref());
    out
}

/// Upstream's commit for the guest nonce: sha256(nonce bytes) as hex.
pub fn commit_of(nw_hex: &str) -> Option<String> {
    Some(bytes_hex(&sha256(&hex_bytes(nw_hex)?)))
}

/// The 6-digit SAS code shown on both devices.
pub fn sas_code(fp_hex: &str, nw_hex: &str, nm_hex: &str) -> Option<String> {
    let mut h = Vec::with_capacity(SAS_LABEL.len() + 48);
    h.extend_from_slice(SAS_LABEL.as_bytes());
    h.extend_from_slice(&hex_bytes(&fp_hex.replace(':', "").to_lowercase())?);
    h.extend_from_slice(&hex_bytes(nw_hex)?);
    h.extend_from_slice(&hex_bytes(nm_hex)?);
    let d = sha256(&h);
    let n = u32::from_be_bytes([d[0], d[1], d[2], d[3]]) as u64;
    Some(format!("{:06}", n % 1_000_000))
}

/// RFC 6455 base64(SHA1(key + GUID)).
fn ws_accept(key: &str) -> String {
    let mut h = Vec::with_capacity(key.len() + WS_GUID.len());
    h.extend_from_slice(key.as_bytes());
    h.extend_from_slice(WS_GUID.as_bytes());
    let d = digest(&SHA1_FOR_LEGACY_USE_ONLY, &h);
    const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let b = d.as_ref();
    let mut out = String::with_capacity(28);
    for i in (0..b.len()).step_by(3) {
        let n = (b[i] as u32) << 16 | (b.get(i + 1).copied().unwrap_or(0) as u32) << 8 | b.get(i + 2).copied().unwrap_or(0) as u32;
        out.push(B64[((n >> 18) & 63) as usize] as char);
        out.push(B64[((n >> 12) & 63) as usize] as char);
        out.push(if i + 1 < b.len() { B64[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if i + 2 < b.len() { B64[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// Reads exactly `buf.len()` bytes. Ok(false) = clean EOF; WouldBlock/TimedOut is returned as Err.
fn read_exact_or_eof<R: Read>(r: &mut R, buf: &mut [u8]) -> io::Result<bool> {
    let mut got = 0;
    while got < buf.len() {
        match r.read(&mut buf[got..]) {
            Ok(0) => return Ok(false),
            Ok(n) => got += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(true)
}

/// Read one WebSocket message (text frames, with continuation, ping/pong/close handled).
/// Returns Ok(None) on a clean close or timeout.
pub fn ws_read_text<S: Read + Write>(s: &mut S) -> io::Result<Option<String>> {
    let mut text: Option<String> = None;
    loop {
        let mut head = [0u8; 2];
        if !read_exact_or_eof(s, &mut head)? {
            return Ok(None);
        }
        let fin = head[0] & 0x80 != 0;
        let opcode = head[0] & 0x0f;
        let masked = head[1] & 0x80 != 0;
        let mut len = (head[1] & 0x7f) as u64;
        if len == 126 {
            let mut b = [0u8; 2];
            if !read_exact_or_eof(s, &mut b)? { return Ok(None); }
            len = u16::from_be_bytes(b) as u64;
        } else if len == 127 {
            let mut b = [0u8; 8];
            if !read_exact_or_eof(s, &mut b)? { return Ok(None); }
            len = u64::from_be_bytes(b);
        }
        if len > MAX_PAYLOAD as u64 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "websocket frame too large"));
        }
        let mut mask = [0u8; 4];
        if masked && !read_exact_or_eof(s, &mut mask)? { return Ok(None); }
        let mut payload = vec![0u8; len as usize];
        if !payload.is_empty() && !read_exact_or_eof(s, &mut payload)? { return Ok(None); }
        if masked {
            for (i, b) in payload.iter_mut().enumerate() {
                *b ^= mask[i % 4];
            }
        }
        match opcode {
            0x1 => {
                let t = String::from_utf8_lossy(&payload).into_owned();
                if fin { return Ok(Some(t)); }
                text = Some(t);
            }
            0x0 => {
                if let Some(ref mut acc) = text {
                    acc.push_str(&String::from_utf8_lossy(&payload));
                }
                if fin { return Ok(text.take()); }
            }
            0x8 => return Ok(None),
            0x9 => ws_write_frame(s, 0xA, &payload)?,
            0xA => {}
            _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "unsupported websocket opcode")),
        }
    }
}

/// Write one unmasked server WebSocket frame.
pub fn ws_write_frame<W: Write>(w: &mut W, opcode: u8, payload: &[u8]) -> io::Result<()> {
    let mut head = Vec::with_capacity(10);
    head.push(0x80 | (opcode & 0x0f));
    let len = payload.len();
    if len < 126 {
        head.push(len as u8);
    } else if len <= u16::MAX as usize {
        head.push(126);
        head.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        head.push(127);
        head.extend_from_slice(&(len as u64).to_be_bytes());
    }
    w.write_all(&head)?;
    w.write_all(payload)?;
    w.flush()
}

pub fn ws_write_text<W: Write>(w: &mut W, text: &str) -> io::Result<()> {
    ws_write_frame(w, 0x1, text.as_bytes())
}

/// Parse an HTTP upgrade request and answer with 101 Switching Protocols.
pub fn ws_handshake<S: Read + Write>(s: &mut S) -> io::Result<()> {
    let mut req = Vec::new();
    let mut byte = [0u8; 1];
    let deadline = SystemTime::now() + Duration::from_secs(10);
    while req.len() < 8192 {
        if SystemTime::now() > deadline {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "websocket handshake timed out"));
        }
        match read_exact_or_eof(s, &mut byte) {
            Ok(false) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "websocket handshake closed")),
            Ok(true) => {}
            Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => continue,
            Err(e) => return Err(e),
        }
        req.push(byte[0]);
        if req.ends_with(b"\r\n\r\n") { break; }
    }
    let head = String::from_utf8_lossy(&req);
    let mut key = None;
    let mut upgrade = false;
    for line in head.lines() {
        let (k, v) = match line.split_once(':') { Some(x) => x, None => continue };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim();
        if k == "sec-websocket-key" { key = Some(v.to_string()); }
        if k == "upgrade" && v.to_ascii_lowercase().contains("websocket") { upgrade = true; }
    }
    let key = key.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing Sec-WebSocket-Key"))?;
    if !upgrade {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "not a websocket upgrade"));
    }
    let resp = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
        ws_accept(&key)
    );
    s.write_all(resp.as_bytes())?;
    s.flush()
}

/// Beacon JSON: Android lists a host only when `role` is "host" and `fp` is 64 hex chars.
pub fn beacon_json(fp_hex: &str, device_id: &str, device_name: &str, port: u16) -> String {
    json!({
        "t": "beacon", "v": PROTOCOL_VERSION, "id": device_id, "name": device_name,
        "port": port, "fp": fp_hex, "os": "win", "role": "host"
    }).to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    #[serde(default = "default_os")]
    pub os: String,
    pub token_hash: String,
    pub paired_at: i64,
    pub last_seen: i64,
}

fn default_os() -> String { "android".into() }

#[derive(Clone)]
struct PendingPair {
    conn_id: u64,
    address: String,
    id: String,
    name: String,
    os: String,
    commit: String,
    nm: String,
    nw: Option<String>,
    code: Option<String>,
    confirmed: bool,
    allowed: bool,
    started_ms: i64,
}

#[derive(Clone, Debug)]
pub struct UpstreamStatus {
    pub enabled: bool,
    pub port: u16,
    pub pending_code: String,
    pub pending_device: String,
    pub connected_device: String,
    pub paired_count: usize,
    pub last_error: String,
}

#[derive(Default)]
struct Shared {
    enabled: bool,
    port: u16,
    pending: Option<PendingPair>,
    paired: Vec<PairedDevice>,
    connected: Option<(String, String)>,
    authed: bool,
    conn_tx: Option<Sender<String>>,
    conn_id: u64,
    peer_accepts_clip: bool,
    peer_images: bool,
    last_error: String,
}

#[derive(Clone)]
pub struct UpstreamHandle {
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
    data_dir: PathBuf,
    device_id: String,
    device_name: String,
    fp_hex: String,
    tx: Sender<AppEvent>,
    ctx: egui::Context,
}

impl UpstreamHandle {
    pub fn status(&self) -> UpstreamStatus {
        let s = self.shared.lock().unwrap();
        UpstreamStatus {
            enabled: s.enabled,
            port: s.port,
            pending_code: s.pending.as_ref().and_then(|p| p.code.clone()).unwrap_or_default(),
            pending_device: s.pending.as_ref().map(|p| p.name.clone()).unwrap_or_default(),
            connected_device: s.connected.as_ref().map(|x| x.0.clone()).unwrap_or_default(),
            paired_count: s.paired.len(),
            last_error: s.last_error.clone(),
        }
    }

    /// Accept or deny the pending numeric-comparison pairing request.
    pub fn allow_pair(&self, allow: bool) {
        let (reply, code, name, conn_id) = {
            let mut s = self.shared.lock().unwrap();
            let p = match &mut s.pending {
                Some(p) => p,
                None => return,
            };
            if !allow {
                let name = p.name.clone();
                let conn_id = p.conn_id;
                s.pending = None;
                (Some(json!({"t":"error","code":"pair_refused","message":"Pairing was denied on this computer"}).to_string()),
                 String::new(), name, conn_id)
            } else {
                p.allowed = true;
                let code = p.code.clone();
                let name = p.name.clone();
                let conn_id = p.conn_id;
                let finish = p.confirmed && code.is_some();
                if finish {
                    let p = s.pending.take().unwrap();
                    let token = random_hex(32);
                    let now = now_ms();
                    s.paired.retain(|x| x.id != p.id);
                    s.paired.push(PairedDevice {
                        id: p.id.clone(), name: p.name.clone(), os: p.os.clone(),
                        token_hash: bytes_hex(&sha256(token.as_bytes())), paired_at: now, last_seen: now,
                    });
                    save_paired(&self.data_dir, &s.paired);
                    let reply = json!({
                        "t": "pair.ok", "token": token, "macId": self.device_id,
                        "macName": self.device_name, "os": "win"
                    }).to_string();
                    (Some(reply), String::new(), name, conn_id)
                } else {
                    (None, code.unwrap_or_default(), name, conn_id)
                }
            }
        };
        if let Some(msg) = reply {
            self.send_to(conn_id, &msg);
            let _ = self.tx.send(AppEvent::Net(crate::events::NetEvent::PairingResult {
                ok: allow,
                message: if allow { format!("Paired with {name}") } else { format!("Denied pairing with {name}") },
            }));
            self.ctx.request_repaint();
        } else if !code.is_empty() {
            let _ = self.tx.send(AppEvent::UpstreamPairCode { code, device: name });
            self.ctx.request_repaint();
        }
    }

    pub fn paired_list(&self) -> Vec<PairedDevice> {
        self.shared.lock().unwrap().paired.clone()
    }

    pub fn send_drop_items(&self, items: &[Value]) {
        let s = self.shared.lock().unwrap();
        if !s.enabled || s.connected.is_none() { return; }
        let m = json!({"t":"drop.msgs","items":items}).to_string();
        if let Some(tx) = &s.conn_tx { let _ = tx.send(m); }
    }

    pub fn forget(&self, id: &str) {
        let mut s = self.shared.lock().unwrap();
        s.paired.retain(|x| x.id != id);
        save_paired(&self.data_dir, &s.paired);
        if s.connected.as_ref().map(|x| x.0.as_str()) == Some(id) {
            s.connected = None;
            s.authed = false;
            if let Some(tx) = s.conn_tx.take() { let _ = tx.send("{\"t\":\"bye\"}".into()); }
        }
        self.ctx.request_repaint();
    }

    pub fn set_enabled(&self, on: bool) {
        let mut s = self.shared.lock().unwrap();
        s.enabled = on;
        if !on {
            s.pending = None;
            s.connected = None;
            s.authed = false;
            if let Some(tx) = s.conn_tx.take() { let _ = tx.send("{\"t\":\"bye\"}".into()); }
        }
        self.stop.store(!on, Ordering::Relaxed);
        self.ctx.request_repaint();
    }

    fn send_to(&self, conn_id: u64, msg: &str) {
        let s = self.shared.lock().unwrap();
        if s.conn_id == conn_id {
            if let Some(tx) = &s.conn_tx { let _ = tx.send(msg.to_string()); }
        }
    }

    fn broadcast(&self, msg: &str) {
        let s = self.shared.lock().unwrap();
        if let Some(tx) = &s.conn_tx { let _ = tx.send(msg.to_string()); }
    }

    /// Outbound clipboard text to the connected Android device.
    pub fn send_clip(&self, text: &str) {
        let s = self.shared.lock().unwrap();
        if !s.enabled || s.connected.is_none() || !s.peer_accepts_clip || text.len() > 256 * 1024 { return; }
        let m = json!({"t":"clip","text":text,"ts":now_ms(),"o":"win"}).to_string();
        if let Some(tx) = &s.conn_tx { let _ = tx.send(m); }
    }

    /// Outbound Drop message to the connected Android device.
    pub fn send_drop(&self, text: &str) {
        let s = self.shared.lock().unwrap();
        if !s.enabled || s.connected.is_none() { return; }
        let item = json!({
            "id": format!("tdn{}", random_hex(8)),
            "from": self.device_id, "name": self.device_name, "os": "win",
            "at": now_ms(), "to": "*", "text": text
        });
        let m = json!({"t":"drop.msg","item":item}).to_string();
        if let Some(tx) = &s.conn_tx { let _ = tx.send(m); }
    }

    /// Outbound computer notification (Android's Notifications page).
    pub fn send_notif(&self, title: &str, body: &str) {
        let s = self.shared.lock().unwrap();
        if !s.enabled || s.connected.is_none() { return; }
        let m = json!({
            "t":"notif", "id": format!("tdn{}", random_hex(8)), "app": "TwinDesk",
            "appName": "TwinDesk", "title": title, "subtitle": "", "body": body, "at": now_ms()
        }).to_string();
        if let Some(tx) = &s.conn_tx { let _ = tx.send(m); }
    }

    /// Recent native Drop messages for `drop.hi` reconciliation.
    pub fn drop_items(&self, items: &[crate::model::DropMessage]) -> Vec<Value> {
        items.iter().take(150).map(|m| json!({
            "id": m.id, "from": self.device_id, "name": self.device_name, "os": "win",
            "at": m.ts, "to": "*", "text": m.text
        })).collect()
    }
}

fn save_paired(dir: &PathBuf, list: &[PairedDevice]) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(dir.join("upstream_paired.json"), serde_json::to_vec_pretty(list).unwrap_or_default());
}

fn load_paired(dir: &PathBuf) -> Vec<PairedDevice> {
    fs::read(dir.join("upstream_paired.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Vec<PairedDevice>>(&b).ok())
        .unwrap_or_default()
}

/// On Windows, set SO_REUSEADDR before bind so this bridge and the installed Electron TwinDesk
/// can both listen on UDP 47801 at the same time.
#[cfg(windows)]
fn bind_discovery(port: u16) -> io::Result<UdpSocket> {
    use std::os::windows::io::FromRawSocket;
    use windows_sys::Win32::Networking::WinSock::{
        bind, setsockopt, socket, AF_INET, IN_ADDR, SOCK_DGRAM, SOCKADDR_IN, SO_REUSEADDR,
        SOL_SOCKET, IPPROTO_UDP,
    };
    let fd = unsafe { socket(AF_INET as i32, SOCK_DGRAM, IPPROTO_UDP) };
    if fd == usize::MAX { return Err(io::Error::last_os_error()); }
    let sock = unsafe { UdpSocket::from_raw_socket(fd as u64) };
    let one: i32 = 1;
    let rc = unsafe {
        setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &one as *const i32 as *const u8, std::mem::size_of::<i32>() as i32)
    };
    if rc != 0 { return Err(io::Error::last_os_error()); }
    let mut addr: SOCKADDR_IN = unsafe { std::mem::zeroed() };
    addr.sin_family = AF_INET as u16;
    addr.sin_port = port.to_be();
    addr.sin_addr = IN_ADDR { S_un: unsafe { std::mem::zeroed() } };
    let rc = unsafe { bind(fd, &addr as *const SOCKADDR_IN as *const _, std::mem::size_of::<SOCKADDR_IN>() as i32) };
    if rc != 0 { return Err(io::Error::last_os_error()); }
    sock.set_read_timeout(Some(Duration::from_millis(250)))?;
    Ok(sock)
}

#[cfg(not(windows))]
fn bind_discovery(port: u16) -> io::Result<UdpSocket> {
    let s = UdpSocket::bind(("0.0.0.0", port))?;
    s.set_read_timeout(Some(Duration::from_millis(250)))?;
    Ok(s)
}

fn local_broadcasts() -> Vec<Ipv4Addr> {
    let mut out = vec![Ipv4Addr::new(255, 255, 255, 255)];
    // Enumerate local IPv4 broadcast addresses without extra crates via a best-effort route probe.
    // Sending to 255.255.255.255 plus answering probes covers Android on the same Wi-Fi LAN.
    if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
        if s.connect("8.8.8.8:80").is_ok() {
            if let Ok(SocketAddr::V4(a)) = s.local_addr() {
                let ip = u32::from(*a.ip());
                let b = ip | 0xff;
                out.push(Ipv4Addr::from(b));
            }
        }
    }
    out
}

pub fn start(
    port: u16,
    enabled: bool,
    identity: Arc<Identity>,
    device_id: String,
    device_name: String,
    data_dir: PathBuf,
    tx: Sender<AppEvent>,
    ctx: egui::Context,
) -> Result<UpstreamHandle, String> {
    let fp_hex = bytes_hex(&identity.fingerprint);
    let shared = Arc::new(Mutex::new(Shared {
        enabled,
        port,
        paired: load_paired(&data_dir),
        ..Shared::default()
    }));
    let stop = Arc::new(AtomicBool::new(!enabled));
    let handle = UpstreamHandle {
        shared: shared.clone(), stop: stop.clone(), data_dir: data_dir.clone(),
        device_id: device_id.clone(), device_name: device_name.clone(),
        fp_hex: fp_hex.clone(), tx: tx.clone(), ctx: ctx.clone(),
    };

    // UDP discovery worker: beacons every 2 s, answer probes, drop stale pending pairs.
    {
        let shared = shared.clone();
        let stop = stop.clone();
        let fp_hex = fp_hex.clone();
        let device_id = device_id.clone();
        let device_name = device_name.clone();
        let tx = tx.clone();
        let ctx = ctx.clone();
        thread::Builder::new().name("td-upstream-disc".into()).spawn(move || {
            let sock = match bind_discovery(DISCOVERY_PORT) {
                Ok(s) => s,
                Err(e) => {
                    let _ = tx.send(AppEvent::Net(crate::events::NetEvent::Error(format!("Android bridge UDP {DISCOVERY_PORT}: {e}"))));
                    return;
                }
            };
            let targets: Vec<SocketAddr> = local_broadcasts()
                .into_iter().map(|ip| SocketAddr::new(IpAddr::V4(ip), DISCOVERY_PORT)).collect();
            let mut buf = [0u8; 8192];
            let mut last_beacon = 0i64;
            while !stop.load(Ordering::Relaxed) {
                let now = now_ms();
                let (p, enabled) = { let s = shared.lock().unwrap(); (s.port, s.enabled) };
                if enabled && now - last_beacon >= 2000 {
                    last_beacon = now;
                    let msg = beacon_json(&fp_hex, &device_id, &device_name, p);
                    for t in &targets { let _ = sock.send_to(msg.as_bytes(), t); }
                    // Expire an unconfirmed pairing after 60 s.
                    let mut s = shared.lock().unwrap();
                    let expired = s.pending.as_ref().map(|x| now - x.started_ms > PAIR_TIMEOUT_MS as i64).unwrap_or(false);
                    if expired { s.pending = None; ctx.request_repaint(); }
                }
                match sock.recv_from(&mut buf) {
                    Ok((n, from)) => {
                        if let Ok(v) = serde_json::from_slice::<Value>(&buf[..n]) {
                            let t = v.get("t").and_then(Value::as_str).unwrap_or("");
                            if t == "probe" || t == "invite" {
                                let s = shared.lock().unwrap();
                                let reply = beacon_json(&fp_hex, &device_id, &device_name, s.port);
                                let _ = sock.send_to(reply.as_bytes(), from);
                            }
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => {}
                    Err(_) => thread::sleep(Duration::from_millis(100)),
                }
            }
        }).map_err(|e| e.to_string())?;
    }

    // TLS WSS server worker: one thread per connection, blocking with short read timeout.
    {
        let shared = shared.clone();
        let stop = stop.clone();
        let tx = tx.clone();
        let ctx = ctx.clone();
        let device_id = device_id.clone();
        let device_name = device_name.clone();
        let data_dir = data_dir.clone();
        let fp_hex = fp_hex.clone();
        thread::Builder::new().name("td-upstream-wss".into()).spawn(move || {
            let listener = match TcpListener::bind(("0.0.0.0", port)) {
                Ok(l) => l,
                Err(e) => {
                    let _ = shared.lock().map(|mut s| s.last_error = format!("WSS {port}: {e}"));
                    return;
                }
            };
            let _ = listener.set_nonblocking(true);
            let mut seq: u64 = 0;
            while !stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, peer)) => {
                        seq += 1;
                        let conn_id = seq;
                        let (out_tx, out_rx) = mpsc::channel::<String>();
                        {
                            let mut s = shared.lock().unwrap();
                            if s.connected.is_some() && s.pending.is_none() {
                                // one active Android session; politely refuse others
                                let _ = out_tx.send("{\"t\":\"error\",\"code\":\"busy\",\"message\":\"Another device is connected\"}".into());
                                continue;
                            }
                            s.conn_id = conn_id;
                            s.conn_tx = Some(out_tx.clone());
                        }
                        let shared2 = shared.clone();
                        let stop2 = stop.clone();
                        let tx2 = tx.clone();
                        let ctx2 = ctx.clone();
                        let did = device_id.clone();
                        let dname = device_name.clone();
                        let dir = data_dir.clone();
                        let fp = fp_hex.clone();
                        let ident = identity.clone();
                        thread::Builder::new().name(format!("td-upstream-conn-{conn_id}")).spawn(move || {
                            handle_connection(stream, peer, conn_id, out_rx, shared2, stop2, tx2, ctx2, ident, fp, did, dname, dir);
                        }).ok();
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(100)),
                    Err(_) => thread::sleep(Duration::from_millis(100)),
                }
            }
        }).map_err(|e| e.to_string())?;
    }
    Ok(handle)
}

#[allow(clippy::too_many_arguments)]
fn handle_connection(
    stream: TcpStream,
    peer: SocketAddr,
    conn_id: u64,
    out_rx: Receiver<String>,
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
    tx: Sender<AppEvent>,
    ctx: egui::Context,
    identity: Arc<Identity>,
    fp_hex: String,
    device_id: String,
    device_name: String,
    data_dir: PathBuf,
) {
    // On Windows, accepted sockets inherit the listener's non-blocking mode; switch back to blocking
    // so read timeouts work and TLS records are read reliably.
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let server_cfg = match crate::net::tls::server_config(&identity) {
        Ok(c) => c,
        Err(e) => { let _ = shared.lock().map(|mut s| s.last_error = e); return; }
    };
    let mut conn = rustls::ServerConnection::new(server_cfg).unwrap();
    let mut tls = rustls::StreamOwned::new(conn, stream);
    if ws_handshake(&mut tls).is_err() { return; }
    let _ = tls.sock.set_read_timeout(Some(Duration::from_millis(200)));

    let address = peer.ip().to_string();
    loop {
        if stop.load(Ordering::Relaxed) { break; }
        // Drain outbound messages queued by the UI / event loop.
        while let Ok(msg) = out_rx.try_recv() {
            if ws_write_text(&mut tls, &msg).is_err() { return; }
        }
        match ws_read_text(&mut tls) {
            Ok(Some(raw)) => {
                let msg: Value = match serde_json::from_str(&raw) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let t = msg.get("t").and_then(Value::as_str).unwrap_or("").to_string();
                let (close, mut replies, events) = dispatch(
                    &t, &msg, &address, conn_id, &shared, &fp_hex, &device_id, &device_name, &data_dir,
                );
                for r in replies.drain(..) {
                    if ws_write_text(&mut tls, &r).is_err() { return; }
                }
                for ev in events {
                    let _ = tx.send(ev);
                    ctx.request_repaint();
                }
                if close { break; }
            }
            Ok(None) => break,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => continue,
            Err(_) => break,
        }
    }
    let was_connected = {
        let mut s = shared.lock().unwrap();
        if s.conn_id == conn_id {
            s.conn_tx = None;
            s.pending = None;
            s.authed = false;
        }
        let c = s.connected.take();
        s.peer_accepts_clip = false;
        s.peer_images = false;
        c
    };
    if let Some((name, _os)) = was_connected {
        let _ = tx.send(AppEvent::UpstreamDisconnected { device: name });
        ctx.request_repaint();
    }
}

/// Pure protocol state machine — returns (close_socket, replies, events). Easy to unit test.
fn dispatch(
    t: &str,
    msg: &Value,
    address: &str,
    conn_id: u64,
    shared: &Arc<Mutex<Shared>>,
    fp_hex: &str,
    device_id: &str,
    device_name: &str,
    data_dir: &PathBuf,
) -> (bool, Vec<String>, Vec<AppEvent>) {
    let mut replies = Vec::new();
    let mut events = Vec::new();
    let str_field = |k: &str| msg.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let v = msg.get("v").and_then(Value::as_u64).unwrap_or(0);

    if t == "ping" {
        replies.push(json!({"t":"pong","ts":msg.get("ts")}).to_string());
        return (false, replies, events);
    }
    if t == "bye" {
        return (true, replies, events);
    }

    let mut s = shared.lock().unwrap();
    // ---- Pre-auth: pairing and hello ----
    if !s.authed {
        if t == "pair.start" {
            if v != PROTOCOL_VERSION as u64 {
                replies.push(json!({"t":"error","code":"version_mismatch","message":format!("This PC speaks protocol v{PROTOCOL_VERSION}")}).to_string());
                return (true, replies, events);
            }
            let id = str_field("id");
            let commit = str_field("commit");
            if id.is_empty() || commit.len() != 64 || !commit.bytes().all(|c| c.is_ascii_hexdigit()) {
                replies.push(json!({"t":"error","code":"bad_message","message":"pair.start needs id and commit"}).to_string());
                return (true, replies, events);
            }
            if s.pending.is_some() {
                replies.push(json!({"t":"error","code":"busy","message":"Another pairing is in progress"}).to_string());
                return (true, replies, events);
            }
            let nm = random_hex(16);
            s.pending = Some(PendingPair {
                conn_id, address: address.into(), id: id.clone(), name: str_field("name"),
                os: str_field("os"), commit, nm: nm.clone(), nw: None, code: None,
                confirmed: false, allowed: false, started_ms: now_ms(),
            });
            replies.push(json!({"t":"pair.nonce","nonce":nm,"os":"win"}).to_string());
            events.push(AppEvent::UpstreamPairCode { code: String::new(), device: id });
            return (false, replies, events);
        }
        if t == "pair.reveal" {
            let nw = str_field("nonce");
            let bad = s.pending.as_ref().map(|p| {
                p.conn_id != conn_id || p.nw.is_some() || nw.len() != 32
                    || commit_of(&nw).as_deref() != Some(p.commit.as_str())
            }).unwrap_or(true);
            if bad {
                s.pending = None;
                replies.push(json!({"t":"error","code":"pair_refused","message":"Nonce does not match the commitment"}).to_string());
                return (true, replies, events);
            }
            let p = s.pending.as_mut().unwrap();
            p.nw = Some(nw.clone());
            let code = sas_code(fp_hex, &nw, &p.nm).unwrap_or_default();
            p.code = Some(code.clone());
            let name = p.name.clone();
            events.push(AppEvent::UpstreamPairCode { code, device: name });
            return (false, replies, events);
        }
        if t == "pair.confirm" {
            let p = match &mut s.pending {
                Some(p) if p.conn_id == conn_id => p,
                _ => {
                    replies.push(json!({"t":"error","code":"bad_message","message":"pair.confirm without pair.start"}).to_string());
                    return (true, replies, events);
                }
            };
            p.confirmed = true;
            if p.allowed && p.code.is_some() {
                let p = s.pending.take().unwrap();
                let token = random_hex(32);
                let now = now_ms();
                s.paired.retain(|x| x.id != p.id);
                s.paired.push(PairedDevice {
                    id: p.id.clone(), name: p.name.clone(), os: p.os.clone(),
                    token_hash: bytes_hex(&sha256(token.as_bytes())), paired_at: now, last_seen: now,
                });
                save_paired(data_dir, &s.paired);
                replies.push(json!({"t":"pair.ok","token":token,"macId":device_id,"macName":device_name,"os":"win"}).to_string());
                events.push(AppEvent::Net(crate::events::NetEvent::PairingResult { ok: true, message: format!("Paired with {}", p.name) }));
            }
            return (false, replies, events);
        }
        if t == "pair.cancel" {
            s.pending = None;
            return (true, replies, events);
        }
        if t == "hello" {
            if v != PROTOCOL_VERSION as u64 {
                replies.push(json!({"t":"error","code":"version_mismatch","message":format!("This PC speaks protocol v{PROTOCOL_VERSION}")}).to_string());
                return (true, replies, events);
            }
            let id = str_field("id");
            let token = str_field("token");
            let entry = s.paired.iter_mut().find(|x| x.id == id);
            let ok = entry.as_ref().map(|x| x.token_hash == bytes_hex(&sha256(token.as_bytes()))).unwrap_or(false);
            if !ok {
                replies.push(json!({"t":"error","code":"bad_token","message":"Not paired with this computer"}).to_string());
                return (true, replies, events);
            }
            let e = entry.unwrap();
            e.last_seen = now_ms();
            if !str_field("name").is_empty() { e.name = str_field("name"); }
            if !str_field("os").is_empty() { e.os = str_field("os"); }
            let name = e.name.clone();
            let os = e.os.clone();
            save_paired(data_dir, &s.paired);
            s.pending = None;
            s.authed = true;
            s.connected = Some((name.clone(), os.clone()));
            replies.push(json!({
                "t":"welcome","v":PROTOCOL_VERSION,"macId":device_id,"macName":device_name,
                "os":"win","rc":1
            }).to_string());
            // Tell Android our policies and what this PC supports.
            replies.push(json!({"t":"clip.policy","accept":true,"images":false,"queue":true}).to_string());
            replies.push(json!({"t":"notif.policy","accept":true}).to_string());
            replies.push(json!({"t":"hub.policy","calls":false,"messages":false,"media":false,"files":false,"bt":false}).to_string());
            replies.push(json!({"t":"drop.who","members":[{"id":device_id,"name":device_name,"os":"win","online":true}]}).to_string());
            events.push(AppEvent::UpstreamConnected { device: name, os });
            return (false, replies, events);
        }
        replies.push(json!({"t":"error","code":"bad_message","message":format!("\"{t}\" is not allowed before welcome")}).to_string());
        return (true, replies, events);
    }

    // ---- Authenticated session ----
    let dev = s.connected.as_ref().map(|x| x.0.clone()).unwrap_or_default();
    match t {
        "clip.policy" => {
            s.peer_accepts_clip = msg.get("accept").and_then(Value::as_bool).unwrap_or(false);
            s.peer_images = msg.get("images").and_then(Value::as_bool).unwrap_or(false);
        }
        "clip" | "clip.queue" => {
            let text = if t == "clip" {
                msg.get("text").and_then(Value::as_str).unwrap_or("").to_string()
            } else {
                msg.get("items").and_then(Value::as_array).and_then(|a| a.last())
                    .and_then(|x| x.get("text")).and_then(Value::as_str).unwrap_or("").to_string()
            };
            if !text.is_empty() && text.len() <= 256 * 1024 {
                events.push(AppEvent::Net(crate::events::NetEvent::ClipReceived { from: dev, text }));
            }
        }
        "clip.request" => {
            events.push(AppEvent::UpstreamClipRequest);
        }
        "notif" => {
            let app = msg.get("appName").and_then(Value::as_str)
                .or_else(|| msg.get("app").and_then(Value::as_str)).unwrap_or("Android").to_string();
            let title = msg.get("title").and_then(Value::as_str).unwrap_or("").to_string();
            let body = msg.get("subtitle").and_then(Value::as_str)
                .filter(|x| !x.is_empty())
                .or_else(|| msg.get("body").and_then(Value::as_str))
                .unwrap_or("").to_string();
            if !title.is_empty() || !body.is_empty() {
                events.push(AppEvent::Net(crate::events::NetEvent::NotifyReceived {
                    from: format!("{dev} · {app}"), kind: "info".into(), title, body,
                }));
            }
        }
        "drop.msg" | "drop.msgs" => {
            let items: Vec<Value> = if t == "drop.msg" {
                msg.get("item").cloned().into_iter().collect()
            } else {
                msg.get("items").and_then(Value::as_array).cloned().unwrap_or_default()
            };
            for item in items.iter().take(150) {
                if let Some(text) = item.get("text").and_then(Value::as_str) {
                    if !text.is_empty() {
                        events.push(AppEvent::Net(crate::events::NetEvent::DropReceived { from: dev.clone(), text: text.into() }));
                    }
                }
            }
        }
        "drop.hi" => {
            events.push(AppEvent::UpstreamDropHi);
        }
        "drop.who" => {
            replies.push(json!({"t":"drop.who","members":[{"id":device_id,"name":device_name,"os":"win","online":true}]}).to_string());
        }
        "phone.info" => {
            let model = str_field("model");
            let maker = str_field("maker");
            let battery = msg.get("battery").and_then(Value::as_u64).unwrap_or(0);
            events.push(AppEvent::UpstreamPhoneInfo { model, maker, battery });
        }
        "hub.state" | "adb.state" | "clip.latest" | "pong" | "idle" => {}
        _ => {} // upstream has ~150 message types; ignore the ones this bridge doesn't implement yet
    }
    (false, replies, events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sas_code_and_commit_match_upstream_javascript() {
        let fp = "ab".repeat(32);
        let nw = "11".repeat(16);
        let nm = "22".repeat(16);
        assert_eq!(sas_code(&fp, &nw, &nm).as_deref(), Some("393880"));
        assert_eq!(commit_of(&nw).as_deref(), Some("b8f12ea8c9a95d4b4641b03d9fa5a71ad30b44ed6cd4bf793bbe1a5801b986d4"));
        let colon_fp: String = "ab:".repeat(32).trim_end_matches(':').to_string();
        assert_eq!(sas_code(&colon_fp.to_uppercase(), &nw, &nm).as_deref(), Some("393880"));
    }

    #[test]
    fn websocket_accept_matches_rfc6455() {
        assert_eq!(ws_accept("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }

    struct BufRw { read: std::io::Cursor<Vec<u8>>, write: Vec<u8> }
    impl Read for BufRw {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { self.read.read(b) }
    }
    impl Write for BufRw {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.write.extend_from_slice(b); Ok(b.len()) }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }

    #[test]
    fn websocket_frame_reads_masked_text_and_answers_ping() {
        let mut buf = Vec::new();
        // masked text "hello"
        let payload = b"hello";
        buf.push(0x81);
        buf.push(0x80 | payload.len() as u8);
        buf.extend_from_slice(&[0x37, 0xfa, 0x21, 0x3d]);
        for (i, b) in payload.iter().enumerate() { buf.push(b ^ [0x37, 0xfa, 0x21, 0x3d][i % 4]); }
        let mut rw = BufRw { read: std::io::Cursor::new(buf), write: Vec::new() };
        assert_eq!(ws_read_text(&mut rw).unwrap().as_deref(), Some("hello"));

        // masked ping "p" -> server writes an unmasked pong
        let mut ping = vec![0x89, 0x81, 0x01, 0x02, 0x03, 0x04, b'p' ^ 0x01];
        let mut rw2 = BufRw { read: std::io::Cursor::new(std::mem::take(&mut ping)), write: Vec::new() };
        assert_eq!(ws_read_text(&mut rw2).unwrap(), None);
        assert_eq!(rw2.write, vec![0x8a, 0x01, b'p']);
    }

    #[test]
    fn beacon_has_upstream_fields() {
        let b: Value = serde_json::from_str(&beacon_json(&"ab".repeat(32), "dev1", "My PC", 47840)).unwrap();
        assert_eq!(b["t"], "beacon");
        assert_eq!(b["v"], 1);
        assert_eq!(b["role"], "host");
        assert_eq!(b["os"], "win");
        assert_eq!(b["port"], 47840);
        assert_eq!(b["id"], "dev1");
        assert_eq!(b["name"], "My PC");
        assert_eq!(b["fp"].as_str().unwrap().len(), 64);
    }

    #[test]
    fn pairing_and_session_flow() {
        let shared = Arc::new(Mutex::new(Shared { enabled: true, port: DEFAULT_PORT, ..Shared::default() }));
        let fp = "ab".repeat(32);
        let dir = std::env::temp_dir().join(format!("tdn-upstream-{}", now_ms()));
        let handle = UpstreamHandle {
            shared: shared.clone(), stop: Arc::new(AtomicBool::new(false)), data_dir: dir.clone(),
            device_id: "pc-1".into(), device_name: "My PC".into(), fp_hex: fp.clone(),
            tx: mpsc::channel().0, ctx: egui::Context::default(),
        };
        let nw = "11".repeat(16);
        let start = json!({"t":"pair.start","v":1,"id":"phone-1","name":"Pixel","os":"android","commit":commit_of(&nw).unwrap()});
        let (close, replies, _events) = dispatch("pair.start", &start, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert!(!close && replies.len() == 1);
        let nm = serde_json::from_str::<Value>(&replies[0]).unwrap()["nonce"].as_str().unwrap().to_string();
        let expected = sas_code(&fp, &nw, &nm).unwrap();

        let reveal = json!({"t":"pair.reveal","nonce":nw});
        let (_c, _r, events) = dispatch("pair.reveal", &reveal, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert!(matches!(&events[0], AppEvent::UpstreamPairCode { code, .. } if code == &expected));

        handle.allow_pair(true);
        let confirm = json!({"t":"pair.confirm"});
        let (_c, replies, _e) = dispatch("pair.confirm", &confirm, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        let ok: Value = serde_json::from_str(&replies[0]).unwrap();
        assert_eq!(ok["t"], "pair.ok");
        let token = ok["token"].as_str().unwrap().to_string();

        // Bad token is refused, good token gets welcome + policies.
        let bad = json!({"t":"hello","v":1,"id":"phone-1","name":"Pixel","os":"android","token":"wrong"});
        let (c, replies, _e) = dispatch("hello", &bad, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert!(c && serde_json::from_str::<Value>(&replies[0]).unwrap()["code"] == "bad_token");

        let hello = json!({"t":"hello","v":1,"id":"phone-1","name":"Pixel","os":"android","token":token});
        let (c, replies, events) = dispatch("hello", &hello, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert!(!c && replies.len() >= 4);
        assert_eq!(serde_json::from_str::<Value>(&replies[0]).unwrap()["t"], "welcome");
        assert!(events.iter().any(|e| matches!(e, AppEvent::UpstreamConnected { device, .. } if device == "Pixel")));

        // Authenticated messages now route even though Android's `id` differs from our PC id.
        let clip = json!({"t":"clip","text":"hi from phone","ts":1,"o":"android"});
        let (_c, _r, events) = dispatch("clip", &clip, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert!(events.iter().any(|e| matches!(e, AppEvent::Net(crate::events::NetEvent::ClipReceived { text, .. }) if text == "hi from phone")));

        let notif = json!({"t":"notif","app":"Messages","appName":"Messages","title":"Alex","body":"hey","at":2});
        let (_c, _r, events) = dispatch("notif", &notif, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert!(events.iter().any(|e| matches!(e, AppEvent::Net(crate::events::NetEvent::NotifyReceived { title, .. }) if title == "Alex")));

        let drop = json!({"t":"drop.msg","item":{"id":"m1","text":"drop from phone"}});
        let (_c, _r, events) = dispatch("drop.msg", &drop, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert!(events.iter().any(|e| matches!(e, AppEvent::Net(crate::events::NetEvent::DropReceived { text, .. }) if text == "drop from phone")));

        let ping = json!({"t":"ping","ts":123});
        let (_c, replies, _e) = dispatch("ping", &ping, "192.168.1.9", 7, &shared, &fp, "pc-1", "My PC", &dir);
        assert_eq!(serde_json::from_str::<Value>(&replies[0]).unwrap()["t"], "pong");

        handle.forget("phone-1");
        assert!(handle.paired_list().is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    fn ws_write_masked<W: Write>(w: &mut W, opcode: u8, payload: &[u8]) {
        let mask = [0x11u8, 0x22, 0x33, 0x44];
        let mut head = vec![0x80 | opcode];
        let n = payload.len();
        if n < 126 { head.push(0x80 | n as u8); }
        else { head.push(0x80 | 126); head.extend_from_slice(&(n as u16).to_be_bytes()); }
        w.write_all(&head).unwrap();
        w.write_all(&mask).unwrap();
        let masked: Vec<u8> = payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]).collect();
        w.write_all(&masked).unwrap();
        w.flush().unwrap();
    }

    #[test]
    fn end_to_end_wss_pairing_and_session() {
        let dir = std::env::temp_dir().join(format!("tdn-upstream-e2e-{}", now_ms()));
        let ident = Arc::new(Identity::load_or_create(&dir).unwrap());
        let port = 47945;
        let (tx, rx) = mpsc::channel::<AppEvent>();
        let handle = start(port, true, ident.clone(), "pc-test".into(), "Test PC".into(),
            dir.clone(), tx, egui::Context::default()).unwrap();
        thread::sleep(Duration::from_millis(300));
        let fp = bytes_hex(&ident.fingerprint);

        let client = thread::spawn(move || {
            let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let (mut conn, seen_fp) = crate::net::tls::connect(stream, None).unwrap();
            conn.set_read_timeout(Some(Duration::from_millis(300)));
            assert_eq!(bytes_hex(&seen_fp), fp);
            let key = "dGhlIHNhbXBsZSBub25jZQ==";
            let req = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n");
            conn.write_all(req.as_bytes()).unwrap();
            conn.flush().unwrap();
            let mut head = Vec::new();
            let mut b = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                match conn.read_exact(&mut b) {
                    Ok(()) => head.push(b[0]),
                    Err(e) if e.kind() == io::ErrorKind::TimedOut || e.kind() == io::ErrorKind::WouldBlock => continue,
                    Err(e) => panic!("handshake response: {e}"),
                }
            }
            assert!(String::from_utf8_lossy(&head).contains("101 Switching Protocols"));

            let nw = "33".repeat(16);
            let start = json!({"t":"pair.start","v":1,"id":"phone-test","name":"Pixel","os":"android","commit":commit_of(&nw).unwrap()}).to_string();
            ws_write_masked(&mut conn, 0x1, start.as_bytes());
            let nonce_msg: Value = serde_json::from_str(&ws_read_text(&mut conn).unwrap().unwrap()).unwrap();
            assert_eq!(nonce_msg["t"], "pair.nonce");
            let nm = nonce_msg["nonce"].as_str().unwrap();
            let expected_code = sas_code(&fp, &nw, nm).unwrap();
            ws_write_masked(&mut conn, 0x1, json!({"t":"pair.reveal","nonce":nw}).to_string().as_bytes());
            ws_write_masked(&mut conn, 0x1, b"{\"t\":\"pair.confirm\"}");
            let ok: Value = serde_json::from_str(&ws_read_text(&mut conn).unwrap().unwrap()).unwrap();
            assert_eq!(ok["t"], "pair.ok");
            let token = ok["token"].as_str().unwrap().to_string();
            // Drain any queued reply frames until we see pair.ok (order is deterministic: only one).
            ws_write_masked(&mut conn, 0x1, json!({"t":"hello","v":1,"id":"phone-test","name":"Pixel","os":"android","token":token}).to_string().as_bytes());
            let welcome: Value = serde_json::from_str(&ws_read_text(&mut conn).unwrap().unwrap()).unwrap();
            assert_eq!(welcome["t"], "welcome");
            assert_eq!(welcome["macName"], "Test PC");
            ws_write_masked(&mut conn, 0x1, b"{\"t\":\"clip\",\"text\":\"hello from Android\",\"ts\":1,\"o\":\"android\"}");
            ws_write_masked(&mut conn, 0x1, b"{\"t\":\"ping\",\"ts\":77}");
            let mut got_pong = false;
            for _ in 0..8 {
                if let Some(txt) = ws_read_text(&mut conn).unwrap() {
                    let v: Value = serde_json::from_str(&txt).unwrap();
                    if v["t"] == "pong" && v["ts"] == 77 { got_pong = true; break; }
                }
            }
            assert!(got_pong);
            expected_code
        });

        // Wait for the pairing code event, then approve it (as the user does in Connection).
        let mut approved = false;
        let mut connected_seen = false;
        let mut clip_seen = false;
        let mut last_code = String::new();
        for _ in 0..80 {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(AppEvent::UpstreamPairCode { code, .. }) if !code.is_empty() && !approved => {
                    assert_eq!(code.len(), 6);
                    last_code = code;
                    handle.allow_pair(true);
                    approved = true;
                }
                Ok(AppEvent::UpstreamConnected { device, .. }) => { assert_eq!(device, "Pixel"); connected_seen = true; }
                Ok(AppEvent::Net(crate::events::NetEvent::ClipReceived { text, .. })) => { assert_eq!(text, "hello from Android"); clip_seen = true; }
                _ => {}
            }
            if connected_seen && clip_seen { break; }
        }
        assert!(approved && connected_seen && clip_seen);
        let expected_code = client.join().unwrap();
        assert_eq!(last_code, expected_code, "host and guest SAS codes must match");
        handle.set_enabled(false);
        let _ = fs::remove_dir_all(dir);
    }

}
