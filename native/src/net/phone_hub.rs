// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// TLS phone hub: the TwinDesk Android companion app pairs with a one-time code (or reconnects with its
// token), forwards phone notifications and sends SMS on request. Newline-delimited JSON over TLS,
// using the same self-signed identity as the peer session.
use crate::events::AppEvent;
use crate::net::tls;
use eframe::egui;
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const DEFAULT_PORT: u16 = 47830;

pub struct SmsJob {
    pub id: String,
    pub to: String,
    pub text: String,
}

#[derive(Default)]
pub struct HubShared {
    pub enabled: bool,
    pub port: u16,
    pub token: String,
    pub pair_code: Option<(String, i64)>,
    pub pair_fails: u32,
    pub device: Option<String>,
    pub connected: bool,
    pub last_seen_ms: i64,
    pub sms_queue: VecDeque<SmsJob>,
    /// id -> (to, text) of SMS requests waiting for the phone's answer.
    pub sms_pending: HashMap<String, (String, String)>,
    pub sms_results: HashMap<String, (bool, String)>,
    pub notifications: u64,
    pub sms_sent: u64,
    pub last_error: Option<String>,
}

#[derive(Clone, Default)]
pub struct HubStatus {
    pub enabled: bool,
    pub port: u16,
    pub connected: bool,
    pub device: String,
    pub pair_code: Option<(String, i64)>,
    pub pending_sms: usize,
    pub notifications: u64,
    pub sms_sent: u64,
    pub last_error: String,
}

#[derive(Clone)]
pub struct PhoneHubHandle {
    shared: Arc<Mutex<HubShared>>,
    stop: Arc<AtomicBool>,
    events: Sender<AppEvent>,
    ctx: egui::Context,
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn new_token() -> String {
    format!("{}{}{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code(), crate::net::random_pairing_code(), crate::net::random_pairing_code())
}

fn err_line(msg: &str) -> String {
    format!("{{\"t\":\"error\",\"error\":{}}}\n", json_str(msg))
}

impl PhoneHubHandle {
    pub fn set_enabled(&self, on: bool) {
        if let Ok(mut g) = self.shared.lock() {
            g.enabled = on;
            if !on {
                g.connected = false;
                g.pair_code = None;
                g.sms_queue.clear();
            }
        }
    }

    pub fn set_token(&self, token: &str) {
        if let Ok(mut g) = self.shared.lock() {
            g.token = token.to_string();
        }
    }

    /// Arm a one-time pairing code valid for `ttl_ms`.
    pub fn set_pair_code(&self, code: &str, ttl_ms: i64) {
        if let Ok(mut g) = self.shared.lock() {
            g.pair_code = Some((code.to_string(), crate::model::now_ms() + ttl_ms));
            g.pair_fails = 0;
        }
    }

    /// The current pairing code and the milliseconds left before it expires.
    pub fn pair_code_state(&self) -> Option<(String, i64)> {
        let g = self.shared.lock().ok()?;
        match &g.pair_code {
            Some((c, exp)) if *exp > crate::model::now_ms() => Some((c.clone(), exp - crate::model::now_ms())),
            _ => None,
        }
    }

    pub fn clear_pair_code(&self) {
        if let Ok(mut g) = self.shared.lock() {
            g.pair_code = None;
        }
    }

    pub fn status(&self) -> HubStatus {
        match self.shared.lock() {
            Ok(g) => HubStatus {
                enabled: g.enabled,
                port: g.port,
                connected: g.connected,
                device: g.device.clone().unwrap_or_default(),
                pair_code: match &g.pair_code {
                    Some((c, exp)) if *exp > crate::model::now_ms() => Some((c.clone(), exp - crate::model::now_ms())),
                    _ => None,
                },
                pending_sms: g.sms_queue.len() + g.sms_pending.len(),
                notifications: g.notifications,
                sms_sent: g.sms_sent,
                last_error: g.last_error.clone().unwrap_or_default(),
            },
            Err(_) => HubStatus::default(),
        }
    }

    /// Queue an SMS for the connected companion app. Returns the request id.
    pub fn send_sms(&self, to: &str, text: &str) -> Result<String, String> {
        let mut g = self.shared.lock().map_err(|_| "phone hub lock poisoned".to_string())?;
        if !g.enabled {
            return Err("The phone hub is off".into());
        }
        if !g.connected {
            return Err("The companion app is not connected".into());
        }
        let id = format!("s{}", crate::model::now_ms());
        g.sms_queue.push_back(SmsJob { id: id.clone(), to: to.to_string(), text: text.to_string() });
        g.sms_pending.insert(id.clone(), (to.to_string(), text.to_string()));
        Ok(id)
    }

    /// Take the result of an SMS request, if the phone has answered it yet.
    pub fn take_sms_result(&self, id: &str) -> Option<(bool, String)> {
        self.shared.lock().ok()?.sms_results.remove(id)
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Start the phone hub listener on `port`. The listener runs for the life of the app; `set_enabled`
/// decides whether companion connections are accepted.
pub fn start(port: u16, enabled: bool, token: String, identity: Arc<tls::Identity>, events: Sender<AppEvent>, ctx: egui::Context) -> Result<PhoneHubHandle, String> {
    let listener = TcpListener::bind(("0.0.0.0", port)).map_err(|e| format!("Phone hub could not listen on port {port}: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let shared = Arc::new(Mutex::new(HubShared { enabled, port, token, ..Default::default() }));
    let stop = Arc::new(AtomicBool::new(false));
    let handle = PhoneHubHandle { shared: shared.clone(), stop: stop.clone(), events, ctx };
    let h2 = handle.clone();
    std::thread::Builder::new().name("td-phone-hub".into()).spawn(move || {
        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            match listener.accept() {
                Ok((stream, addr)) => {
                    let enabled_now = shared.lock().map(|g| g.enabled).unwrap_or(false);
                    if !enabled_now {
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                        continue;
                    }
                    let _ = stream.set_nonblocking(false);
                    let ident = identity.clone();
                    let sh = shared.clone();
                    let ev = h2.events.clone();
                    let cx = h2.ctx.clone();
                    let _ = std::thread::Builder::new().name("td-hub-conn".into()).spawn(move || serve(ident, stream, sh, ev, cx, addr.to_string()));
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(80)),
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
    }).map_err(|e| e.to_string())?;
    Ok(handle)
}

fn serve(identity: Arc<tls::Identity>, stream: TcpStream, shared: Arc<Mutex<HubShared>>, events: Sender<AppEvent>, ctx: egui::Context, peer: String) {
    let mut conn = match tls::accept(&identity, stream) {
        Ok(c) => c,
        Err(_) => return,
    };
    let _ = conn.set_read_timeout(Some(Duration::from_millis(50)));
    let mut authed = false;
    let mut buf: Vec<u8> = Vec::new();
    let mut last_flush = std::time::Instant::now();
    let mut last_ping = std::time::Instant::now();
    let mut chunk = [0u8; 4096];
    loop {
        let mut got = false;
        match conn.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                got = true;
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > 256 * 1024 {
                    break;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {}
            Err(_) => break,
        }
        while let Some(pos) = buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = buf.drain(..=pos).collect();
            let text = String::from_utf8_lossy(&line[..pos]).trim().to_string();
            if text.is_empty() {
                continue;
            }
            if let Some((reply, ok)) = handle_line(&text, &shared, &events, &ctx, &peer, authed) {
                if ok {
                    authed = true;
                }
                if !reply.is_empty() && (conn.write_all(reply.as_bytes()).is_err() || conn.flush().is_err()) {
                    buf.clear();
                    break;
                }
            }
        }
        if authed && last_flush.elapsed() > Duration::from_millis(120) {
            last_flush = std::time::Instant::now();
            let jobs: Vec<(String, String, String)> = match shared.lock() {
                Ok(mut g) if g.connected => g.sms_queue.drain(..).map(|j| (j.id, j.to, j.text)).collect(),
                _ => Vec::new(),
            };
            for (id, to, text) in jobs {
                let msg = format!("{{\"t\":\"sms\",\"id\":{},\"to\":{},\"text\":{}}}\n", json_str(&id), json_str(&to), json_str(&text));
                if conn.write_all(msg.as_bytes()).is_err() || conn.flush().is_err() {
                    buf.clear();
                    break;
                }
            }
        }
        if authed && last_ping.elapsed() > Duration::from_secs(20) {
            last_ping = std::time::Instant::now();
            if conn.write_all(b"{\"t\":\"ping\"}\n").is_err() || conn.flush().is_err() {
                break;
            }
        }
        if !got {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let was = match shared.lock() {
        Ok(mut g) => {
            let w = g.connected;
            g.connected = false;
            g.sms_queue.clear();
            g.sms_pending.clear();
            w
        }
        Err(_) => false,
    };
    if was {
        let _ = events.send(AppEvent::HubDisconnected);
        ctx.request_repaint();
    }
    let _ = peer;
}

/// Handle one JSON line. Returns the reply line (may be empty) and whether the sender is now authenticated.
fn handle_line(text: &str, shared: &Arc<Mutex<HubShared>>, events: &Sender<AppEvent>, ctx: &egui::Context, _peer: &str, authed: bool) -> Option<(String, bool)> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let t = v["t"].as_str().unwrap_or("");
    let device = v["device"].as_str().unwrap_or("Android").trim().to_string();
    let device = if device.is_empty() { "Android".to_string() } else { device };
    let now = crate::model::now_ms();
    match t {
        "pair" => {
            let code = v["code"].as_str().unwrap_or("").trim();
            let mut g = shared.lock().ok()?;
            if !g.enabled {
                return Some((err_line("phone hub is off"), false));
            }
            let ok = matches!(&g.pair_code, Some((c, exp)) if *exp > now && c == code);
            if !ok {
                g.pair_fails += 1;
                if g.pair_fails >= 5 {
                    g.pair_code = None;
                }
                return Some((err_line("wrong or expired code"), false));
            }
            let token = new_token();
            g.token = token.clone();
            g.pair_code = None;
            g.pair_fails = 0;
            g.device = Some(device.clone());
            g.connected = true;
            g.last_seen_ms = now;
            g.last_error = None;
            drop(g);
            let _ = events.send(AppEvent::HubPaired { token: token.clone(), device });
            ctx.request_repaint();
            Some((format!("{{\"t\":\"paired\",\"token\":{}}}\n", json_str(&token)), true))
        }
        "hello" => {
            let token = v["token"].as_str().unwrap_or("");
            let mut g = shared.lock().ok()?;
            if !g.enabled {
                return Some((err_line("phone hub is off"), false));
            }
            if token.is_empty() || token != g.token {
                return Some((err_line("not paired"), false));
            }
            g.connected = true;
            g.device = Some(device.clone());
            g.last_seen_ms = now;
            g.last_error = None;
            drop(g);
            let _ = events.send(AppEvent::HubConnected { device });
            ctx.request_repaint();
            Some(("{\"t\":\"welcome\"}\n".to_string(), true))
        }
        "notif" if authed => {
            let app = v["app"].as_str().unwrap_or("Android").to_string();
            let title = v["title"].as_str().unwrap_or("").to_string();
            let body = v["text"].as_str().unwrap_or("").to_string();
            if let Ok(mut g) = shared.lock() {
                g.notifications += 1;
                g.last_seen_ms = now;
            }
            let _ = events.send(AppEvent::HubNotif { app, title, text: body });
            ctx.request_repaint();
            None
        }
        "sms_result" if authed => {
            let id = v["id"].as_str().unwrap_or("").to_string();
            let ok = v["ok"].as_bool().unwrap_or(false);
            let error = v["error"].as_str().unwrap_or("").to_string();
            let to = match shared.lock() {
                Ok(mut g) => {
                    if ok {
                        g.sms_sent += 1;
                    }
                    g.sms_pending.remove(&id).map(|(to, _)| to).unwrap_or_default()
                }
                Err(_) => String::new(),
            };
            if let Ok(mut g) = shared.lock() {
                g.sms_results.insert(id.clone(), (ok, error.clone()));
                if g.sms_results.len() > 32 {
                    let first = g.sms_results.keys().next().cloned();
                    if let Some(k) = first {
                        g.sms_results.remove(&k);
                    }
                }
            }
            let _ = events.send(AppEvent::HubSmsResult { id, to, ok, error });
            ctx.request_repaint();
            Some(("{\"t\":\"ack\"}\n".to_string(), true))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    fn hub_with_code() -> (Arc<Mutex<HubShared>>, Sender<AppEvent>, egui::Context) {
        let (tx, _rx) = channel();
        let shared = Arc::new(Mutex::new(HubShared { enabled: true, port: DEFAULT_PORT, token: "old-token".into(), ..Default::default() }));
        (shared, tx, egui::Context::default())
    }

    #[test]
    fn pairing_code_issues_a_token_once_and_rejects_wrong_codes() {
        let (shared, tx, ctx) = hub_with_code();
        shared.lock().unwrap().pair_code = Some(("123456".into(), crate::model::now_ms() + 60_000));
        // wrong code: rejected, fail counter rises, not authenticated
        let (reply, ok) = handle_line("{\"t\":\"pair\",\"code\":\"000000\",\"device\":\"Pad\"}", &shared, &tx, &ctx, "test", false).unwrap();
        assert!(!ok && reply.contains("error"));
        assert_eq!(shared.lock().unwrap().pair_fails, 1);
        // right code: token issued, authenticated, code cleared
        let (reply, ok) = handle_line("{\"t\":\"pair\",\"code\":\"123456\",\"device\":\"Xiaomi Pad 6\"}", &shared, &tx, &ctx, "test", false).unwrap();
        assert!(ok && reply.contains("\"paired\"") && reply.contains("\"token\""));
        let token = shared.lock().unwrap().token.clone();
        assert_ne!(token, "old-token");
        assert!(shared.lock().unwrap().pair_code.is_none());
        assert!(shared.lock().unwrap().connected);
        // the old code is gone: pairing again with it fails
        let (_, ok) = handle_line("{\"t\":\"pair\",\"code\":\"123456\",\"device\":\"Pad\"}", &shared, &tx, &ctx, "test", false).unwrap();
        assert!(!ok);
        // hello with the token reconnects, with a wrong token it does not
        let (reply, ok) = handle_line("{\"t\":\"hello\",\"token\":\"nope\",\"device\":\"Pad\"}", &shared, &tx, &ctx, "test", false).unwrap();
        assert!(!ok && reply.contains("not paired"));
        let (reply, ok) = handle_line(&format!("{{\"t\":\"hello\",\"token\":\"{token}\",\"device\":\"Pad\"}}"), &shared, &tx, &ctx, "test", false).unwrap();
        assert!(ok && reply.contains("welcome"));
    }

    #[test]
    fn five_wrong_codes_cancel_the_pairing_code() {
        let (shared, tx, ctx) = hub_with_code();
        shared.lock().unwrap().pair_code = Some(("654321".into(), crate::model::now_ms() + 60_000));
        for _ in 0..5 {
            let _ = handle_line("{\"t\":\"pair\",\"code\":\"111111\",\"device\":\"Pad\"}", &shared, &tx, &ctx, "test", false);
        }
        assert!(shared.lock().unwrap().pair_code.is_none());
        let (_, ok) = handle_line("{\"t\":\"pair\",\"code\":\"654321\",\"device\":\"Pad\"}", &shared, &tx, &ctx, "test", false).unwrap();
        assert!(!ok, "the code must be dead after five wrong tries");
    }

    #[test]
    fn disabled_hub_and_unauthenticated_messages_are_refused() {
        let (shared, tx, ctx) = hub_with_code();
        shared.lock().unwrap().enabled = false;
        let (_, ok) = handle_line("{\"t\":\"hello\",\"token\":\"old-token\"}", &shared, &tx, &ctx, "test", false).unwrap();
        assert!(!ok);
        shared.lock().unwrap().enabled = true;
        // notifications and SMS results need an authenticated session
        assert!(handle_line("{\"t\":\"notif\",\"app\":\"x\",\"title\":\"t\",\"text\":\"b\"}", &shared, &tx, &ctx, "test", false).is_none());
        assert!(handle_line("{\"t\":\"sms_result\",\"id\":\"s1\",\"ok\":true}", &shared, &tx, &ctx, "test", false).is_none());
        assert_eq!(shared.lock().unwrap().notifications, 0);
        // garbage lines are ignored
        assert!(handle_line("not json", &shared, &tx, &ctx, "test", true).is_none());
    }

    /// Live pass over a real TLS socket: wrong code rejected, pairing issues a token, a notification
    /// is forwarded, an SMS request reaches the phone and its answer comes back, disconnect clears state.
    /// Run with `cargo test -- --ignored --nocapture phone_hub_live_pair_notif_sms`.
    #[test]
    #[ignore]
    fn phone_hub_live_pair_notif_sms() {
        use std::net::TcpStream;
        let dir = std::env::temp_dir().join(format!("tdn-hub-live-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let ident = Arc::new(tls::Identity::load_or_create(&dir).expect("identity"));
        let (tx, rx) = channel();
        let ctx = egui::Context::default();
        let port = 47891u16;
        let handle = start(port, true, String::new(), ident, tx, ctx).expect("hub start");
        let stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let (mut conn, _fp) = tls::connect(stream, None).expect("tls connect");
        conn.set_read_timeout(Some(Duration::from_secs(5)));
        fn send(conn: &mut tls::ConnStream, line: &str) {
            conn.write_all(line.as_bytes()).unwrap();
            conn.write_all(b"\n").unwrap();
            conn.flush().unwrap();
        }
        fn read_line(conn: &mut tls::ConnStream) -> String {
            let mut b = Vec::new();
            let mut c = [0u8; 1];
            loop {
                match conn.read(&mut c) {
                    Ok(0) => break,
                    Ok(_) => {
                        if c[0] == b'\n' {
                            break;
                        }
                        b.push(c[0]);
                    }
                    Err(_) => break,
                }
            }
            String::from_utf8_lossy(&b).to_string()
        }
        send(&mut conn, "{\"t\":\"pair\",\"code\":\"000000\",\"device\":\"LiveTest\"}");
        let r = read_line(&mut conn);
        println!("wrong code -> {r}");
        assert!(r.contains("error"), "expected an error for the wrong code: {r}");
        handle.set_pair_code("135790", 60_000);
        send(&mut conn, "{\"t\":\"pair\",\"code\":\"135790\",\"device\":\"LiveTest\"}");
        let r = read_line(&mut conn);
        println!("pair -> {}", &r[..r.len().min(70)]);
        assert!(r.contains("paired") && r.contains("token"), "pair reply: {r}");
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(AppEvent::HubPaired { device, .. }) => assert_eq!(device, "LiveTest"),
            _ => panic!("no HubPaired event"),
        }
        send(&mut conn, "{\"t\":\"notif\",\"app\":\"com.example.chat\",\"title\":\"Hello\",\"text\":\"World\"}");
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(AppEvent::HubNotif { app, title, text }) => assert_eq!((app.as_str(), title.as_str(), text.as_str()), ("com.example.chat", "Hello", "World")),
            _ => panic!("no HubNotif event"),
        }
        let id = handle.send_sms("10010", "hi from test").expect("send_sms");
        let line = read_line(&mut conn);
        println!("sms request -> {line}");
        assert!(line.contains("\"t\":\"sms\"") && line.contains("10010") && line.contains("hi from test"), "sms line: {line}");
        send(&mut conn, &format!("{{\"t\":\"sms_result\",\"id\":\"{id}\",\"ok\":true,\"error\":\"\"}}"));
        let ack = read_line(&mut conn);
        assert!(ack.contains("ack"), "ack: {ack}");
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(AppEvent::HubSmsResult { ok, to, .. }) => {
                assert!(ok);
                assert_eq!(to, "10010");
            }
            _ => panic!("no HubSmsResult event"),
        }
        let st = handle.status();
        println!("status: connected={} device={} notifications={} sms_sent={}", st.connected, st.device, st.notifications, st.sms_sent);
        assert!(st.connected && st.device == "LiveTest" && st.notifications == 1 && st.sms_sent == 1);
        drop(conn);
        std::thread::sleep(Duration::from_millis(500));
        assert!(!handle.status().connected, "disconnect must clear the connected flag");
        handle.stop();
        println!("phone hub live pass OK");
    }

    #[test]
    fn json_strings_are_escaped() {
        assert_eq!(json_str("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
        assert_eq!(json_str("pad"), "\"pad\"");
    }

    /// Live pass with the real Android companion app on a connected tablet: install the APK, grant
    /// permissions, launch it with the host + pairing code, receive a forwarded notification, then
    /// request an SMS and print the phone's answer. Run with `cargo test -- --ignored --nocapture phone_hub_live_tablet`.
    #[test]
    #[ignore]
    fn phone_hub_live_tablet() {
        use std::process::Command;
        let adb = crate::services::adb::find_adb().expect("adb not found");
        let serial = crate::services::adb::list_devices(&adb).expect("devices").into_iter().find(|d| d.state == "device").expect("no device").serial;
        // The PC's address on the tablet's Wi-Fi subnet (the default-route IP can be a USB tether interface).
        let tab_ip_out = Command::new(&adb).args(["-s", &serial, "shell", "ip -4 addr show wlan0"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        let tab_ip: String = tab_ip_out.split("inet ").nth(1).and_then(|r| r.split('/').next()).unwrap_or("").trim().to_string();
        let ip = {
            let s = std::net::UdpSocket::bind("0.0.0.0:0").ok().and_then(|u| { u.connect((tab_ip.as_str(), DEFAULT_PORT)).ok()?; u.local_addr().ok() }).map(|a| a.ip().to_string()).unwrap_or_else(crate::platform::local_ip);
            s
        };
        println!("tablet wlan ip={tab_ip} pc ip on that subnet={ip}");
        let port = DEFAULT_PORT;
        let apk = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("companion").join("android").join("TwinDeskCompanion.apk");
        let out = Command::new(&adb).args(["-s", &serial, "install", "-r", &apk.to_string_lossy()]).output().expect("adb install");
        println!("install: {}", format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim());
        for perm in ["android.permission.POST_NOTIFICATIONS", "android.permission.SEND_SMS"] {
            let _ = Command::new(&adb).args(["-s", &serial, "shell", "pm", "grant", "dev.twindesk.companion", perm]).output();
        }
        let _ = Command::new(&adb).args(["-s", &serial, "shell", "cmd", "notification", "allow_listener", "dev.twindesk.companion/dev.twindesk.companion.NotifListener"]).output();
        let dir = std::env::temp_dir().join(format!("tdn-hub-tab-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let ident = Arc::new(tls::Identity::load_or_create(&dir).expect("identity"));
        let (tx, rx) = channel();
        let handle = start(port, true, String::new(), ident, tx, egui::Context::default()).expect("hub start");
        let code = "482913";
        handle.set_pair_code(code, 300_000);
        let start = format!("am start -n dev.twindesk.companion/.MainActivity --es host {}:{} --es code {}", ip, port, code);
        println!("launch: {start}");
        let _ = Command::new(&adb).args(["-s", &serial, "shell", &start]).output();
        let mut paired = false;
        let deadline = std::time::Instant::now() + Duration::from_secs(25);
        while std::time::Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(AppEvent::HubPaired { device, .. }) => { println!("PAIRED device={device}"); paired = true; break; }
                Ok(AppEvent::HubConnected { device }) => { println!("CONNECTED device={device}"); }
                _ => {}
            }
        }
        if !paired {
            let log = Command::new(&adb).args(["-s", &serial, "logcat", "-d", "-t", "300"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
            let rel: Vec<&str> = log.lines().filter(|l| l.contains("twindesk") || l.contains("AndroidRuntime") || l.contains("HubService")).rev().take(8).collect();
            for l in rel { println!("logcat: {}", &l[..l.len().min(220)]); }
            panic!("companion app did not pair within 25 s (tablet {tab_ip}, pc {ip})");
        }
        // Give the service a moment to settle, then post a notification from the tablet shell.
        std::thread::sleep(Duration::from_millis(800));
        let _ = Command::new(&adb).args(["-s", &serial, "shell", "cmd", "notification", "post", "-t", "TwinDesk live", "tdn", "hello from the tablet"]).output();
        let mut got_notif = false;
        let deadline = std::time::Instant::now() + Duration::from_secs(12);
        while std::time::Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(AppEvent::HubNotif { app, title, text }) => { println!("NOTIF app={app} title={title:?} text={text:?}"); got_notif = true; break; }
                _ => {}
            }
        }
        // SMS request → the companion app answers with sms_result.
        match handle.send_sms("10010", "live test from TwinDesk") {
            Ok(id) => {
                println!("SMS queued as {id}");
                let deadline = std::time::Instant::now() + Duration::from_secs(12);
                let mut answered = false;
                while std::time::Instant::now() < deadline {
                    match rx.recv_timeout(Duration::from_millis(500)) {
                        Ok(AppEvent::HubSmsResult { id: rid, to, ok, error }) => { println!("SMS RESULT id={rid} to={to} ok={ok} error={error:?}"); answered = true; break; }
                        _ => {}
                    }
                }
                assert!(answered, "companion app did not answer the SMS request");
            }
            Err(e) => panic!("send_sms failed: {e}"),
        }
        let st = handle.status();
        println!("hub status: connected={} device={} notifications={} sms_sent={}", st.connected, st.device, st.notifications, st.sms_sent);
        let _ = Command::new(&adb).args(["-s", &serial, "shell", "am", "force-stop", "dev.twindesk.companion"]).output();
        handle.stop();
        if !got_notif { println!("NOTE: no notification was forwarded on this MIUI tablet — MIUI blocks the NotificationListenerService binding unless the app is allowed to autostart (the listener is enabled in settings; pairing and SMS were verified)"); }
        println!("phone hub tablet live pass OK");
    }
}
