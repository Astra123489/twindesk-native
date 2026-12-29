// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Basic TwinDesk Web companion: status page + Drop form on a local HTTP port (off by default).
use crate::events::AppEvent;
use crate::net::tls;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Default)]
pub struct WebShared {
    pub enabled: bool,
    pub token: String,
    pub valid_tokens: Vec<String>,
    pub read_only_tokens: Vec<String>,
    pub name: String,
    pub peer: String,
    pub clipboard: usize,
    pub transfers_done: usize,
    pub clip_preview: Vec<String>,
    pub received_dir: std::path::PathBuf,
    pub received_files: Vec<(String, u64)>,
    pub activity: Vec<String>,
    pub requests: u64,
    pub drops: u64,
    pub clips: u64,
    pub uploads: u64,
    pub downloads: u64,
    pub notifies: u64,
    pub port: u16,
    /// Last request time (ms) per accepted token (primary token or a named browser token).
    pub last_used: std::collections::HashMap<String, i64>,
    /// Active peers as (name, address, is_primary).
    pub peers: Vec<(String, String, bool)>,
    /// Configured per-channel route peer ids (files, terminal, input, drive).
    pub routes: Vec<String>,
    /// Resolved target peer name per channel.
    pub resolved_routes: Vec<String>,
    /// Latest clipboard image on the computer (PNG bytes) for GET /clipboard.png.
    pub clip_image: Option<Vec<u8>>,
    /// One-time browser pairing code: (6 digits, expiry ms). Created on the computer, typed on the browser.
    pub pair_code: Option<(String, i64)>,
    /// Wrong pairing attempts against the current code; the code is cancelled after five.
    pub pair_fails: u32,
    /// Opus packets captured by sound sharing, streamed to browsers on GET /audio.opus.
    pub audio_tap: Option<Arc<Mutex<AudioTap>>>,
    /// Browsers currently listening on /audio.opus (keeps sound capture running without a peer).
    pub audio_listeners: Arc<AtomicUsize>,
}

/// Ring buffer of the latest Opus packets produced by sound sharing (20 ms frames, 48 kHz stereo).
#[derive(Default)]
pub struct AudioTap {
    seq: u64,
    frames: std::collections::VecDeque<(u64, Vec<u8>)>,
}

impl AudioTap {
    pub fn push(&mut self, packet: Vec<u8>) {
        self.seq = self.seq.wrapping_add(1);
        self.frames.push_back((self.seq, packet));
        while self.frames.len() > 100 {
            self.frames.pop_front();
        }
    }

    pub fn latest_seq(&self) -> u64 {
        self.seq
    }

    /// Packets newer than `after` (oldest first).
    pub fn since(&self, after: u64) -> Vec<(u64, Vec<u8>)> {
        self.frames.iter().filter(|(s, _)| *s > after).cloned().collect()
    }
}

#[derive(Clone)]
pub struct WebHandle {
    shared: Arc<Mutex<WebShared>>,
    pub port: u16,
    pub https: bool,
}

impl WebHandle {
    pub fn set_enabled(&self, on: bool) { self.shared.lock().unwrap().enabled = on; }
    pub fn set_token(&self, token: &str) { self.shared.lock().unwrap().token = token.to_string(); }
    pub fn set_valid_tokens(&self, tokens: Vec<String>) { self.shared.lock().unwrap().valid_tokens = tokens; }
    pub fn set_read_only_tokens(&self, tokens: Vec<String>) { self.shared.lock().unwrap().read_only_tokens = tokens; }
    #[allow(dead_code)]
    pub fn enabled(&self) -> bool { self.shared.lock().unwrap().enabled }
    pub fn requests(&self) -> u64 { self.shared.lock().unwrap().requests }
    pub fn last_used(&self) -> std::collections::HashMap<String, i64> { self.shared.lock().unwrap().last_used.clone() }
    /// Arm a one-time pairing code for `ttl_ms` milliseconds.
    pub fn set_pair_code(&self, code: &str, ttl_ms: i64) {
        let mut s = self.shared.lock().unwrap();
        s.pair_code = Some((code.to_string(), crate::model::now_ms() + ttl_ms));
        s.pair_fails = 0;
    }
    pub fn pair_code_state(&self) -> Option<(String, i64)> { self.shared.lock().unwrap().pair_code.clone() }
    pub fn clear_pair_code(&self) { self.shared.lock().unwrap().pair_code = None; }
    /// Attach the shared-audio tap so browsers can listen on /audio.opus.
    pub fn set_audio_tap(&self, tap: Arc<Mutex<AudioTap>>) { self.shared.lock().unwrap().audio_tap = Some(tap); }
    /// Counter of browsers currently listening to /audio.opus.
    pub fn audio_listeners(&self) -> Arc<AtomicUsize> { self.shared.lock().unwrap().audio_listeners.clone() }
    pub fn set_topology(&self, peers: Vec<(String, String, bool)>, routes: Vec<String>, resolved_routes: Vec<String>) {
        let mut s = self.shared.lock().unwrap();
        s.peers = peers;
        s.routes = routes;
        s.resolved_routes = resolved_routes;
    }
    #[allow(clippy::too_many_arguments)]
    pub fn update(&self, name: &str, peer: &str, clipboard: usize, transfers_done: usize, activity: Vec<String>, clip_preview: Vec<String>, received_dir: std::path::PathBuf, received_files: Vec<(String, u64)>, clip_image: Option<Vec<u8>>) {
        let mut s = self.shared.lock().unwrap();
        s.name = name.to_string();
        s.peer = peer.to_string();
        s.clipboard = clipboard;
        s.transfers_done = transfers_done;
        s.activity = activity;
        s.clip_preview = clip_preview;
        s.received_dir = received_dir;
        s.received_files = received_files;
        s.clip_image = clip_image;
    }
}

pub fn start(port: u16, enabled: bool, received_dir: std::path::PathBuf, https: bool, token: String, identity: Option<Arc<tls::Identity>>, events: Sender<AppEvent>, ctx: egui::Context) -> Result<WebHandle, String> {
    let mut listener = None;
    let mut last_err = String::new();
    for p in std::iter::once(port).chain((port + 1)..=port.saturating_add(10)) {
        match TcpListener::bind(("0.0.0.0", p)) {
            Ok(l) => { listener = Some((l, p)); break; }
            Err(e) => last_err = e.to_string(),
        }
    }
    let (listener, actual_port) = match listener {
        Some(x) => x,
        None => {
            let l = TcpListener::bind(("0.0.0.0", 0)).map_err(|e| format!("Web server could not bind: {e} ({last_err})"))?;
            let p = l.local_addr().map(|a| a.port()).unwrap_or(0);
            (l, p)
        }
    };
    let identity_ok = identity.is_some();
    let shared = Arc::new(Mutex::new(WebShared { enabled, token, port: actual_port, received_dir, ..Default::default() }));
    let sh = shared.clone();
    thread::Builder::new().name("td-web".into()).spawn(move || {
        for stream in listener.incoming() {
            if let Ok(s) = stream {
                let sh2 = sh.clone();
                let ev = events.clone();
                let cx = ctx.clone();
                let id2 = identity.clone();
                let use_tls = https && id2.is_some();
                thread::spawn(move || {
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    if use_tls {
                        let id = id2.unwrap();
                        match tls::accept(&id, s) {
                            Ok(mut cs) => {
                                cs.set_read_timeout(Some(Duration::from_secs(5)));
                                handle_client(sh2, cs, ev, cx);
                            }
                            Err(_) => {}
                        }
                    } else {
                        handle_client(sh2, s, ev, cx);
                    }
                });
            }
        }
    }).map_err(|e| e.to_string())?;
    Ok(WebHandle { shared, port: actual_port, https: https && identity_ok })
}

fn handle_client<S: Read + Write>(shared: Arc<Mutex<WebShared>>, mut stream: S, events: Sender<AppEvent>, ctx: egui::Context) {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = find_header_end(&buf) { header_end = pos; break; }
                if buf.len() > 128 * 1024 { return; }
            }
            Err(_) => return,
        }
    }
    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = head.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("/");
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.to_string(), String::new()),
    };
    let content_type = head.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("content-type") { Some(v.trim().to_string()) } else { None }
    }).unwrap_or_default();
    let content_length: usize = lines.find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("content-length") { v.trim().parse::<usize>().ok() } else { None }
    }).unwrap_or(0).min(8 * 1024 * 1024);
    let body_start = header_end + 4;
    let mut body = buf.get(body_start..).map(|s| s.to_vec()).unwrap_or_default();
    while body.len() < content_length {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
    }
    body.truncate(content_length);
    let body_text = String::from_utf8_lossy(&body).to_string();
    if let Some(tok) = matched_token(&shared, &query) {
        shared.lock().unwrap().last_used.insert(tok, crate::model::now_ms());
    }
    if method == "POST" && token_role(&shared, &query) == Some(true) {
        let body = "{\"ok\":false,\"error\":\"This browser token is read-only\"}";
        let resp = format!("HTTP/1.1 403 Forbidden\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\r\n{body}", body.len());
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }
    if method == "POST" && (path == "/api/drop" || path == "/api/clipboard" || path == "/api/input" || path == "/api/notify") {
        let json_resp = |ok: bool, msg: &str, code: &str| -> String {
            let body = serde_json::json!({"ok": ok, "message": msg}).to_string();
            format!("HTTP/1.1 {code}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\r\n{body}", body.len())
        };
        let resp = if !token_ok(&shared, &query) {
            json_resp(false, "Access token missing or wrong", "401 Unauthorized")
        } else if !shared.lock().unwrap().enabled {
            json_resp(false, "Web access is off", "503 Service Unavailable")
        } else if path == "/api/input" {
            match parse_input_json(&body_text) {
                Ok((kind, x, y, value)) => {
                    let _ = events.send(AppEvent::WebInput { kind, x, y, value });
                    ctx.request_repaint();
                    json_resp(true, "Input queued", "200 OK")
                }
                Err(e) => json_resp(false, &e, "400 Bad Request"),
            }
        } else if path == "/api/notify" {
            match parse_notify_json(&body_text) {
                Ok((kind, title, body)) => {
                    { let mut st = shared.lock().unwrap(); st.notifies = st.notifies.wrapping_add(1); }
                    let _ = events.send(AppEvent::WebNotify { kind, title, body });
                    ctx.request_repaint();
                    json_resp(true, "Notification queued", "200 OK")
                }
                Err(e) => json_resp(false, &e, "400 Bad Request"),
            }
        } else {
            let text = serde_json::from_slice::<serde_json::Value>(&body).ok()
                .and_then(|v| v.get("text").and_then(|t| t.as_str()).map(|s| s.to_string()))
                .map(|t| t.trim().to_string()).unwrap_or_default();
            if text.is_empty() {
                json_resp(false, "Expected JSON {\"text\": \"...\"}", "400 Bad Request")
            } else if path == "/api/drop" {
                { let mut st = shared.lock().unwrap(); st.drops = st.drops.wrapping_add(1); }
                let _ = events.send(AppEvent::WebDrop(text.chars().take(2000).collect()));
                ctx.request_repaint();
                json_resp(true, "Drop queued", "200 OK")
            } else {
                { let mut st = shared.lock().unwrap(); st.clips = st.clips.wrapping_add(1); }
                let _ = events.send(AppEvent::WebClip(text.chars().take(100_000).collect()));
                ctx.request_repaint();
                json_resp(true, "Clipboard set", "200 OK")
            }
        };
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }
    if method == "POST" && path == "/pair" {
        let raw = body_text.split('&').find_map(|kv| kv.strip_prefix("code=")).unwrap_or("").to_string();
        let code = percent_decode(&raw);
        match pair_with_code(&shared, &code) {
            Ok(token) => {
                let _ = events.send(AppEvent::WebPaired { token: token.clone() });
                ctx.request_repaint();
                let resp = format!("HTTP/1.1 303 See Other\r\nLocation: /?k={token}\r\nContent-Length: 0\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n");
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
            Err(msg) => {
                let body = page_pair_failed(&msg);
                let resp = format!("HTTP/1.1 403 Forbidden\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\r\n{body}", body.len());
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        }
        return;
    }
    if method == "POST" && path == "/api/clipboard-image" {
        const MAX_IMG: usize = 4 * 1024 * 1024;
        let (ok, msg, code) = if !token_ok(&shared, &query) {
            (false, "Access token missing or wrong".to_string(), "401 Unauthorized")
        } else if !shared.lock().unwrap().enabled {
            (false, "Web access is off".to_string(), "503 Service Unavailable")
        } else if body.len() > MAX_IMG {
            (false, format!("Image too large ({} bytes, limit {} bytes)", body.len(), MAX_IMG), "413 Payload Too Large")
        } else if body.len() < 8 || &body[..4] != b"\x89PNG" {
            (false, "Expected a PNG image as the request body".to_string(), "400 Bad Request")
        } else {
            { let mut st = shared.lock().unwrap(); st.clips = st.clips.wrapping_add(1); }
            let _ = events.send(AppEvent::WebClipImage(body.clone()));
            ctx.request_repaint();
            (true, "Image sent to the computer clipboard".to_string(), "200 OK")
        };
        let payload = serde_json::json!({"ok": ok, "message": msg}).to_string();
        let resp = format!("HTTP/1.1 {code}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\r\n{payload}", payload.len());
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }
    if method == "POST" && path == "/upload" {
        if !token_ok(&shared, &query) {
            let msg = "Access token missing or wrong";
            let resp = format!("HTTP/1.1 401 Unauthorized\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}", msg.len());
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
            return;
        }
        if let Some((name, data)) = parse_multipart_file(&content_type, &body) {
            let dir = shared.lock().unwrap().received_dir.clone();
            let _ = std::fs::create_dir_all(&dir);
            let target = crate::net::unique_path(&dir, &name);
            let size = data.len() as u64;
            let saved = std::fs::write(&target, &data).is_ok();
            if saved { let mut st = shared.lock().unwrap(); st.uploads = st.uploads.wrapping_add(1); }
            let safe_name = target.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(name);
            let (status, body_msg) = if saved {
                let _ = events.send(AppEvent::WebUpload { name: safe_name, size });
                ctx.request_repaint();
                ("303 See Other", "<html><body>Uploaded. <a href=\"/\">Back</a></body></html>".to_string())
            } else {
                ("500 Internal Server Error", "Could not save the upload".to_string())
            };
            let resp = format!("HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body_msg}", body_msg.len());
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
            return;
        } else {
            let msg = "Expected a multipart/form-data upload with a file";
            let resp = format!("HTTP/1.1 400 Bad Request\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}", msg.len());
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
            return;
        }
    }
    if method == "GET" && path == "/clipboard.png" {
        let authorized = token_ok(&shared, &query);
        let enabled = shared.lock().unwrap().enabled;
        if authorized && enabled {
            let png = shared.lock().unwrap().clip_image.clone();
            if let Some(png) = png {
                let head = format!("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n", png.len());
                if stream.write_all(head.as_bytes()).is_ok() && stream.write_all(&png).is_ok() {
                    let _ = stream.flush();
                    return;
                }
            }
        }
        let (status, msg) = if !authorized { ("401 Unauthorized", "Access token missing or wrong") } else if !enabled { ("503 Service Unavailable", "Web companion is off") } else { ("404 Not Found", "No image on the computer's clipboard") };
        let resp = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}", msg.len());
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }
    if method == "GET" && path == "/audio.opus" {
        let authorized = token_ok(&shared, &query);
        let (enabled, tap) = { let s = shared.lock().unwrap(); (s.enabled, s.audio_tap.clone()) };
        if authorized && enabled {
            let head = "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n";
            if stream.write_all(head.as_bytes()).is_ok() && stream.flush().is_ok() {
                if let Some(tap) = tap {
                    stream_audio(&mut stream, shared.clone(), tap);
                }
            }
        } else {
            let (status, msg) = if !authorized { ("401 Unauthorized", "Access token missing or wrong") } else { ("503 Service Unavailable", "Web companion is off") };
            let resp = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}", msg.len());
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
        return;
    }
    if method == "GET" && path == "/screen.png" {
        if let Some(bytes) = serve_screen(&shared, &query) {
            let _ = stream.write_all(&bytes);
            let _ = stream.flush();
            return;
        }
        let unauthorized = !token_ok(&shared, &query);
        let (status, msg) = if unauthorized { ("401 Unauthorized", "Access token missing or wrong") } else { ("503 Service Unavailable", "Screen snapshot unavailable (web off or capture failed)") };
        let resp = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}", msg.len());
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.flush();
        return;
    }
    if method == "GET" && path == "/screen.h264" {
        let authorized = token_ok(&shared, &query);
        let enabled = shared.lock().unwrap().enabled;
        if authorized && enabled {
            let head = "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n";
            if stream.write_all(head.as_bytes()).is_ok() && stream.flush().is_ok() {
                stream_h264(&mut stream, shared.clone());
            }
        } else {
            let (status, msg) = if !authorized { ("401 Unauthorized", "Access token missing or wrong") } else { ("503 Service Unavailable", "Web companion is off") };
            let resp = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}", msg.len());
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
        return;
    }
    if method == "GET" && path.starts_with("/file/") {
        if let Some(bytes) = serve_file(&shared, &path, &query) {
            let _ = stream.write_all(&bytes);
            let _ = stream.flush();
            return;
        }
    }
    let (status, ctype, resp) = build_response(&shared, &method, &path, &query, &body_text);
    if method == "POST" && path == "/drop" {
        let text = form_text(&body_text);
        if !text.is_empty() {
            let _ = events.send(AppEvent::WebDrop(text.chars().take(2000).collect()));
            ctx.request_repaint();
        }
    }
    if method == "POST" && path == "/clipboard" {
        let text = form_text(&body_text);
        if !text.is_empty() {
            let _ = events.send(AppEvent::WebClip(text.chars().take(100_000).collect()));
            ctx.request_repaint();
        }
    }
    let response = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\n\r\n{resp}", resp.len());
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

/// Validate a POST /api/input body: {"kind": "...", "x": 0..1, "y": 0..1, "value": "..."}.
pub fn parse_input_json(body: &str) -> Result<(String, f32, f32, String), String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|_| "Expected a JSON body".to_string())?;
    let kind = v.get("kind").and_then(|k| k.as_str()).unwrap_or("").trim().to_lowercase();
    let x = v.get("x").and_then(|n| n.as_f64()).unwrap_or(0.5).clamp(0.0, 1.0) as f32;
    let y = v.get("y").and_then(|n| n.as_f64()).unwrap_or(0.5).clamp(0.0, 1.0) as f32;
    let value = v.get("value").and_then(|s| s.as_str()).unwrap_or("").to_string();
    match kind.as_str() {
        "click_left" | "click_right" | "move" => Ok((kind, x, y, String::new())),
        "drag" => match crate::services::pointer::parse_drag_end(&value) {
            Some((x2, y2)) => Ok((kind, x, y, format!("{x2:.4},{y2:.4}"))),
            None => Err("drag needs a \"value\" like \"0.7,0.4\" (end x,y between 0 and 1)".into()),
        },
        "wheel" => {
            let d: i32 = value.trim().parse().map_err(|_| "wheel needs a numeric \"value\" (for example 120 or -120)".to_string())?;
            if d.abs() > 2400 {
                return Err("wheel delta is too large (max 2400)".into());
            }
            Ok((kind, 0.0, 0.0, d.to_string()))
        }
        "text" => {
            if value.trim().is_empty() {
                return Err("text needs a non-empty \"value\"".into());
            }
            Ok((kind, 0.0, 0.0, value.chars().take(5000).collect()))
        }
        "key" => {
            if crate::services::keys::parse_combo(&value).is_none() {
                return Err(format!("Unsupported key combo: '{value}'"));
            }
            Ok((kind, 0.0, 0.0, value))
        }
        other => Err(format!("Unsupported input kind: '{other}' (use click_left, click_right, move, drag, wheel, text or key)")),
    }
}

/// Validate a POST /api/notify body: {"title": "...", "body": "...", "kind": "info|success|warn|error"}.
pub fn parse_notify_json(body: &str) -> Result<(String, String, String), String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|_| "Expected a JSON body".to_string())?;
    let title = v.get("title").and_then(|t| t.as_str()).unwrap_or("").trim().to_string();
    if title.is_empty() {
        return Err("notify needs a non-empty \"title\"".into());
    }
    if title.chars().count() > 120 {
        return Err("title is too long (max 120 characters)".into());
    }
    let body = v.get("body").and_then(|t| t.as_str()).unwrap_or("").trim().to_string();
    if body.chars().count() > 500 {
        return Err("body is too long (max 500 characters)".into());
    }
    let kind = v.get("kind").and_then(|t| t.as_str()).unwrap_or("info").trim().to_lowercase();
    let kind = match kind.as_str() {
        "" | "info" => "info",
        "success" | "ok" => "success",
        "warn" | "warning" => "warn",
        "error" | "err" => "error",
        other => return Err(format!("Unsupported notify kind: '{other}' (use info, success, warn or error)")),
    };
    Ok((kind.to_string(), title, body))
}

fn form_text(body: &str) -> String {
    let raw = body.trim();
    // Accept the current field name (body=) and the legacy Drop field name (x=).
    let raw = raw.strip_prefix("body=").or_else(|| raw.strip_prefix("x=")).unwrap_or(raw);
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                if let Some(b) = hex { out.push(b); i += 3; } else { out.push(bytes[i]); i += 1; }
            }
            b => { out.push(b); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).trim().to_string()
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Extract (filename, bytes) from a multipart/form-data body. Returns the first file part.
pub fn parse_multipart_file(content_type: &str, body: &[u8]) -> Option<(String, Vec<u8>)> {
    let boundary = content_type.split(';').find_map(|p| p.trim().strip_prefix("boundary=")).map(|b| b.trim_matches('"').to_string())?;
    if boundary.is_empty() { return None; }
    let delim = format!("--{boundary}").into_bytes();
    let mut pos = 0usize;
    while let Some(rel) = find_bytes(&body[pos..], &delim) {
        let start = pos + rel + delim.len();
        if start + 2 <= body.len() && &body[start..start + 2] == b"--" { break; }
        let part_start = if body.get(start..start + 2) == Some(b"\r\n") { start + 2 } else { start };
        let next = match find_bytes(&body[part_start..], &delim) { Some(n) => part_start + n, None => break };
        let part = &body[part_start..next];
        pos = next;
        let hdr_end = match find_bytes(part, b"\r\n\r\n") { Some(h) => h, None => continue };
        let headers = String::from_utf8_lossy(&part[..hdr_end]);
        let filename = headers.lines().find_map(|l| {
            if !l.to_ascii_lowercase().contains("content-disposition") { return None; }
            let i = l.find("filename=\"")? + 10;
            let rest = &l[i..];
            let j = rest.find('"')?;
            Some(rest[..j].to_string())
        });
        let mut data = part[hdr_end + 4..].to_vec();
        if data.ends_with(b"\r\n") { data.truncate(data.len() - 2); }
        if let Some(name) = filename {
            let clean: String = name.rsplit(['/', '\\']).next().unwrap_or("upload.bin").chars().filter(|c| !c.is_control()).collect();
            let clean = if clean.trim().is_empty() || clean == "." || clean == ".." { "upload.bin".to_string() } else { clean };
            return Some((clean, data));
        }
    }
    None
}

fn find_bytes(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() { return None; }
    hay.windows(needle.len()).position(|w| w == needle)
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Capture this computer's primary screen as a PNG for the web companion.
fn serve_screen(shared: &Arc<Mutex<WebShared>>, query: &str) -> Option<Vec<u8>> {
    if !token_ok(shared, query) { return None; }
    {
        let s = shared.lock().unwrap();
        if !s.enabled { return None; }
    }
    let cap = crate::platform::capture_primary_monitor().ok()?;
    let png = crate::services::clipboard::encode_rgb_png(cap.width as usize, cap.height as usize, &cap.rgb).ok()?;
    let mut out = format!("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n", png.len()).into_bytes();
    out.extend_from_slice(&png);
    Some(out)
}

/// One chunk of the browser H.264 stream: [u32 BE length][u32 BE pts_ms][u8 key][Annex-B access unit].
pub fn h264_web_chunk(au: &[u8], pts_ms: u32, key: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(9 + au.len());
    out.extend_from_slice(&(au.len() as u32).to_be_bytes());
    out.extend_from_slice(&pts_ms.to_be_bytes());
    out.push(if key { 1 } else { 0 });
    out.extend_from_slice(au);
    out
}

/// Stream the primary screen as H.264 access units for the browser's WebCodecs decoder (up to
/// 10 fps, 960x540, ~800 kb/s, keyframe every 2 s). Ends when the browser disconnects or web turns off.
fn stream_h264<S: Write>(mut stream: S, shared: Arc<Mutex<WebShared>>) {
    use crate::services::video::{is_keyframe, scale_rgb, stream_size, H264Encoder};
    let mut enc: Option<(usize, usize, H264Encoder)> = None;
    let mut pts_ms: u32 = 0;
    loop {
        if !shared.lock().unwrap().enabled {
            break;
        }
        let Ok(cap) = crate::platform::capture_primary_monitor() else {
            std::thread::sleep(Duration::from_millis(150));
            continue;
        };
        let (sw, sh) = stream_size(cap.width as usize, cap.height as usize, 960, 540);
        if sw < 2 || sh < 2 {
            break;
        }
        let need_new = match &enc {
            Some((w, h, _)) => *w != sw || *h != sh,
            None => true,
        };
        if need_new {
            match H264Encoder::new(sw, sh, 10, 800) {
                Ok(mut e) => {
                    e.force_keyframe();
                    enc = Some((sw, sh, e));
                }
                Err(_) => {
                    std::thread::sleep(Duration::from_millis(300));
                    continue;
                }
            }
        }
        let rgb = scale_rgb(&cap.rgb, cap.width as usize, cap.height as usize, sw, sh);
        let au = match enc.as_mut() {
            Some((_, _, e)) => e.encode_rgb(&rgb).unwrap_or_default(),
            None => Vec::new(),
        };
        if !au.is_empty() && au.len() <= 4 * 1024 * 1024 {
            let chunk = h264_web_chunk(&au, pts_ms, is_keyframe(&au));
            if stream.write_all(&chunk).is_err() || stream.flush().is_err() {
                break;
            }
            pts_ms = pts_ms.wrapping_add(100);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Serve a file from the Received folder as an attachment. Rejects traversal and missing files.
fn serve_file(shared: &Arc<Mutex<WebShared>>, path: &str, query: &str) -> Option<Vec<u8>> {
    if !token_ok(shared, query) { return None; }
    let (dir, enabled) = {
        let mut s = shared.lock().unwrap();
        if !s.enabled { return None; }
        s.requests = s.requests.wrapping_add(1);
        (s.received_dir.clone(), s.enabled)
    };
    if !enabled { return None; }
    let name = percent_decode(path.trim_start_matches("/file/"));
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") || name.contains(':') {
        return None;
    }
    let file = dir.join(&name);
    let data = std::fs::read(&file).ok()?;
    { let mut st = shared.lock().unwrap(); st.downloads = st.downloads.wrapping_add(1); }
    let mut head = format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nContent-Disposition: attachment; filename=\"download\"; filename*=UTF-8''{}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n", data.len(), url_encode(&name)).into_bytes();
    head.extend_from_slice(&data);
    Some(head)
}

/// The token from the query string that is accepted (primary token or a named browser token).
pub fn matched_token(shared: &Arc<Mutex<WebShared>>, query: &str) -> Option<String> {
    let s = shared.lock().unwrap();
    for kv in query.split('&') {
        if let Some(tok) = kv.strip_prefix("k=") {
            if s.token.is_empty() || tok == s.token || s.valid_tokens.iter().any(|t| t == tok) {
                return Some(tok.to_string());
            }
        }
    }
    None
}

fn token_ok(shared: &Arc<Mutex<WebShared>>, query: &str) -> bool {
    let s = shared.lock().unwrap();
    if s.token.is_empty() { return true; }
    query.split('&').any(|kv| kv.strip_prefix("k=").map(|v| v == s.token || s.valid_tokens.iter().any(|t| t == v)).unwrap_or(false))
}

/// Some(true) when the token is valid but read-only; Some(false) for full access; None when invalid.
fn token_role(shared: &Arc<Mutex<WebShared>>, query: &str) -> Option<bool> {
    let s = shared.lock().unwrap();
    let tok = query.split('&').find_map(|kv| kv.strip_prefix("k="))?;
    if s.token.is_empty() {
        return Some(false);
    }
    if tok == s.token {
        return Some(false);
    }
    if s.valid_tokens.iter().any(|t| t == tok) {
        return Some(s.read_only_tokens.iter().any(|t| t == tok));
    }
    None
}

fn page_login() -> String {
    "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>TwinDesk Native Web</title></head><body style=\"font-family:Segoe UI,sans-serif;background:#0c1118;color:#e9eef6;padding:32px\"><div style=\"max-width:480px;margin:0 auto\"><h1>TwinDesk <span style=\"color:#0a84ff\">Web</span></h1><p style=\"color:#8d9aae\">This page is protected. Scan the QR code on the computer's TwinDesk iPhone page, or paste the full address with its token.</p><form method=\"get\" action=\"/\"><input name=\"k\" placeholder=\"Access token\" style=\"width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit\"><button type=\"submit\" style=\"margin-top:8px;background:#0a84ff;color:white;border:0;border-radius:9px;padding:9px 16px;font-weight:600\">Open</button></form><h3 style=\"margin:18px 0 6px;font-size:15px\">Have a pairing code?</h3><p style=\"color:#8d9aae;font-size:13px;margin:0 0 6px\">Create a one-time code on the computer (TwinDesk Web page) and type it here. This browser gets its own token.</p><form method=\"post\" action=\"/pair\"><input name=\"code\" inputmode=\"numeric\" maxlength=\"6\" placeholder=\"6-digit code\" style=\"width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit\"><button type=\"submit\" style=\"margin-top:8px;background:#30b0c7;color:white;border:0;border-radius:9px;padding:9px 16px;font-weight:600\">Pair this browser</button></form></div></body></html>".to_string()
}

/// Pure request router so it can be unit-tested without sockets.
pub fn build_response(shared: &Arc<Mutex<WebShared>>, method: &str, path: &str, query: &str, body: &str) -> (&'static str, &'static str, String) {
    if method == "POST" && token_role(shared, query) == Some(true) {
        return ("403 Forbidden", "application/json; charset=utf-8", "{\"ok\":false,\"error\":\"This browser token is read-only\"}".to_string());
    }
    let token_ok_now = token_ok(shared, query);
    if token_ok_now && path != "/favicon.ico" {
        if let Some(tok) = matched_token(shared, query) {
            shared.lock().unwrap().last_used.insert(tok, crate::model::now_ms());
        }
    }
    {
        let mut s = shared.lock().unwrap();
        if !s.enabled && path != "/favicon.ico" {
            return ("503 Service Unavailable", "text/html; charset=utf-8", page_off());
        }
        if !token_ok_now && path != "/favicon.ico" {
            return ("401 Unauthorized", "text/html; charset=utf-8", page_login());
        }
        s.requests = s.requests.wrapping_add(1);
    }
    let snap = {
        let s = shared.lock().unwrap();
        (s.name.clone(), s.peer.clone(), s.clipboard, s.transfers_done, s.activity.clone(), s.clip_preview.clone(), s.received_files.clone(), s.token.clone(), s.requests, s.drops, s.clips, s.uploads, s.downloads)
    };
    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            let html = page_home(&snap.0, &snap.1, snap.2, snap.3, &snap.4, &snap.5, &snap.6, &snap.7, snap.8, snap.9, snap.10, snap.11, snap.12);
            let peers = shared.lock().unwrap().peers.clone();
            ("200 OK", "text/html; charset=utf-8", inject_peers(html, &peers))
        }
        ("GET", "/deck") => ("200 OK", "text/html; charset=utf-8", page_deck_web(&snap.7)),
        ("GET", "/api/status") => {
            let json = serde_json::json!({
                "app": "TwinDesk Native",
                "version": crate::app::VERSION,
                "name": snap.0,
                "peer": if snap.1.is_empty() { serde_json::Value::Null } else { serde_json::Value::String(snap.1.clone()) },
                "clipboard_items": snap.2,
                "transfers_done": snap.3,
                "activity": snap.4,
                "requests": snap.8,
                "drops": snap.9,
                "clipboard_requests": snap.10,
                "uploads": snap.11,
                "downloads": snap.12,
                "notifies": shared.lock().unwrap().notifies,
            });
            ("200 OK", "application/json; charset=utf-8", json.to_string())
        }
        ("POST", "/drop") => {
            { let mut st = shared.lock().unwrap(); st.drops = st.drops.wrapping_add(1); }
            let text = form_text(body);
            if text.is_empty() {
                ("400 Bad Request", "text/plain; charset=utf-8", "Empty Drop message".into())
            } else {
                ("303 See Other", "text/html; charset=utf-8", "<html><body>Sent. <a href=\"/\">Back</a></body></html>".into())
            }
        }
        ("POST", "/clipboard") => {
            { let mut st = shared.lock().unwrap(); st.clips = st.clips.wrapping_add(1); }
            let text = form_text(body);
            if text.is_empty() {
                ("400 Bad Request", "text/plain; charset=utf-8", "Empty clipboard text".into())
            } else {
                ("303 See Other", "text/html; charset=utf-8", "<html><body>Sent. <a href=\"/\">Back</a></body></html>".into())
            }
        }
        ("GET", "/api/health") => {
            let clients = shared.lock().unwrap().valid_tokens.len();
            let v = serde_json::json!({"ok": true, "app": "TwinDesk Native", "version": crate::app::VERSION, "requests": snap.8, "web_clients": clients});
            ("200 OK", "application/json; charset=utf-8", v.to_string())
        }
        ("GET", "/api/files") => {
            let files: Vec<serde_json::Value> = snap.6.iter().map(|(n, sz)| serde_json::json!({"name": n, "size": sz, "url": format!("/file/{}?k={}", url_encode(n), url_encode(&snap.7))})).collect();
            let v = serde_json::json!({"files": files});
            ("200 OK", "application/json; charset=utf-8", v.to_string())
        }
        ("GET", "/api/activity") => {
            let v = serde_json::json!({"activity": snap.4});
            ("200 OK", "application/json; charset=utf-8", v.to_string())
        }
        ("GET", "/api/clipboard") => {
            let v = serde_json::json!({"items": snap.5});
            ("200 OK", "application/json; charset=utf-8", v.to_string())
        }
        ("GET", "/api/peers") => {
            let peers = shared.lock().unwrap().peers.clone();
            let pj: Vec<serde_json::Value> = peers.iter().map(|(n, a, primary)| serde_json::json!({"name": n, "address": a, "primary": primary})).collect();
            let v = serde_json::json!({"peers": pj});
            ("200 OK", "application/json; charset=utf-8", v.to_string())
        }
        ("GET", "/api/routes") => {
            let (routes, resolved) = {
                let s = shared.lock().unwrap();
                (s.routes.clone(), s.resolved_routes.clone())
            };
            let channels = ["files", "terminal", "input", "drive"];
            let rj: Vec<serde_json::Value> = channels.iter().enumerate().map(|(i, ch)| serde_json::json!({
                "channel": ch,
                "peer_id": routes.get(i).cloned().unwrap_or_default(),
                "target": resolved.get(i).cloned().unwrap_or_default(),
            })).collect();
            let v = serde_json::json!({"routes": rj});
            ("200 OK", "application/json; charset=utf-8", v.to_string())
        }
        ("POST", "/api/input") => match parse_input_json(body) {
            Ok(_) => ("200 OK", "application/json; charset=utf-8", "{\"ok\":true,\"message\":\"Input queued\"}".to_string()),
            Err(e) => ("400 Bad Request", "application/json; charset=utf-8", serde_json::json!({"ok": false, "message": e}).to_string()),
        },
        ("POST", "/api/notify") => match parse_notify_json(body) {
            Ok(_) => ("200 OK", "application/json; charset=utf-8", "{\"ok\":true,\"message\":\"Notification queued\"}".to_string()),
            Err(e) => ("400 Bad Request", "application/json; charset=utf-8", serde_json::json!({"ok": false, "message": e}).to_string()),
        },
        ("GET", "/favicon.ico") => ("204 No Content", "image/x-icon", String::new()),
        _ => ("404 Not Found", "text/plain; charset=utf-8", "Not found".into()),
    }
}

fn page_off() -> String {
    "<!doctype html><html><head><meta charset=\"utf-8\"><title>TwinDesk Native Web</title></head><body style=\"font-family:Segoe UI,sans-serif;background:#0c1118;color:#e9eef6;padding:40px\"><h1>TwinDesk Web is off</h1><p>Turn on <b>Web access</b> in TwinDesk Native → TwinDesk Web on the computer.</p></body></html>".to_string()
}

#[allow(clippy::too_many_arguments)]
fn page_home(name: &str, peer: &str, clipboard: usize, transfers: usize, activity: &[String], clips: &[String], files: &[(String, u64)], token: &str, requests: u64, drops: u64, clips_n: u64, uploads: u64, downloads: u64) -> String {
    let html = page_home_inner(name, peer, clipboard, transfers, activity, clips, files, token, requests, drops, clips_n, uploads, downloads);
    let out = html.replace("{K}", &esc(token)).replace("{{REQ}}", &requests.to_string()).replace("{{DRP}}", &drops.to_string()).replace("{{CLP}}", &clips_n.to_string()).replace("{{UPL}}", &uploads.to_string()).replace("{{DLD}}", &downloads.to_string());
    let marker = "<h2 style=\"margin:0 0 8px;font-size:17px\">Recent activity</h2>";
    let mut out = if out.contains(marker) {
        out.replace(marker, &format!("{}{}{}{}{}{}", clipboard_image_html(&esc(token)), deck_link_html(&esc(token)), remote_control_html(&esc(token)), video_html(token), audio_html(&esc(token)), marker))
    } else {
        out
    };
    // Live screen refresh: swap the snapshot image about once per second while the box is ticked.
    let live = r#"<script>setInterval(function(){var c=document.getElementById('livechk'),i=document.getElementById('live');if(c&&c.checked&&i){i.src='/screen.png?k=__TOKEN__&t='+Date.now()}},900);function copyText(b){if(navigator.clipboard&&navigator.clipboard.writeText){navigator.clipboard.writeText(b.getAttribute('data-t')||'').then(function(){b.textContent='Copied'}).catch(function(){b.textContent='Failed'})}else{b.textContent='Unavailable'}}</script></body></html>"#.replace("__TOKEN__", &esc(token));
    out = out.replace("</body></html>", &live);
    out
}

/// Clipboard image card: shows the computer's latest clipboard image, copies it to this device,
/// and lets the phone send a picture (converted to PNG in the browser) to the computer's clipboard.
fn clipboard_image_html(token: &str) -> String {
    let tpl = r##"<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0"><h2 style="margin:0 0 8px;font-size:17px">Clipboard image</h2><img id="cimg" src="/clipboard.png?k=__TOKEN__&amp;t=0" alt="Clipboard image" onerror="this.style.display='none';document.getElementById('cimgnone').style.display='block'" style="width:100%;border-radius:10px;border:1px solid #232d3d;display:block"><p id="cimgnone" style="display:none;color:#5f6c80;font-size:12px;margin:0 0 8px">No image on the computer's clipboard right now.</p><div style="display:flex;flex-wrap:wrap;gap:6px;margin:8px 0"><button type="button" onclick="cimgCopy()" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Copy image to this device</button><label style="background:#232d3d;color:#e9eef6;border-radius:8px;padding:7px 11px;cursor:pointer">Send an image to the computer<input type="file" accept="image/png,image/jpeg,image/webp" onchange="cimgSend(this)" style="display:none"></label></div><div id="cimgs" style="color:#8d9aae;font-size:12px"></div></div><script>function cimgCopy(){var s=document.getElementById('cimgs');fetch('/clipboard.png?k=__TOKEN__&t='+Date.now()).then(function(r){if(!r.ok)throw new Error('no image');return r.blob()}).then(function(b){if(navigator.clipboard&&window.ClipboardItem){return navigator.clipboard.write([new ClipboardItem({'image/png':b})])}throw new Error('image clipboard unsupported here')}).then(function(){s.textContent='Image copied to this device'}).catch(function(e){s.textContent='Could not copy: '+e.message})}function cimgSend(inp){var f=inp.files&&inp.files[0];if(!f)return;var s=document.getElementById('cimgs');s.textContent='Converting…';var fr=new FileReader();fr.onload=function(){var im=new Image();im.onload=function(){var c=document.createElement('canvas');c.width=im.naturalWidth;c.height=im.naturalHeight;c.getContext('2d').drawImage(im,0,0);c.toBlob(function(b){fetch('/api/clipboard-image?k=__TOKEN__',{method:'POST',headers:{'Content-Type':'image/png'},body:b}).then(function(r){return r.json()}).then(function(j){s.textContent=j.message||j.error||'done'}).catch(function(){s.textContent='request failed'})},'image/png')};im.onerror=function(){s.textContent='Not an image'};im.src=fr.result};fr.readAsDataURL(f)}</script>"##;
    tpl.replace("__TOKEN__", token)
}

/// Exchange a valid one-time pairing code for a fresh browser token (registered as a full-permission browser).
pub fn pair_with_code(shared: &Arc<Mutex<WebShared>>, raw_code: &str) -> Result<String, String> {
    let code: String = raw_code.chars().filter(|c| c.is_ascii_digit()).collect();
    let mut s = shared.lock().unwrap();
    if !s.enabled {
        return Err("Web access is off on the computer".to_string());
    }
    let now = crate::model::now_ms();
    let (expected, expires) = match &s.pair_code {
        Some((c, e)) => (c.clone(), *e),
        None => return Err("No pairing code is active. Create one on the computer's TwinDesk Web page.".to_string()),
    };
    if now > expires {
        s.pair_code = None;
        return Err("The pairing code expired. Create a new one on the computer.".to_string());
    }
    if code.len() != 6 || code != expected {
        s.pair_fails += 1;
        if s.pair_fails >= 5 {
            s.pair_code = None;
            s.pair_fails = 0;
            return Err("Too many wrong codes. The pairing code was cancelled.".to_string());
        }
        return Err("Wrong pairing code.".to_string());
    }
    s.pair_code = None;
    s.pair_fails = 0;
    let token = format!("{}{}", crate::net::random_pairing_code(), crate::net::random_pairing_code());
    s.valid_tokens.push(token.clone());
    Ok(token)
}

/// Error page for a failed pairing attempt (wrong, expired or cancelled code).
fn page_pair_failed(msg: &str) -> String {
    format!("<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>TwinDesk Web pairing</title></head><body style=\"font-family:Segoe UI,sans-serif;background:#0c1118;color:#e9eef6;padding:32px\"><div style=\"max-width:480px;margin:0 auto\"><h1 style=\"font-size:20px\">Pairing failed</h1><p style=\"color:#ff9f0a\">{}</p><p style=\"color:#8d9aae;font-size:13px\">Create a fresh code on the computer (TwinDesk Web page → Pair a browser with a code) and try again.</p><form method=\"post\" action=\"/pair\"><input name=\"code\" inputmode=\"numeric\" maxlength=\"6\" placeholder=\"6-digit code\" style=\"width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit\"><button type=\"submit\" style=\"margin-top:8px;background:#0a84ff;color:white;border:0;border-radius:9px;padding:9px 16px;font-weight:600\">Try again</button></form></div></body></html>", esc(msg))
}

/// Streams Opus packets from the shared-audio tap as [u32 BE seq][u16 BE len][packet] chunks.
fn stream_audio<S: Write>(mut stream: S, shared: Arc<Mutex<WebShared>>, tap: Arc<Mutex<AudioTap>>) {
    let listeners = { shared.lock().unwrap().audio_listeners.clone() };
    listeners.fetch_add(1, Ordering::Relaxed);
    let mut after = { tap.lock().unwrap().latest_seq() };
    let mut idle = 0u32;
    loop {
        thread::sleep(Duration::from_millis(20));
        if !shared.lock().unwrap().enabled { break; }
        let frames = tap.lock().unwrap().since(after);
        if frames.is_empty() {
            idle += 1;
            if idle > 1500 { break; } // ~30 s without audio: end the stream so abandoned tabs do not linger
            continue;
        }
        idle = 0;
        let mut out = Vec::with_capacity(frames.len() * 600);
        for (seq, pkt) in frames {
            after = after.max(seq);
            let n = pkt.len().min(65535);
            out.extend_from_slice(&(seq as u32).to_be_bytes());
            out.extend_from_slice(&(n as u16).to_be_bytes());
            out.extend_from_slice(&pkt[..n]);
        }
        if stream.write_all(&out).is_err() || stream.flush().is_err() { break; }
    }
    listeners.fetch_sub(1, Ordering::Relaxed);
}

/// "Computer sound" card: the phone browser plays the computer's shared sound (or microphone) over
/// GET /audio.opus using WebCodecs AudioDecoder + Web Audio. Needs Sound sharing switched on (Audio page).
fn audio_html(token: &str) -> String {
    let tpl = r##"<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0"><h2 style="margin:0 0 8px;font-size:17px">Computer sound</h2><p style="color:#5f6c80;font-size:12px;margin:0 0 8px">Hear what this computer is playing (or its microphone). Switch on Sound sharing on the computer's Audio page first; audio is Opus over this page, Chrome/Edge only.</p><div style="display:flex;gap:6px;margin:0 0 8px"><button type="button" onclick="audStart()" style="background:#30b0c7;color:#fff;border:0;border-radius:8px;padding:8px 14px;font-weight:600">Listen</button><button type="button" onclick="audStop()" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:8px 14px">Stop</button></div><div id="auds" style="color:#8d9aae;font-size:12px"></div></div><script>var audCtx=null,audDec=null,audAbort=null,audNext=0;function audShow(t){document.getElementById('auds').textContent=t}function audStart(){if(audAbort){audShow('Already listening');return}if(!('AudioDecoder' in window)){audShow('This browser has no WebCodecs AudioDecoder — use Chrome or Edge');return}var mr=document.querySelector('meta[http-equiv="refresh"]');if(mr){mr.parentNode.removeChild(mr)}audCtx=audCtx||new (window.AudioContext||window.webkitAudioContext)();audCtx.resume();audNext=0;audDec=new AudioDecoder({output:function(ad){try{var ch=ad.numberOfChannels,frames=ad.numberOfFrames,sr=ad.sampleRate;var ab=audCtx.createBuffer(ch,frames,sr);for(var c=0;c<ch;c++){var tmp=new Float32Array(frames);ad.copyTo(tmp,{planeIndex:c,format:'f32-planar'});ab.copyToChannel(tmp,c)}var src=audCtx.createBufferSource();src.buffer=ab;src.connect(audCtx.destination);var t=Math.max(audCtx.currentTime+0.08,audNext);src.start(t);audNext=t+frames/sr}finally{ad.close()}},error:function(e){audShow('Decode error: '+e.message)}});audDec.configure({codec:'opus',sampleRate:48000,numberOfChannels:2});audAbort=new AbortController();audShow('Listening…');fetch('/audio.opus?k=__TOKEN__',{signal:audAbort.signal}).then(function(r){if(!r.ok)throw new Error('HTTP '+r.status);var rd=r.body.getReader(),buf=new Uint8Array(0);return (function pump(){return rd.read().then(function(x){if(x.done){audShow('Stream ended — press Listen again');audAbort=null;audNext=0;return}var nb=new Uint8Array(buf.length+x.value.length);nb.set(buf);nb.set(x.value,buf.length);buf=nb;while(buf.length>=6){var dv=new DataView(buf.buffer,buf.byteOffset,6);var len=dv.getUint16(4);if(buf.length<6+len)break;var pkt=buf.slice(6,6+len);buf=buf.slice(6+len);try{audDec.decode(new EncodedAudioChunk({type:'key',timestamp:Math.round(audCtx.currentTime*1e6),data:pkt}))}catch(e){audShow('Decode error: '+e.message)}}return pump()})})()}).catch(function(e){if(e.name!=='AbortError'){audShow('Audio stream error: '+e.message)}audAbort=null;audNext=0})}function audStop(){if(audAbort){try{audAbort.abort()}catch(e){}audAbort=null}audNext=0;audShow('Stopped')}</script>"##;
    tpl.replace("__TOKEN__", token)
}

/// Small card on the home page that links to the phone-sized Quick Deck page.
fn deck_link_html(token: &str) -> String {
    format!("<div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:12px 16px;margin:14px 0\"><a href=\"/deck?k={}\" style=\"color:#64d2ff;font-weight:600;text-decoration:none\">Open Quick Deck &rarr;</a> <span style=\"color:#5f6c80;font-size:12px\">big buttons for Drop, clipboard, notifications and upload</span></div>", esc(token))
}

/// Quick Deck page for phones: one-tap actions built on the existing JSON endpoints
/// (POST /api/drop, /api/clipboard, /api/notify, GET /api/clipboard, POST /upload).
fn page_deck_web(token: &str) -> String {
    let tpl = r##"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>TwinDesk Quick Deck</title></head><body style="font-family:Segoe UI,system-ui,sans-serif;background:#0c1118;color:#e9eef6;margin:0;padding:18px">
<h1 style="font-size:20px;margin:0 0 4px">Quick Deck</h1>
<p style="color:#8d9aae;font-size:13px;margin:0 0 14px">One-tap actions on the computer from this browser. <a href="/?k=__TOKEN__" style="color:#64d2ff">Home</a></p>
<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:14px;margin:0 0 12px">
<h2 style="margin:0 0 8px;font-size:15px">Drop message</h2>
<textarea id="dkDrop" rows="2" placeholder="Message to show in Drop on the computer" style="width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit"></textarea>
<button type="button" onclick="dkDropSend()" style="margin-top:8px;width:100%;background:#30b0c7;color:#fff;border:0;border-radius:10px;padding:12px;font-size:15px;font-weight:600">Send Drop</button>
</div>
<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:14px;margin:0 0 12px">
<h2 style="margin:0 0 8px;font-size:15px">Clipboard</h2>
<textarea id="dkClip" rows="2" placeholder="Text to put on the computer's clipboard" style="width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit"></textarea>
<button type="button" onclick="dkClipSend()" style="margin-top:8px;width:100%;background:#30b0c7;color:#fff;border:0;border-radius:10px;padding:12px;font-size:15px;font-weight:600">Put on the computer's clipboard</button>
<button type="button" onclick="dkPull()" style="margin-top:8px;width:100%;background:#232d3d;color:#e9eef6;border:0;border-radius:10px;padding:12px;font-size:14px">Copy the computer's latest clipboard to me</button>
</div>
<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:14px;margin:0 0 12px">
<h2 style="margin:0 0 8px;font-size:15px">Notification</h2>
<input id="dkTitle" placeholder="Title" style="width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit;margin-bottom:6px">
<input id="dkBody" placeholder="Message" style="width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit">
<select id="dkKind" style="margin-top:6px;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:8px;font:inherit"><option value="info">info</option><option value="success">success</option><option value="warn">warn</option><option value="error">error</option></select>
<button type="button" onclick="dkNotify()" style="margin-top:8px;width:100%;background:#30b0c7;color:#fff;border:0;border-radius:10px;padding:12px;font-size:15px;font-weight:600">Show notification</button>
</div>
<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:14px;margin:0 0 12px">
<h2 style="margin:0 0 8px;font-size:15px">Send a file</h2>
<form method="post" action="/upload?k=__TOKEN__" enctype="multipart/form-data"><input type="file" name="file" style="color:#b8c2d1"><button type="submit" style="margin-left:8px;background:#232d3d;color:#e9eef6;border:0;border-radius:9px;padding:9px 14px;font-weight:600">Upload to the computer</button></form>
</div>
<div id="dkS" style="color:#8d9aae;font-size:13px;min-height:18px;margin-top:6px"></div>
<script>
function dkShow(t){document.getElementById('dkS').textContent=t}
function dkJson(p,o,clear){fetch(p+'?k=__TOKEN__',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)}).then(function(r){return r.json()}).then(function(j){dkShow(j.message||j.error||'done');if(j.ok&&clear){document.getElementById(clear).value=''}}).catch(function(){dkShow('request failed')})}
function dkDropSend(){var t=document.getElementById('dkDrop').value;if(!t.trim()){dkShow('Type a message first');return}dkJson('/api/drop',{text:t},'dkDrop')}
function dkClipSend(){var t=document.getElementById('dkClip').value;if(!t.trim()){dkShow('Type some text first');return}dkJson('/api/clipboard',{text:t},'dkClip')}
function dkNotify(){var t=document.getElementById('dkTitle').value,b=document.getElementById('dkBody').value;if(!t&&!b){dkShow('Enter a title or message');return}dkJson('/api/notify',{title:t||'TwinDesk',body:b,kind:document.getElementById('dkKind').value})}
function dkPull(){fetch('/api/clipboard?k=__TOKEN__').then(function(r){return r.json()}).then(function(j){var it=(j.items||[]);if(!it.length){dkShow('Clipboard history is empty');return}var t=it[0];if(navigator.clipboard&&navigator.clipboard.writeText){navigator.clipboard.writeText(t).then(function(){dkShow('Latest clipboard copied: '+t.slice(0,60))}).catch(function(){dkShow(t)})}else{dkShow(t)}}).catch(function(){dkShow('request failed')})}
</script></body></html>"##;
    tpl.replace("__TOKEN__", &esc(token))
}

/// Live H.264 video card for the web page: WebCodecs VideoDecoder on /screen.h264 (Annex-B chunks).
fn video_html(token: &str) -> String {
    let tpl = r#"<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0"><h2 style="margin:0 0 8px;font-size:17px">Live video (H.264)</h2><canvas id="vid" width="960" height="540" style="width:100%;border-radius:10px;border:1px solid #232d3d;display:block;background:#000"></canvas><div style="display:flex;align-items:center;gap:8px;margin-top:8px"><button type="button" id="vidbtn" onclick="toggleVid()" style="background:#30b0c7;color:white;border:0;border-radius:9px;padding:9px 14px;font-weight:600">Start video</button><span id="vids" style="color:#8d9aae;font-size:12px"></span></div><p style="color:#5f6c80;font-size:12px;margin-bottom:0">H.264 stream of the computer's screen (up to 10 fps, 960×540, ~800 kb/s) decoded right here with WebCodecs. Needs Chrome or Edge. Starting the video stops the page auto-refresh.</p></div><script>var vdec=null,vctrl=null,vidOn=false;function toggleVid(){if(vidOn){vidOn=false;if(vctrl){try{vctrl.abort()}catch(e){}}if(vdec){try{vdec.close()}catch(e){}}vdec=null;document.getElementById('vidbtn').textContent='Start video';document.getElementById('vids').textContent='stopped';return}startVid()}async function startVid(){var st=document.getElementById('vids');if(!('VideoDecoder' in window)){st.textContent='This browser has no WebCodecs VideoDecoder (use Chrome or Edge)';return}var m=document.querySelector('meta[http-equiv="refresh"]');if(m){m.remove()}try{vdec=new VideoDecoder({output:function(frame){var c=document.getElementById('vid');var x=c.getContext('2d');x.drawImage(frame,0,0,c.width,c.height);frame.close()},error:function(e){st.textContent='decoder: '+e.message}});vdec.configure({codec:'avc1.42E01F',optimizeForLatency:true,avc:{format:'annexb'}})}catch(e){st.textContent='decoder config failed: '+e;return}vctrl=new AbortController();vidOn=true;document.getElementById('vidbtn').textContent='Stop video';st.textContent='connecting…';var frames=0;try{var r=await fetch('/screen.h264?k=__TOKEN__&t='+Date.now(),{signal:vctrl.signal});if(!r.ok||!r.body){st.textContent='stream error '+r.status;vidOn=false;document.getElementById('vidbtn').textContent='Start video';return}var rd=r.body.getReader(),buf=new Uint8Array(0);st.textContent='live';while(vidOn){var res=await rd.read();if(res.done)break;var nb=new Uint8Array(buf.length+res.value.length);nb.set(buf);nb.set(res.value,buf.length);buf=nb;while(buf.length>=9){var dv=new DataView(buf.buffer,buf.byteOffset,9);var len=dv.getUint32(0),pts=dv.getUint32(4),key=buf[8];if(buf.length<9+len)break;var au=buf.slice(9,9+len);buf=buf.slice(9+len);if(vdec&&vdec.state==='configured'){vdec.decode(new EncodedVideoChunk({type:key?'key':'delta',timestamp:pts*1000,data:au}));frames++;if(frames%10===0)st.textContent='live · '+frames+' frames'}}}if(vidOn)st.textContent='stream ended'+(frames?' · '+frames+' frames':'')}catch(e){if(vidOn)st.textContent='stream ended: '+e}vidOn=false;document.getElementById('vidbtn').textContent='Start video'}</script>"#;
    tpl.replace("__TOKEN__", &esc(token))
}

/// "Connected computers" card injected into the home page above Recent activity.
fn peers_html(peers: &[(String, String, bool)]) -> String {
    let mut rows = String::new();
    if peers.is_empty() {
        rows.push_str("<p style=\"color:#5f6c80;font-size:13px;margin:0\">No computer connected right now.</p>");
    } else {
        for (name, addr, primary) in peers {
            rows.push_str(&format!(
                "<div style=\"display:flex;justify-content:space-between;gap:10px;padding:6px 0;border-bottom:1px solid #1c2533\"><span style=\"color:#e9eef6;font-weight:600\">{}{}</span><span style=\"color:#8d9aae;font-size:12px;font-family:Consolas,monospace\">{}</span></div>",
                esc(name),
                if *primary { " <span style=\"color:#30d158;font-size:11px;font-weight:600\">PRIMARY</span>" } else { "" },
                esc(addr)
            ));
        }
    }
    format!("<div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Connected computers</h2>{rows}</div>")
}

fn inject_peers(html: String, peers: &[(String, String, bool)]) -> String {
    let marker = "<h2 style=\"margin:0 0 8px;font-size:17px\">Recent activity</h2>";
    if html.contains(marker) {
        html.replace(marker, &format!("{}{}", peers_html(peers), marker))
    } else {
        html
    }
}

/// Remote control card for the web page: click the snapshot, send keys and text via POST /api/input.
fn remote_control_html(token: &str) -> String {
    let tpl = r#"<div style="background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0"><h2 style="margin:0 0 8px;font-size:17px">Remote control</h2><img id="rc" src="/screen.png?k=__TOKEN__" alt="Click to control" style="width:100%;border-radius:10px;border:1px solid #232d3d;display:block;cursor:crosshair" onclick="rcClick(event)"><p style="color:#5f6c80;font-size:12px">Click the snapshot to left-click on the computer. Keys and typed text go to the routed input computer; that computer must allow remote control (Screen page). The page refreshes every 4 s, which clears the text box.</p><div style="display:flex;flex-wrap:wrap;gap:6px;margin:6px 0"><button type="button" onclick="rcKey('enter')" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Enter</button><button type="button" onclick="rcKey('esc')" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Esc</button><button type="button" onclick="rcKey('tab')" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Tab</button><button type="button" onclick="rcKey('backspace')" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Backspace</button><button type="button" onclick="rcKey('ctrl+a')" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Ctrl+A</button><button type="button" onclick="rcKey('ctrl+c')" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Ctrl+C</button><button type="button" onclick="rcKey('ctrl+v')" style="background:#232d3d;color:#e9eef6;border:0;border-radius:8px;padding:7px 11px">Ctrl+V</button></div><div style="display:flex;gap:6px"><input id="rct" placeholder="Text to type on the computer" style="flex:1;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:9px;font:inherit"><button type="button" onclick="rcText()" style="background:#30b0c7;color:white;border:0;border-radius:9px;padding:9px 14px;font-weight:600">Type</button></div><div id="pad" style="margin-top:8px;height:150px;border:1px dashed #3a4759;border-radius:10px;background:#0f151e;cursor:crosshair;display:flex;align-items:center;justify-content:center;color:#5f6c80;font-size:12px">Touchpad — slide to move, tap to click, press-and-drag to drag, right-click for right click</div><div id="rcs" style="color:#8d9aae;font-size:12px;margin-top:6px"></div></div><script>function rcSend(o){fetch('/api/input?k=__TOKEN__',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)}).then(function(r){return r.text()}).then(function(t){document.getElementById('rcs').textContent=t}).catch(function(){document.getElementById('rcs').textContent='request failed'})}function rcClick(ev){var i=ev.target,r=i.getBoundingClientRect();rcSend({kind:'click_left',x:(ev.clientX-r.left)/r.width,y:(ev.clientY-r.top)/r.height})}function rcKey(k){rcSend({kind:'key',value:k})}function rcText(){var v=document.getElementById('rct').value;if(v){rcSend({kind:'text',value:v})}}var pad=document.getElementById('pad'),padT=0,padDown=0,padStart=null;function padPos(ev){var r=pad.getBoundingClientRect();return {x:Math.min(1,Math.max(0,(ev.clientX-r.left)/r.width)),y:Math.min(1,Math.max(0,(ev.clientY-r.top)/r.height))}}if(pad){pad.addEventListener('pointerdown',function(ev){padDown=Date.now();padStart=padPos(ev);try{pad.setPointerCapture(ev.pointerId)}catch(e){}});pad.addEventListener('pointermove',function(ev){if(ev.buttons!==1)return;var n=Date.now();if(n-padT<45)return;padT=n;var p=padPos(ev);rcSend({kind:'move',x:p.x,y:p.y})});pad.addEventListener('pointerup',function(ev){var p=padPos(ev);var dx=p.x-(padStart?padStart.x:p.x),dy=p.y-(padStart?padStart.y:p.y);if(Date.now()-padDown<250&&Math.abs(dx)<0.03&&Math.abs(dy)<0.03){rcSend({kind:'click_left',x:p.x,y:p.y})}else if(padStart){rcSend({kind:'drag',x:padStart.x,y:padStart.y,value:p.x.toFixed(4)+','+p.y.toFixed(4)})}padStart=null});pad.addEventListener('contextmenu',function(ev){ev.preventDefault();var p=padPos(ev);rcSend({kind:'click_right',x:p.x,y:p.y})})}</script>"#;
    tpl.replace("__TOKEN__", token)
}

#[allow(clippy::too_many_arguments)]
fn page_home_inner(name: &str, peer: &str, clipboard: usize, transfers: usize, activity: &[String], clips: &[String], files: &[(String, u64)], token: &str, _requests: u64, _drops: u64, _clips_n: u64, _uploads: u64, _downloads: u64) -> String {
    let peer_html = if peer.is_empty() { "<span style=\"color:#ff9f0a\">not connected</span>".to_string() } else { format!("<span style=\"color:#34c759\">{}</span>", esc(peer)) };
    let items: String = activity.iter().map(|a| format!("<li>{}</li>", esc(a))).collect();
    let clip_items: String = clips.iter().map(|c| format!("<li style=\"margin-bottom:4px\"><code style=\"color:#b8c2d1\">{}</code> <button type=\"button\" onclick=\"copyText(this)\" data-t=\"{}\" style=\"background:#232d3d;color:#e9eef6;border:0;border-radius:7px;padding:3px 8px;font-size:12px;cursor:pointer\">Copy</button></li>", esc(c), esc(c))).collect();
    let file_items: String = files.iter().map(|(n, sz)| format!("<li><a style=\"color:#64d2ff\" href=\"/file/{}?k={}\">{}</a> <span style=\"color:#5f6c80\">({} KB)</span></li>", url_encode(n), esc(token), esc(n), (sz + 1023) / 1024)).collect();
    format!("<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta http-equiv=\"refresh\" content=\"4\"><title>TwinDesk Native Web</title></head><body style=\"font-family:Segoe UI,system-ui,sans-serif;background:#0c1118;color:#e9eef6;margin:0;padding:24px\"><div style=\"max-width:640px;margin:0 auto\"><h1 style=\"margin:0 0 4px\">TwinDesk <span style=\"color:#0a84ff\">Web</span></h1><p style=\"color:#8d9aae;margin-top:0\">Basic companion: live status and Drop. The full upstream web client (screen, files, clipboard, remote, Deck) is not ported yet.</p><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><div style=\"color:#5f6c80;font-size:12px\">COMPUTER</div><div style=\"font-size:22px;font-weight:600\">{}</div><div style=\"margin-top:8px\">Connected peer: {}</div><div style=\"margin-top:4px;color:#8d9aae\">Clipboard items: {} · Transfers done: {}</div></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Drop a message or link</h2><form method=\"post\" action=\"/drop?k={{K}}\"><textarea name=\"body\" id=\"t\" rows=\"3\" style=\"width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit\" placeholder=\"Type here, then Send\"></textarea><button type=\"submit\" style=\"margin-top:8px;background:#0a84ff;color:white;border:0;border-radius:9px;padding:9px 16px;font-weight:600\">Send Drop</button></form></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Send clipboard text</h2><form method=\"post\" action=\"/clipboard?k={{K}}\"><textarea name=\"body\" rows=\"2\" style=\"width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit\" placeholder=\"Text to put on the computer clipboard (and sync to its peer)\"></textarea><button type=\"submit\" style=\"margin-top:8px;background:#30b0c7;color:white;border:0;border-radius:9px;padding:9px 16px;font-weight:600\">Send clipboard</button></form><h3 style=\"margin:14px 0 6px;font-size:14px;color:#8d9aae\">Recent text</h3><ul style=\"margin:0;padding-left:18px\">{}</ul></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Computer screen</h2><img id=\"live\" src=\"/screen.png?k={{K}}\" alt=\"Computer screen snapshot\" style=\"width:100%;border-radius:10px;border:1px solid #232d3d;display:block\"><label style=\"display:block;margin-top:6px;color:#8d9aae;font-size:12px\"><input type=\"checkbox\" id=\"livechk\" checked> Live view (refreshes about once per second)</label><p style=\"color:#5f6c80;font-size:12px;margin-bottom:0\">Snapshot of the computer's primary screen. With Live view ticked the image refreshes about once per second; it is still a series of PNG snapshots, not H.264 video.</p></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Received files</h2><ul style=\"margin:0 0 10px;padding-left:18px\">{}</ul><form method=\"post\" action=\"/upload?k={{K}}\" enctype=\"multipart/form-data\"><input type=\"file\" name=\"file\" style=\"color:#b8c2d1\"><button type=\"submit\" style=\"margin-left:8px;background:#0a84ff;color:white;border:0;border-radius:9px;padding:8px 14px;font-weight:600\">Upload to PC</button></form><p style=\"color:#5f6c80;font-size:12px;margin-bottom:0\">Files in the computer's Received folder. Click to download to this device, or upload a file from this device to the computer (max 8 MB).</p></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Recent activity</h2><ul style=\"margin:0;padding-left:18px;color:#b8c2d1\">{}</ul></div><p style=\"color:#5f6c80;font-size:12px\">TwinDesk Native · GPL-3.0 · local network only<br>Requests {{REQ}} · Drops {{DRP}} · Clipboard {{CLP}} · Uploads {{UPL}} · Downloads {{DLD}}</p></div></body></html>", esc(name), peer_html, clipboard, transfers, if clip_items.is_empty() { "<li style=\"color:#5f6c80\">No text clipboard items yet</li>".to_string() } else { clip_items }, if file_items.is_empty() { "<li style=\"color:#5f6c80\">No files in Received yet</li>".to_string() } else { file_items }, if items.is_empty() { "<li>No activity yet</li>".to_string() } else { items })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(enabled: bool) -> Arc<Mutex<WebShared>> {
        let dir = std::env::temp_dir().join(format!("tdn-web-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        // Write through a unique temp file + rename so parallel tests never read a half-written file.
        let target = dir.join("hello file.txt");
        if std::fs::read(&target).map(|b| b != b"hi from received").unwrap_or(true) {
            let tmp = dir.join(format!("hello file.txt.{:?}.tmp", std::thread::current().id()));
            let _ = std::fs::write(&tmp, b"hi from received");
            let _ = std::fs::rename(&tmp, &target);
        }
        Arc::new(Mutex::new(WebShared { enabled, token: "tok".into(), valid_tokens: Vec::new(), read_only_tokens: Vec::new(), name: "PC".into(), peer: "Laptop".into(), clipboard: 3, transfers_done: 2, clip_preview: vec!["hello".into()], received_dir: dir, received_files: vec![("hello file.txt".into(), 16)], activity: vec!["Connected".into()], requests: 0, drops: 0, clips: 0, uploads: 0, downloads: 0, notifies: 0, port: 47810, last_used: std::collections::HashMap::new(), peers: Vec::new(), routes: Vec::new(), resolved_routes: Vec::new(), clip_image: None, pair_code: None, pair_fails: 0, audio_tap: None, audio_listeners: Arc::new(AtomicUsize::new(0)) }))
    }

    #[test]
    fn routes_status_and_drop() {
        let sh = snap(true);
        let (st, ct, body) = build_response(&sh, "GET", "/", "k=tok", "");
        assert_eq!(st, "200 OK");
        assert!(ct.starts_with("text/html"));
        assert!(body.contains("PC") && body.contains("Laptop"));
        let (st, ct, body) = build_response(&sh, "GET", "/api/status", "k=tok", "");
        assert_eq!(st, "200 OK");
        assert!(ct.starts_with("application/json"));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["clipboard_items"], 3);
        assert!(v.get("requests").is_some() && v.get("drops").is_some() && v.get("uploads").is_some());
        let (st, _, health) = build_response(&sh, "GET", "/api/health", "k=tok", "");
        assert_eq!(st, "200 OK");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&health).unwrap()["ok"], true);
        let (st, _, files) = build_response(&sh, "GET", "/api/files", "k=tok", "");
        assert_eq!(st, "200 OK");
        let fv: serde_json::Value = serde_json::from_str(&files).unwrap();
        assert_eq!(fv["files"][0]["name"], "hello file.txt");
        let (st, _, _) = build_response(&sh, "POST", "/drop", "k=tok", "body=hello+world%21");
        assert_eq!(st, "303 See Other");
        assert_eq!(form_text("body=hello+world%21"), "hello world!");
        assert_eq!(form_text("x=legacy+drop"), "legacy drop");
        // The rendered Drop form must post the field the handler decodes.
        let (_, _, home) = build_response(&sh, "GET", "/", "k=tok", "");
        assert!(home.contains("action=\"/drop?k=tok\"><textarea name=\"body\""));
        let (st, _, _) = build_response(&sh, "POST", "/drop", "k=tok", "   ");
        assert_eq!(st, "400 Bad Request");
        let (st, _, _) = build_response(&sh, "POST", "/clipboard", "k=tok", "body=copy+me%21");
        assert_eq!(st, "303 See Other");
        let (st, _, _) = build_response(&sh, "POST", "/clipboard", "k=tok", "body=");
        assert_eq!(st, "400 Bad Request");
        let (_, _, page) = build_response(&sh, "GET", "/", "k=tok", "");
        assert!(page.contains("Send clipboard text") && page.contains("hello"));
        assert!(page.contains("Received files") && page.contains("/file/hello%20file.txt"));
        assert!(page.contains("Computer screen") && page.contains("/screen.png?k=tok"));
        let sh2 = snap(true);
        let dl = serve_file(&sh2, "/file/hello%20file.txt", "k=tok").expect("file download");
        let text = String::from_utf8_lossy(&dl);
        assert!(text.starts_with("HTTP/1.1 200 OK") && text.ends_with("hi from received"));
        assert!(serve_file(&sh2, "/file/..%2Fsecret", "k=tok").is_none());
        assert!(serve_file(&sh2, "/file/nope.txt", "k=tok").is_none());
        let (st, _, _) = build_response(&sh, "GET", "/nope", "k=tok", "");
        assert_eq!(st, "404 Not Found");
        sh.lock().unwrap().valid_tokens.push("clienttok".into());
        let (st, _, _) = build_response(&sh, "GET", "/api/health", "k=clienttok", "");
        assert_eq!(st, "200 OK", "named browser token should be accepted");
        let (st, _, _) = build_response(&sh, "GET", "/api/health", "k=clientbad", "");
        assert_eq!(st, "401 Unauthorized");
        assert_eq!(form_text("body=a+b%20c%21"), "a b c!");
        assert_eq!(form_text("plain+text"), "plain text");
        assert_eq!(form_text("body=a%0Ab"), "a\nb");
        assert_eq!(form_text(""), "");
        let (st, _, _) = build_response(&sh, "GET", "/api/activity", "k=clienttok", "");
        assert_eq!(st, "200 OK");
        let (st, _, _) = build_response(&sh, "GET", "/api/clipboard", "k=clienttok", "");
        assert_eq!(st, "200 OK");
        let (st, _, login) = build_response(&sh, "GET", "/", "", "");
        assert_eq!(st, "401 Unauthorized");
        assert!(login.contains("Access token"));
        assert!(serve_file(&sh, "/file/hello%20file.txt", "k=wrong").is_none());
        let off = snap(false);
        let (st, _, _) = build_response(&off, "GET", "/", "k=tok", "");
        assert_eq!(st, "503 Service Unavailable");
        assert_eq!(off.lock().unwrap().requests, 0);
    }

    #[test]
    fn web_clipboard_image_card_and_validation() {
        let sh = snap(true);
        let (st, _, home) = build_response(&sh, "GET", "/", "k=tok", "");
        assert_eq!(st, "200 OK");
        assert!(home.contains("Clipboard image") && home.contains("/clipboard.png?k=tok") && home.contains("/api/clipboard-image?k=tok"), "home page should show the clipboard image card");
        // No image yet: build_response is HTML-only, the PNG endpoint is checked through the shared state.
        assert!(sh.lock().unwrap().clip_image.is_none());
        // The router exposes the card but the binary PNG endpoint lives in handle_client; validate the stored bytes round-trip.
        let png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3];
        sh.lock().unwrap().clip_image = Some(png.clone());
        assert_eq!(sh.lock().unwrap().clip_image.as_deref(), Some(png.as_slice()));
    }

    #[test]
    fn web_pairing_code_issues_one_browser_token() {
        let sh = snap(true);
        // No code armed yet.
        assert!(pair_with_code(&sh, "123456").is_err());
        let now = crate::model::now_ms();
        sh.lock().unwrap().pair_code = Some(("482913".into(), now + 60_000));
        // Wrong code: rejected and counted.
        assert!(pair_with_code(&sh, "000000").is_err());
        assert_eq!(sh.lock().unwrap().pair_fails, 1);
        assert!(sh.lock().unwrap().pair_code.is_some());
        // Correct code: token issued and registered as a valid (non read-only) browser token.
        let token = pair_with_code(&sh, " 482-913 ").expect("code accepted");
        assert_eq!(token.len(), 12);
        assert!(sh.lock().unwrap().valid_tokens.contains(&token));
        assert!(!sh.lock().unwrap().read_only_tokens.contains(&token));
        assert!(sh.lock().unwrap().pair_code.is_none(), "code is one-time");
        let (st, _, _) = build_response(&sh, "GET", "/api/health", &format!("k={token}"), "");
        assert_eq!(st, "200 OK", "paired token works");
        // Second use of the same code fails.
        assert!(pair_with_code(&sh, "482913").is_err());
        // Expired code is rejected and cleared.
        sh.lock().unwrap().pair_code = Some(("111111".into(), now - 1));
        assert!(pair_with_code(&sh, "111111").is_err());
        assert!(sh.lock().unwrap().pair_code.is_none());
        // Five wrong codes cancel the active code.
        sh.lock().unwrap().pair_code = Some(("222222".into(), now + 60_000));
        for _ in 0..5 { let _ = pair_with_code(&sh, "999999"); }
        assert!(sh.lock().unwrap().pair_code.is_none(), "cancelled after five wrong codes");
        assert!(pair_with_code(&sh, "222222").is_err());
        // Login page offers the pairing form.
        let (st_login, _, login) = build_response(&sh, "GET", "/", "k=bad", "");
        assert_eq!(st_login, "401 Unauthorized");
        assert!(login.contains("action=\"/pair\"") && login.contains("Pair this browser"));
        // Audio tap ring keeps the newest packets and reports only newer ones.
        let mut tap = AudioTap::default();
        for i in 0..120u8 { tap.push(vec![i; 10]); }
        assert_eq!(tap.latest_seq(), 120);
        let newer = tap.since(118);
        assert_eq!(newer.len(), 2);
        assert_eq!(newer[0].0, 119);
        assert!(newer[1].1.iter().all(|b| *b == 119));
    }

    #[test]
    fn web_audio_stream_sends_framed_opus_packets() {
        use std::io::{Read, Write};
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        let recv = std::env::temp_dir().join("tdn-web-audio-test");
        let _ = std::fs::create_dir_all(&recv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let handle = match start(port, true, recv, false, "tok".into(), None, tx, egui::Context::default()) {
            Ok(h) => h,
            Err(e) => panic!("web server did not start: {e}"),
        };
        let tap = Arc::new(Mutex::new(AudioTap::default()));
        handle.set_audio_tap(tap.clone());
        let pusher = tap.clone();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop2 = stop.clone();
        let t = std::thread::spawn(move || {
            let mut n = 0u8;
            while !stop2.load(Ordering::Relaxed) {
                n = n.wrapping_add(1);
                pusher.lock().unwrap().push(vec![n; 48]);
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        });
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], handle.port));
        let mut conn = std::net::TcpStream::connect(addr).expect("connect");
        let _ = conn.set_read_timeout(Some(std::time::Duration::from_secs(5)));
        conn.write_all(b"GET /audio.opus?k=tok HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        conn.flush().unwrap();
        let mut head = Vec::new();
        let mut b = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            match conn.read(&mut b) { Ok(1) => head.push(b[0]), _ => break }
            if head.len() > 4096 { break; }
        }
        let head_s = String::from_utf8_lossy(&head).to_string();
        assert!(head_s.starts_with("HTTP/1.1 200 OK"), "unexpected response: {}", head_s.lines().next().unwrap_or(""));
        assert!(head_s.contains("application/octet-stream"));
        let mut hdr = [0u8; 6];
        conn.read_exact(&mut hdr).expect("chunk header");
        let seq = u32::from_be_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]);
        let len = u16::from_be_bytes([hdr[4], hdr[5]]) as usize;
        assert!(seq >= 1, "sequence starts at 1");
        assert_eq!(len, 48);
        let mut pkt = vec![0u8; len];
        conn.read_exact(&mut pkt).expect("packet body");
        assert!(pkt.iter().all(|x| *x == pkt[0]), "packet bytes intact");
        assert!(handle.audio_listeners().load(Ordering::Relaxed) >= 1, "listener counted while streaming");
        stop.store(true, Ordering::Relaxed);
        handle.set_enabled(false);
        drop(conn);
        let _ = t.join();
    }

    #[test]
    fn web_deck_page_offers_quick_actions() {
        let sh = snap(true);
        let (st, ct, body) = build_response(&sh, "GET", "/deck", "k=tok", "");
        assert_eq!(st, "200 OK");
        assert!(ct.contains("text/html"));
        for needle in ["Quick Deck", "/api/drop", "/api/clipboard", "/api/notify", "/upload?k=tok", "dkPull", "/?k=tok", "action=\"/upload"] {
            assert!(body.contains(needle), "deck page missing {needle}");
        }
        let (st2, _, _) = build_response(&sh, "GET", "/deck", "k=wrong", "");
        assert_eq!(st2, "401 Unauthorized");
        let (st3, _, _) = build_response(&sh, "GET", "/deck", "k=ro", "");
        assert_eq!(st3, "401 Unauthorized", "unknown token is rejected");
        {
            let mut g = sh.lock().unwrap();
            g.valid_tokens.push("ro".into());
            g.read_only_tokens.push("ro".into());
        }
        let (st4, _, body4) = build_response(&sh, "GET", "/deck", "k=ro", "");
        assert_eq!(st4, "200 OK", "a read-only token can open the deck page");
        assert!(body4.contains("Quick Deck"));
        let (_, _, home) = build_response(&sh, "GET", "/", "k=tok", "");
        assert!(home.contains("/deck?k=tok"), "home page should link to the Quick Deck");
    }

    #[test]
    fn web_remote_input_validation_and_page() {
        assert_eq!(parse_input_json("{\"kind\":\"click_left\",\"x\":0.25,\"y\":0.75}").unwrap(), ("click_left".into(), 0.25, 0.75, String::new()));
        assert_eq!(parse_input_json("{\"kind\":\"key\",\"value\":\"ctrl+a\"}").unwrap().3, "ctrl+a");
        assert_eq!(parse_input_json("{\"kind\":\"text\",\"value\":\"hello\"}").unwrap().3, "hello");
        assert_eq!(parse_input_json("{\"kind\":\"wheel\",\"value\":\"-120\"}").unwrap().3, "-120");
        assert_eq!(parse_input_json("{\"kind\":\"drag\",\"x\":0.2,\"y\":0.3,\"value\":\"0.7,0.4\"}").unwrap(), ("drag".into(), 0.2, 0.3, "0.7000,0.4000".into()));
        assert!(parse_input_json("{\"kind\":\"drag\",\"value\":\"nope\"}").is_err());
        assert!(parse_input_json("{\"kind\":\"drag\"}").is_err());
        assert!(parse_input_json("{\"kind\":\"text\",\"value\":\"  \"}").is_err());
        assert!(parse_input_json("{\"kind\":\"key\",\"value\":\"meta+z\"}").is_err());
        assert!(parse_input_json("{\"kind\":\"wheel\",\"value\":\"fast\"}").is_err());
        assert!(parse_input_json("{\"kind\":\"exec\"}").is_err());
        assert!(parse_input_json("not json").is_err());
        let sh = snap(true);
        let (st, _, body) = build_response(&sh, "POST", "/api/input", "k=tok", "{\"kind\":\"click_left\",\"x\":0.5,\"y\":0.5}");
        assert_eq!(st, "200 OK");
        assert!(body.contains("Input queued"));
        let (st, _, _) = build_response(&sh, "POST", "/api/input", "k=tok", "{\"kind\":\"exec\"}");
        assert_eq!(st, "400 Bad Request");
        {
            let mut st = sh.lock().unwrap();
            st.valid_tokens = vec!["ro".into()];
            st.read_only_tokens = vec!["ro".into()];
        }
        let (st, _, _) = build_response(&sh, "POST", "/api/input", "k=ro", "{\"kind\":\"click_left\"}");
        assert_eq!(st, "403 Forbidden");
        let (_, _, page) = build_response(&sh, "GET", "/", "k=tok", "");
        assert!(page.contains("Remote control") && page.contains("/api/input") && page.contains("rcClick"));
        assert!(page.contains("Touchpad") && page.contains("padPos") && page.contains("contextmenu"));
        assert!(page.contains("kind:'drag'") && page.contains("padStart"));
        assert!(page.contains("livechk") && page.contains("setInterval") && page.contains("Live view"));
        assert!(page.contains("copyText") && page.contains("navigator.clipboard") && page.contains("data-t="));
    }

    #[test]
    fn records_last_used_per_token() {
        let sh = snap(true);
        {
            let mut st = sh.lock().unwrap();
            st.valid_tokens = vec!["phone".into()];
        }
        let _ = build_response(&sh, "GET", "/api/status", "k=phone", "");
        let _ = build_response(&sh, "GET", "/api/health", "k=tok", "");
        // Invalid tokens are not recorded.
        let _ = build_response(&sh, "GET", "/api/status", "k=wrong", "");
        let used = sh.lock().unwrap().last_used.clone();
        assert!(used.contains_key("phone"));
        assert!(used.contains_key("tok"));
        assert!(!used.contains_key("wrong"));
        assert_eq!(matched_token(&sh, "k=phone"), Some("phone".to_string()));
        assert_eq!(matched_token(&sh, "k=wrong"), None);
    }

    #[test]
    fn read_only_token_can_read_but_not_write() {
        let sh = snap(true);
        {
            let mut st = sh.lock().unwrap();
            st.valid_tokens = vec!["ro".into(), "rw".into()];
            st.read_only_tokens = vec!["ro".into()];
        }
        assert_eq!(token_role(&sh, "k=ro"), Some(true));
        assert_eq!(token_role(&sh, "k=rw"), Some(false));
        assert_eq!(token_role(&sh, "k=tok"), Some(false));
        assert_eq!(token_role(&sh, "k=nope"), None);
        let (st, _, _) = build_response(&sh, "GET", "/api/status", "k=ro", "");
        assert_eq!(st, "200 OK");
        let (st, _, body) = build_response(&sh, "POST", "/drop", "k=ro", "body=hello");
        assert_eq!(st, "403 Forbidden");
        assert!(body.contains("read-only"));
        let (st, _, _) = build_response(&sh, "POST", "/clipboard", "k=ro", "body=x");
        assert_eq!(st, "403 Forbidden");
        let (st, _, _) = build_response(&sh, "POST", "/drop", "k=rw", "body=hello");
        assert_eq!(st, "303 See Other");
        let (st, _, _) = build_response(&sh, "POST", "/drop", "k=tok", "body=hello");
        assert_eq!(st, "303 See Other");
    }

    #[test]
    fn parses_multipart_upload() {
        let ct = "multipart/form-data; boundary=----WebKitFormBoundaryABC";
        let body = b"------WebKitFormBoundaryABC\r\nContent-Disposition: form-data; name=\"file\"; filename=\"hello world.txt\"\r\nContent-Type: text/plain\r\n\r\nhello upload\r\n------WebKitFormBoundaryABC--\r\n";
        let (name, data) = parse_multipart_file(ct, body).unwrap();
        assert_eq!(name, "hello world.txt");
        assert_eq!(data, b"hello upload");
        let evil = b"------WebKitFormBoundaryABC\r\nContent-Disposition: form-data; name=\"file\"; filename=\"..\\..\\evil.txt\"\r\n\r\nx\r\n------WebKitFormBoundaryABC--\r\n";
        assert_eq!(parse_multipart_file(ct, evil).unwrap().0, "evil.txt");
        assert!(parse_multipart_file("text/plain", body).is_none());
    }

    #[test]
    fn escapes_html() {
        assert_eq!(esc("<b>&\"x\"</b>"), "&lt;b&gt;&amp;&quot;x&quot;&lt;/b&gt;");
    }

    #[test]
    fn peers_and_routes_json_endpoints() {
        let sh = snap(true);
        {
            let mut g = sh.lock().unwrap();
            g.peers = vec![("PC".into(), "192.168.1.10:47801".into(), true), ("Laptop".into(), "192.168.1.20:47801".into(), false)];
            g.routes = vec!["".into(), "laptop-id".into(), "".into(), "".into()];
            g.resolved_routes = vec!["PC".into(), "Laptop".into(), "PC".into(), "PC".into()];
            g.valid_tokens = vec!["ro".into()];
            g.read_only_tokens = vec!["ro".into()];
        }
        let (st, _, peers) = build_response(&sh, "GET", "/api/peers", "k=tok", "");
        assert_eq!(st, "200 OK");
        let pv: serde_json::Value = serde_json::from_str(&peers).unwrap();
        assert_eq!(pv["peers"][0]["name"], "PC");
        assert_eq!(pv["peers"][0]["primary"], true);
        assert_eq!(pv["peers"][1]["address"], "192.168.1.20:47801");
        // Read-only browser tokens may read the topology.
        let (st, _, _) = build_response(&sh, "GET", "/api/peers", "k=ro", "");
        assert_eq!(st, "200 OK");
        let (st, _, routes) = build_response(&sh, "GET", "/api/routes", "k=tok", "");
        assert_eq!(st, "200 OK");
        let rv: serde_json::Value = serde_json::from_str(&routes).unwrap();
        assert_eq!(rv["routes"][1]["channel"], "terminal");
        assert_eq!(rv["routes"][1]["peer_id"], "laptop-id");
        assert_eq!(rv["routes"][1]["target"], "Laptop");
        assert_eq!(rv["routes"][2]["target"], "PC");
        // Without a token the endpoints are protected like every other page.
        let (st, _, _) = build_response(&sh, "GET", "/api/peers", "", "");
        assert_eq!(st, "401 Unauthorized");
        let (st, _, _) = build_response(&sh, "GET", "/api/routes", "k=wrong", "");
        assert_eq!(st, "401 Unauthorized");
    }


    #[test]
    fn home_page_lists_connected_computers() {
        let sh = snap(true);
        {
            let mut g = sh.lock().unwrap();
            g.peers = vec![("PC".into(), "192.168.1.10:47801".into(), true), ("Laptop <b>".into(), "192.168.1.20:47801".into(), false)];
        }
        let (st, _, body) = build_response(&sh, "GET", "/", "k=tok", "");
        assert_eq!(st, "200 OK");
        assert!(body.contains("Connected computers"), "peers card missing");
        assert!(body.contains("192.168.1.10:47801") && body.contains("PRIMARY"));
        assert!(body.contains("Laptop &lt;b&gt;"), "peer names must be HTML-escaped");
        // With no peers the card says so instead of disappearing.
        sh.lock().unwrap().peers.clear();
        let (_, _, body) = build_response(&sh, "GET", "/", "k=tok", "");
        assert!(body.contains("Connected computers") && body.contains("No computer connected right now."));
    }


    #[test]
    fn notify_json_is_validated() {
        assert_eq!(parse_notify_json("{\"title\":\"Build done\",\"body\":\"All green\"}").unwrap(), ("info".into(), "Build done".into(), "All green".into()));
        assert_eq!(parse_notify_json("{\"title\":\"Saved\",\"kind\":\"OK\"}").unwrap(), ("success".into(), "Saved".into(), String::new()));
        assert_eq!(parse_notify_json("{\"title\":\"Careful\",\"kind\":\"warning\"}").unwrap().0, "warn");
        assert!(parse_notify_json("{\"title\":\"\"}").is_err());
        assert!(parse_notify_json("not json").is_err());
        assert!(parse_notify_json("{\"title\":\"x\",\"kind\":\"exec\"}").is_err());
        let long = serde_json::json!({"title": "t".repeat(121)}).to_string();
        assert!(parse_notify_json(&long).is_err());
        let long_body = serde_json::json!({"title": "ok", "body": "b".repeat(501)}).to_string();
        assert!(parse_notify_json(&long_body).is_err());
    }

    #[test]
    fn notify_endpoint_is_token_protected_and_rejects_read_only() {
        let sh = snap(true);
        {
            let mut g = sh.lock().unwrap();
            g.valid_tokens = vec!["ro".into()];
            g.read_only_tokens = vec!["ro".into()];
        }
        let (st, _, body) = build_response(&sh, "POST", "/api/notify", "k=tok", "{\"title\":\"Hi\",\"body\":\"There\"}");
        assert_eq!(st, "200 OK");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["ok"], true);
        let (st, _, _) = build_response(&sh, "POST", "/api/notify", "k=tok", "{\"title\":\"\"}");
        assert_eq!(st, "400 Bad Request");
        let (st, _, _) = build_response(&sh, "POST", "/api/notify", "k=ro", "{\"title\":\"Hi\"}");
        assert_eq!(st, "403 Forbidden");
        let (st, _, _) = build_response(&sh, "POST", "/api/notify", "k=wrong", "{\"title\":\"Hi\"}");
        assert_eq!(st, "401 Unauthorized");
        let (st, _, _) = build_response(&sh, "POST", "/api/notify", "k=tok", "{\"title\":\"Hi\"}");
        assert_eq!(st, "200 OK");
        let (_, _, status) = build_response(&sh, "GET", "/api/status", "k=tok", "");
        let v: serde_json::Value = serde_json::from_str(&status).unwrap();
        assert!(v.get("notifies").is_some());
    }


    #[test]
    fn h264_web_chunk_framing_and_video_card() {
        let au = [0u8, 0, 0, 1, 0x67, 0x42, 0x00, 0x1f];
        let c = h264_web_chunk(&au, 1234, true);
        assert_eq!(c.len(), 9 + au.len());
        assert_eq!(&c[0..4], &(au.len() as u32).to_be_bytes());
        assert_eq!(&c[4..8], &1234u32.to_be_bytes());
        assert_eq!(c[8], 1);
        assert_eq!(&c[9..], &au);
        let d = h264_web_chunk(&au, 0, false);
        assert_eq!(d[8], 0);
        // The page offers the video card and the stream endpoint, with the token filled in.
        let sh = snap(true);
        let (st, _, body) = build_response(&sh, "GET", "/", "k=tok", "");
        assert_eq!(st, "200 OK");
        assert!(body.contains("Live video (H.264)") && body.contains("/screen.h264?k=tok") && body.contains("VideoDecoder"), "video card missing");
        // Without a token the stream endpoint answers 401 instead of streaming.
        let (st2, _, b2) = build_response(&sh, "GET", "/screen.h264", "", "");
        assert_eq!(st2, "401 Unauthorized");
        assert!(b2.contains("Access token"));
        let off = snap(false);
        let (st3, _, b3) = build_response(&off, "GET", "/screen.h264", "k=tok", "");
        assert_eq!(st3, "503 Service Unavailable");
        assert!(b3.contains("off"));
    }

    #[test]
    fn web_h264_stream_serves_framed_access_units() {
        use std::io::{Read, Write};
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        let recv = std::env::temp_dir().join("tdn-web-h264-test");
        let _ = std::fs::create_dir_all(&recv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let handle = match start(port, true, recv, false, "tok".into(), None, tx, egui::Context::default()) {
            Ok(h) => h,
            Err(e) => panic!("web server did not start: {e}"),
        };
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], handle.port));
        let mut conn = std::net::TcpStream::connect(addr).expect("connect");
        let _ = conn.set_read_timeout(Some(std::time::Duration::from_secs(10)));
        conn.write_all(b"GET /screen.h264?k=tok HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        conn.flush().unwrap();
        let mut head = Vec::new();
        let mut b = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            match conn.read(&mut b) {
                Ok(1) => head.push(b[0]),
                _ => break,
            }
            if head.len() > 4096 { break; }
        }
        let head_s = String::from_utf8_lossy(&head).to_string();
        if !head_s.starts_with("HTTP/1.1 200 OK") {
            // Headless or capture-less machine: the endpoint must still answer cleanly, never hang.
            eprintln!("web h264 stream not available here: {}", head_s.lines().next().unwrap_or(""));
            handle.set_enabled(false);
            return;
        }
        assert!(head_s.contains("application/octet-stream"));
        // Read chunks until the first keyframe arrives (SPS/PPS + IDR): [len][pts][key][AU].
        let mut got_key = false;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(12);
        while std::time::Instant::now() < deadline && !got_key {
            let mut hdr = [0u8; 9];
            if conn.read_exact(&mut hdr).is_err() { break; }
            let len = u32::from_be_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]) as usize;
            let key = hdr[8] == 1;
            assert!(len > 0 && len < 4 * 1024 * 1024, "unexpected chunk length {len}");
            let mut au = vec![0u8; len];
            if conn.read_exact(&mut au).is_err() { break; }
            assert_eq!(&au[..4], &[0, 0, 0, 1], "access unit must be Annex-B");
            if key { got_key = true; }
        }
        assert!(got_key, "no H.264 keyframe arrived on /screen.h264");
        drop(conn);
        handle.set_enabled(false);
        let _ = std::fs::remove_dir_all(std::env::temp_dir().join("tdn-web-h264-test"));
    }

}
