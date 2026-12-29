// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Local automation API: loopback-only JSON over HTTP, token protected (off by default).
// Used by scripts, the --api CLI client and future MCP/plugin tooling.
use crate::events::AppEvent;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Default, Clone, Debug)]
pub struct ApiPeer {
    pub id: String,
    pub name: String,
    pub address: String,
    pub primary: bool,
}

#[derive(Default, Clone, Debug)]
pub struct ApiPlugin {
    pub name: String,
    pub version: String,
    pub enabled: bool,
    /// (label, kind) pairs for the plugin's declarative actions.
    pub actions: Vec<(String, String)>,
}

#[derive(Default, Clone)]
pub struct ApiSnapshot {
    pub name: String,
    pub peer: String,
    pub peers: Vec<ApiPeer>,
    pub clipboard: usize,
    pub transfers_done: usize,
    pub activity: Vec<(String, String, i64)>,
    pub received_files: Vec<(String, u64)>,
    pub language: String,
    pub encrypt: bool,
    pub plugins: Vec<ApiPlugin>,
    /// Configured route peer ids: files, terminal, input, drive (empty = auto).
    pub routes: [String; 4],
    /// Resolved target peer names for the same four channels.
    pub resolved_routes: [String; 4],
    /// tdv2 UDP input lane state.
    pub lane_enabled: bool,
    pub lane_port: u16,
    pub lane_received: u64,
    pub lane_rejected: u64,
    /// Host pairing code while pairing mode is on (empty otherwise), so scripts can pair two instances.
    pub pairing_code: String,
}

#[derive(Default)]
pub struct ApiShared {
    pub enabled: bool,
    pub token: String,
    pub name: String,
    pub peer: String,
    pub peers: Vec<ApiPeer>,
    pub clipboard: usize,
    pub transfers_done: usize,
    pub activity: Vec<(String, String, i64)>,
    pub received_files: Vec<(String, u64)>,
    pub language: String,
    pub encrypt: bool,
    pub plugins: Vec<ApiPlugin>,
    pub routes: [String; 4],
    pub resolved_routes: [String; 4],
    pub lane_enabled: bool,
    pub lane_port: u16,
    pub lane_received: u64,
    pub lane_rejected: u64,
    pub pairing_code: String,
    pub requests: u64,
    pub drops: u64,
    pub clips: u64,
    pub notifies: u64,
    pub inputs: u64,
    pub sends: u64,
    pub port: u16,
}

#[derive(Clone)]
pub struct ApiHandle {
    shared: Arc<Mutex<ApiShared>>,
    pub port: u16,
}

impl ApiHandle {
    pub fn set_enabled(&self, on: bool) { self.shared.lock().unwrap().enabled = on; }
    pub fn set_token(&self, token: &str) { self.shared.lock().unwrap().token = token.to_string(); }
    pub fn requests(&self) -> u64 { self.shared.lock().unwrap().requests }

    pub fn update(&self, snap: ApiSnapshot) {
        let mut s = self.shared.lock().unwrap();
        s.name = snap.name;
        s.peer = snap.peer;
        s.peers = snap.peers;
        s.clipboard = snap.clipboard;
        s.transfers_done = snap.transfers_done;
        s.activity = snap.activity;
        s.received_files = snap.received_files;
        s.language = snap.language;
        s.encrypt = snap.encrypt;
        s.plugins = snap.plugins;
        s.routes = snap.routes;
        s.resolved_routes = snap.resolved_routes;
        s.lane_enabled = snap.lane_enabled;
        s.lane_port = snap.lane_port;
        s.lane_received = snap.lane_received;
        s.lane_rejected = snap.lane_rejected;
        s.pairing_code = snap.pairing_code;
    }
}

pub fn start(port: u16, enabled: bool, token: String, events: Sender<AppEvent>, ctx: egui::Context) -> Result<ApiHandle, String> {
    let mut listener = None;
    let mut last_err = String::new();
    for p in std::iter::once(port).chain((port + 1)..=port.saturating_add(10)) {
        match TcpListener::bind(("127.0.0.1", p)) {
            Ok(l) => { listener = Some((l, p)); break; }
            Err(e) => last_err = e.to_string(),
        }
    }
    let (listener, actual_port) = match listener {
        Some(x) => x,
        None => {
            let l = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("Local API could not bind: {e} ({last_err})"))?;
            let p = l.local_addr().map(|a| a.port()).unwrap_or(0);
            (l, p)
        }
    };
    let shared = Arc::new(Mutex::new(ApiShared { enabled, token, port: actual_port, ..Default::default() }));
    let sh = shared.clone();
    thread::Builder::new().name("td-api".into()).spawn(move || {
        for stream in listener.incoming() {
            if let Ok(s) = stream {
                let sh2 = sh.clone();
                let ev = events.clone();
                let cx = ctx.clone();
                thread::spawn(move || {
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    handle_client(sh2, s, ev, cx);
                });
            }
        }
    }).map_err(|e| e.to_string())?;
    Ok(ApiHandle { shared, port: actual_port })
}

fn handle_client(shared: Arc<Mutex<ApiShared>>, mut stream: std::net::TcpStream, events: Sender<AppEvent>, ctx: egui::Context) {
    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") { header_end = pos; break; }
                if buf.len() > 64 * 1024 { return; }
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
    let bearer = head.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("authorization") {
            v.trim().strip_prefix("Bearer ").map(|s| s.trim().to_string())
        } else {
            None
        }
    });
    let content_length: usize = lines.find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("content-length") { v.trim().parse::<usize>().ok() } else { None }
    }).unwrap_or(0).min(256 * 1024);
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
    let (status, ctype, resp) = build_api_response(&shared, &method, &path, &query, &body_text, bearer.as_deref());
    if status == "200 OK" && method == "POST" {
        if path == "/v1/notify" {
            if let Ok((kind, title, body)) = parse_notify_json(&body_text) {
                let _ = events.send(AppEvent::ApiNotify { kind, title, body });
                ctx.request_repaint();
            }
        } else if path == "/v1/input" {
            if let Ok((kind, x, y, value)) = crate::net::web::parse_input_json(&body_text) {
                let _ = events.send(AppEvent::WebInput { kind, x, y, value });
                ctx.request_repaint();
            }
        } else if path == "/v1/connect" {
            if let Ok((addr, code)) = parse_connect_json(&body_text) {
                let _ = events.send(AppEvent::ApiConnect { addr, code });
                ctx.request_repaint();
            }
        } else if path == "/v1/pairing" {
            if let Ok(on) = parse_pairing_json(&body_text) {
                let _ = events.send(AppEvent::ApiPairing { on });
                ctx.request_repaint();
            }
        } else if path == "/v1/files/send" {
            if let Ok((paths, flick)) = parse_send_files_json(&body_text) {
                let _ = events.send(AppEvent::ApiSendFiles { paths, flick });
                ctx.request_repaint();
            }
        } else if let Some(text) = json_text(&body_text) {
            if path == "/v1/drop" {
                let _ = events.send(AppEvent::WebDrop(text.chars().take(2000).collect()));
                ctx.request_repaint();
            } else if path == "/v1/clipboard" {
                let _ = events.send(AppEvent::WebClip(text.chars().take(100_000).collect()));
                ctx.request_repaint();
            }
        }
    }
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\r\n{resp}",
        resp.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn token_ok(st: &ApiShared, query: &str, bearer: Option<&str>) -> bool {
    let stored = st.token.trim();
    if stored.is_empty() {
        return false;
    }
    if let Some(b) = bearer {
        if b == stored {
            return true;
        }
    }
    query.split('&').any(|kv| kv.strip_prefix("k=").map(|v| v == stored).unwrap_or(false))
}

/// Validate a POST /v1/notify body: {"title": "...", "body": "...", "kind": "info|good|warn|bad"}.
pub fn parse_notify_json(body: &str) -> Result<(String, String, String), String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|_| "Expected a JSON body".to_string())?;
    let title = v.get("title").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let text = v.get("body").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let kind = match v.get("kind").and_then(|x| x.as_str()).unwrap_or("info").trim().to_lowercase().as_str() {
        "good" => "good",
        "warn" => "warn",
        "bad" => "bad",
        _ => "info",
    }.to_string();
    if title.is_empty() {
        return Err("notify needs a non-empty \"title\"".into());
    }
    if text.is_empty() {
        return Err("notify needs a non-empty \"body\"".into());
    }
    Ok((kind, title.chars().take(200).collect(), text.chars().take(1000).collect()))
}

/// Build a /v1/input JSON body from CLI arguments: input <key|text|click|rclick|move|drag|wheel> [args…].
/// Validate a POST /v1/connect body: {"addr": "host:port", "code": "123456" (optional)}.
pub fn parse_connect_json(body: &str) -> Result<(String, Option<String>), String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|_| "Expected a JSON body".to_string())?;
    let addr = v.get("addr").and_then(|a| a.as_str()).unwrap_or("").trim().to_string();
    if addr.is_empty() || !addr.contains(':') {
        return Err("addr must look like host:port".to_string());
    }
    let code = v.get("code").and_then(|c| c.as_str()).map(|c| c.trim().to_string()).filter(|c| !c.is_empty());
    if let Some(c) = &code {
        if c.len() != 6 || !c.chars().all(|ch| ch.is_ascii_digit()) {
            return Err("code must be 6 digits".to_string());
        }
    }
    Ok((addr, code))
}

/// Validate a POST /v1/pairing body: {"on": true|false}.
pub fn parse_pairing_json(body: &str) -> Result<bool, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|_| "Expected a JSON body".to_string())?;
    v.get("on").and_then(|b| b.as_bool()).ok_or_else(|| "Expected JSON {\"on\": true|false}".to_string())
}

pub fn cli_input_json(args: &[String]) -> Result<String, String> {
    let cmd = args.first().map(|s| s.to_lowercase()).unwrap_or_default();
    let rest = &args[1.min(args.len())..];
    let num = |i: usize, what: &str| -> Result<f64, String> {
        rest.get(i).and_then(|v| v.parse::<f64>().ok()).ok_or_else(|| format!("input {cmd} needs a numeric {what}"))
    };
    let payload = match cmd.as_str() {
        "key" | "text" => {
            let v = rest.join(" ");
            if v.trim().is_empty() { return Err(format!("input {cmd} needs a value")); }
            serde_json::json!({"kind": cmd, "value": v})
        }
        "click" | "rclick" | "move" => {
            let kind = if cmd == "rclick" { "click_right" } else if cmd == "click" { "click_left" } else { "move" };
            serde_json::json!({"kind": kind, "x": num(0, "x")?, "y": num(1, "y")?})
        }
        "drag" => serde_json::json!({"kind": "drag", "x": num(0, "x1")?, "y": num(1, "y1")?, "value": format!("{},{}", num(2, "x2")?, num(3, "y2")?)}),
        "wheel" => {
            let d = rest.first().and_then(|v| v.parse::<i32>().ok()).ok_or_else(|| "input wheel needs a numeric delta (e.g. -120)".to_string())?;
            serde_json::json!({"kind": "wheel", "value": d.to_string()})
        }
        other => return Err(format!("Unknown input command: '{other}' (use key, text, click, rclick, move, drag, wheel)")),
    };
    Ok(payload.to_string())
}

/// Build a /v1/notify JSON body from CLI arguments: notify <title> <body…>.
pub fn cli_notify_json(args: &[String]) -> Result<String, String> {
    if args.len() < 2 {
        return Err("notify needs a title and a body: notify <title> <body…>".into());
    }
    let title = args[0].trim();
    let body = args[1..].join(" ");
    if title.is_empty() || body.trim().is_empty() {
        return Err("notify needs a non-empty title and body".into());
    }
    Ok(serde_json::json!({"title": title, "body": body.trim()}).to_string())
}

/// Read one query-string parameter (`kind=files`, `q=hello%20world`), decoding %XX and '+' as space.
pub fn query_param(query: &str, name: &str) -> Option<String> {
    for kv in query.split('&') {
        if let Some((k, v)) = kv.split_once('=') {
            if k == name {
                let mut out = String::new();
                let bytes = v.as_bytes();
                let mut i = 0;
                while i < bytes.len() {
                    match bytes[i] {
                        b'+' => out.push(' '),
                        b'%' if i + 2 < bytes.len() => {
                            let hex = &v[i + 1..i + 3];
                            match u8::from_str_radix(hex, 16) {
                                Ok(b) => { out.push(b as char); i += 2; }
                                Err(_) => out.push('%'),
                            }
                        }
                        c => out.push(c as char),
                    }
                    i += 1;
                }
                return Some(out);
            }
        }
    }
    None
}

/// Validate a POST /v1/files/send body: {"paths": ["C:/a.txt", ...], "flick": true|false}.
pub fn parse_send_files_json(body: &str) -> Result<(Vec<String>, bool), String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|_| "Expected a JSON body".to_string())?;
    let arr = v.get("paths").and_then(|x| x.as_array()).ok_or_else(|| "send needs a \"paths\" array".to_string())?;
    let mut paths: Vec<String> = Vec::new();
    for item in arr {
        let p = item.as_str().unwrap_or("").trim().to_string();
        if p.is_empty() { continue; }
        if !paths.contains(&p) { paths.push(p); }
        if paths.len() >= 50 { break; }
    }
    if paths.is_empty() {
        return Err("send needs at least one non-empty path".into());
    }
    let flick = v.get("flick").and_then(|x| x.as_bool()).unwrap_or(false);
    Ok((paths, flick))
}

/// Extract the trimmed "text" field from a JSON body like {"text":"..."}.
pub fn json_text(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    v.get("text").and_then(|t| t.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Pure router used by both the live server and unit tests.
pub fn build_api_response(
    shared: &Arc<Mutex<ApiShared>>,
    method: &str,
    path: &str,
    query: &str,
    body: &str,
    bearer: Option<&str>,
) -> (&'static str, &'static str, String) {
    let ctype = "application/json; charset=utf-8";
    let j = |status: &'static str, v: serde_json::Value| -> (&'static str, &'static str, String) { (status, ctype, v.to_string()) };
    let mut st = shared.lock().unwrap();
    if !path.starts_with("/v1/") {
        return j("404 Not Found", serde_json::json!({"ok": false, "error": "Unknown endpoint"}));
    }
    if !token_ok(&st, query, bearer) {
        return j("401 Unauthorized", serde_json::json!({"ok": false, "error": "Access token missing or wrong"}));
    }
    if !st.enabled {
        return j("503 Service Unavailable", serde_json::json!({"ok": false, "error": "Local API is off"}));
    }
    st.requests = st.requests.wrapping_add(1);
    match (method, path) {
        ("GET", "/v1/status") => j("200 OK", serde_json::json!({
            "ok": true,
            "app": "TwinDesk Native",
            "api": "v1",
            "version": crate::app::VERSION,
            "name": st.name,
            "peer": st.peer,
            "peers": st.peers.len(),
            "clipboard": st.clipboard,
            "transfers_done": st.transfers_done,
            "files": st.received_files.len(),
            "activity": st.activity.len(),
            "port": st.port,
            "requests": st.requests,
            "drops": st.drops,
            "clips": st.clips,
            "notifies": st.notifies,
            "inputs": st.inputs,
            "language": st.language,
            "encryption_at_rest": st.encrypt,
            "plugins": st.plugins.len(),
            "udp_lane": {"enabled": st.lane_enabled, "port": st.lane_port, "received": st.lane_received, "rejected": st.lane_rejected},
            "pairing_code": st.pairing_code,
        })),
        ("GET", "/v1/plugins") => {
            let plugins: Vec<serde_json::Value> = st.plugins.iter().map(|m| {
                let actions: Vec<serde_json::Value> = m.actions.iter().map(|(label, kind)| serde_json::json!({"label": label, "kind": kind})).collect();
                serde_json::json!({"name": m.name, "version": m.version, "enabled": m.enabled, "actions": actions})
            }).collect();
            j("200 OK", serde_json::json!({"ok": true, "plugins": plugins}))
        }
        ("GET", "/v1/routes") => {
            let channels = ["files", "terminal", "input", "drive"];
            let routes: Vec<serde_json::Value> = channels.iter().enumerate().map(|(i, ch)| serde_json::json!({
                "channel": ch,
                "peer_id": st.routes.get(i).cloned().unwrap_or_default(),
                "target": st.resolved_routes.get(i).cloned().unwrap_or_default(),
            })).collect();
            j("200 OK", serde_json::json!({"ok": true, "routes": routes}))
        }
        ("GET", "/v1/peers") => {
            let peers: Vec<serde_json::Value> = st.peers.iter().map(|p| serde_json::json!({
                "id": p.id, "name": p.name, "address": p.address, "primary": p.primary
            })).collect();
            j("200 OK", serde_json::json!({"ok": true, "peers": peers}))
        }
        ("GET", "/v1/files") => {
            let files: Vec<serde_json::Value> = st.received_files.iter().map(|(n, s)| serde_json::json!({"name": n, "size": s})).collect();
            j("200 OK", serde_json::json!({"ok": true, "files": files}))
        }
        ("GET", "/v1/activity") => {
            let kind_f = query_param(query, "kind").unwrap_or_default().to_lowercase();
            let q_f = query_param(query, "q").unwrap_or_default().to_lowercase();
            let items: Vec<serde_json::Value> = st.activity.iter()
                .filter(|(k, t, _)| (kind_f.is_empty() || k.eq_ignore_ascii_case(&kind_f)) && (q_f.is_empty() || t.to_lowercase().contains(&q_f)))
                .map(|(k, t, ts)| serde_json::json!({"kind": k, "text": t, "ts": ts})).collect();
            j("200 OK", serde_json::json!({"ok": true, "count": items.len(), "activity": items}))
        }
        ("POST", "/v1/drop") => {
            if json_text(body).is_some() {
                st.drops = st.drops.wrapping_add(1);
                j("200 OK", serde_json::json!({"ok": true, "message": "Drop queued"}))
            } else {
                j("400 Bad Request", serde_json::json!({"ok": false, "error": "Expected JSON {\"text\": \"...\"}"}))
            }
        }
        ("POST", "/v1/clipboard") => {
            if json_text(body).is_some() {
                st.clips = st.clips.wrapping_add(1);
                j("200 OK", serde_json::json!({"ok": true, "message": "Clipboard set"}))
            } else {
                j("400 Bad Request", serde_json::json!({"ok": false, "error": "Expected JSON {\"text\": \"...\"}"}))
            }
        }
        ("POST", "/v1/input") => match crate::net::web::parse_input_json(body) {
            Ok(_) => {
                st.inputs = st.inputs.wrapping_add(1);
                j("200 OK", serde_json::json!({"ok": true, "message": "Input queued"}))
            }
            Err(e) => j("400 Bad Request", serde_json::json!({"ok": false, "error": e})),
        },
        ("POST", "/v1/files/send") => {
            match parse_send_files_json(body) {
                Ok((paths, _)) => {
                    st.sends = st.sends.wrapping_add(1);
                    j("200 OK", serde_json::json!({"ok": true, "queued": paths.len(), "message": "Files queued"}))
                }
                Err(e) => j("400 Bad Request", serde_json::json!({"ok": false, "error": e})),
            }
        }
        ("POST", "/v1/connect") => match parse_connect_json(body) {
            Ok((addr, code)) => j("200 OK", serde_json::json!({"ok": true, "message": format!("Connecting to {addr}{}", if code.is_some() { " with pairing code" } else { "" })})),
            Err(e) => j("400 Bad Request", serde_json::json!({"ok": false, "error": e})),
        },
        ("POST", "/v1/pairing") => match parse_pairing_json(body) {
            Ok(on) => j("200 OK", serde_json::json!({"ok": true, "message": if on { "Pairing mode on" } else { "Pairing mode off" }})),
            Err(e) => j("400 Bad Request", serde_json::json!({"ok": false, "error": e})),
        },
        ("POST", "/v1/notify") => {
            match parse_notify_json(body) {
                Ok(_) => {
                    st.notifies = st.notifies.wrapping_add(1);
                    j("200 OK", serde_json::json!({"ok": true, "message": "Notification queued"}))
                }
                Err(e) => j("400 Bad Request", serde_json::json!({"ok": false, "error": e})),
            }
        }
        (_, "/v1/connect") | (_, "/v1/pairing") | (_, "/v1/status") | (_, "/v1/peers") | (_, "/v1/files") | (_, "/v1/files/send") | (_, "/v1/activity") | (_, "/v1/drop") | (_, "/v1/clipboard") | (_, "/v1/plugins") | (_, "/v1/routes") | (_, "/v1/notify") | (_, "/v1/input") => {
            j("405 Method Not Allowed", serde_json::json!({"ok": false, "error": "Method not allowed for this endpoint"}))
        }
        _ => j("404 Not Found", serde_json::json!({"ok": false, "error": "Unknown endpoint"})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared(enabled: bool) -> Arc<Mutex<ApiShared>> {
        Arc::new(Mutex::new(ApiShared {
            enabled,
            token: "tok123".into(),
            name: "PC".into(),
            peer: "Laptop".into(),
            peers: vec![ApiPeer { id: "p1".into(), name: "Laptop".into(), address: "10.0.0.2:47801".into(), primary: true }],
            clipboard: 3,
            transfers_done: 2,
            activity: vec![("files".into(), "Sent a.txt".into(), 1000)],
            received_files: vec![("a.txt".into(), 12)],
            language: "en".into(),
            encrypt: true,
            plugins: vec![ApiPlugin { name: "Demo".into(), version: "1.0".into(), enabled: true, actions: vec![("Copy hi".into(), "copy_text".into())] }],
            routes: ["".into(), "p1".into(), "".into(), "".into()],
            resolved_routes: ["Laptop".into(), "Laptop".into(), "Laptop".into(), "".into()],
            port: 47811,
            ..Default::default()
        }))
    }

    #[test]
    fn api_connect_and_pairing_validation() {
        let (addr, code) = parse_connect_json("{\"addr\":\"127.0.0.1:47853\",\"code\":\"123456\"}").unwrap();
        assert_eq!(addr, "127.0.0.1:47853");
        assert_eq!(code.as_deref(), Some("123456"));
        let (addr2, code2) = parse_connect_json("{\"addr\":\"127.0.0.1:47853\"}").unwrap();
        assert_eq!(addr2, "127.0.0.1:47853");
        assert!(code2.is_none());
        assert!(parse_connect_json("{\"addr\":\"nohost\"}").is_err());
        assert!(parse_connect_json("{\"addr\":\"h:1\",\"code\":\"12ab\"}").is_err());
        assert!(parse_connect_json("not json").is_err());
        assert_eq!(parse_pairing_json("{\"on\":true}"), Ok(true));
        assert_eq!(parse_pairing_json("{\"on\":false}"), Ok(false));
        assert!(parse_pairing_json("{\"on\":\"yes\"}").is_err());
    }

    #[test]
    fn api_requires_token_and_enabled() {
        let sh = shared(true);
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/status", "", "", None);
        assert_eq!(st, "401 Unauthorized");
        assert!(body.contains("\"ok\":false"));
        let (st, _, _) = build_api_response(&sh, "GET", "/v1/status", "k=wrong", "", None);
        assert_eq!(st, "401 Unauthorized");
        let (st, _, _) = build_api_response(&sh, "GET", "/v1/status", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        let (st, _, _) = build_api_response(&sh, "GET", "/v1/status", "k=tok123", "", None);
        assert_eq!(st, "200 OK");
        let off = shared(false);
        let (st, _, _) = build_api_response(&off, "GET", "/v1/status", "", "", Some("tok123"));
        assert_eq!(st, "503 Service Unavailable");
    }

    #[test]
    fn api_status_peers_files_activity() {
        let sh = shared(true);
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/status", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["peer"], "Laptop");
        assert_eq!(v["peers"], 1);
        assert_eq!(v["clipboard"], 3);
        assert_eq!(v["files"], 1);
        assert_eq!(v["language"], "en");
        assert_eq!(v["encryption_at_rest"], true);
        assert_eq!(v["plugins"], 1);
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/peers", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("10.0.0.2:47801"));
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/files", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("a.txt"));
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/activity", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("Sent a.txt"));
    }

    #[test]
    fn api_notify_validation() {
        assert_eq!(parse_notify_json("{\"title\":\"Build done\",\"body\":\"All green\"}").unwrap(), ("info".into(), "Build done".into(), "All green".into()));
        assert_eq!(parse_notify_json("{\"title\":\"T\",\"body\":\"B\",\"kind\":\"warn\"}").unwrap().0, "warn");
        assert_eq!(parse_notify_json("{\"title\":\"T\",\"body\":\"B\",\"kind\":\"weird\"}").unwrap().0, "info");
        assert!(parse_notify_json("{\"title\":\"\",\"body\":\"B\"}").is_err());
        assert!(parse_notify_json("{\"title\":\"T\"}").is_err());
        assert!(parse_notify_json("nope").is_err());
        let sh = shared(true);
        let (st, _, body) = build_api_response(&sh, "POST", "/v1/notify", "", "{\"title\":\"Hi\",\"body\":\"There\"}", Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("Notification queued"));
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/notify", "", "{\"title\":\"\"}", Some("tok123"));
        assert_eq!(st, "400 Bad Request");
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/notify", "", "{\"title\":\"Hi\",\"body\":\"There\"}", None);
        assert_eq!(st, "401 Unauthorized");
        let (st, _, _) = build_api_response(&sh, "GET", "/v1/notify", "", "", Some("tok123"));
        assert_eq!(st, "405 Method Not Allowed");
    }

    #[test]
    fn api_input_validation() {
        let sh = shared(true);
        let (st, _, body) = build_api_response(&sh, "POST", "/v1/input", "", "{\"kind\":\"click_left\",\"x\":0.5,\"y\":0.5}", Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("Input queued"));
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/input", "", "{\"kind\":\"key\",\"value\":\"ctrl+c\"}", Some("tok123"));
        assert_eq!(st, "200 OK");
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/input", "", "{\"kind\":\"text\",\"value\":\"hello\"}", Some("tok123"));
        assert_eq!(st, "200 OK");
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/input", "", "{\"kind\":\"drag\",\"x\":0.1,\"y\":0.2,\"value\":\"0.8,0.9\"}", Some("tok123"));
        assert_eq!(st, "200 OK");
        let (st, _, body) = build_api_response(&sh, "POST", "/v1/input", "", "{\"kind\":\"exec\"}", Some("tok123"));
        assert_eq!(st, "400 Bad Request");
        assert!(body.contains("Unsupported input kind"));
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/input", "", "{\"kind\":\"key\",\"value\":\"meta+z\"}", Some("tok123"));
        assert_eq!(st, "400 Bad Request");
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/input", "", "{\"kind\":\"click_left\"}", None);
        assert_eq!(st, "401 Unauthorized");
        let (st, _, _) = build_api_response(&sh, "GET", "/v1/input", "", "", Some("tok123"));
        assert_eq!(st, "405 Method Not Allowed");
        assert_eq!(sh.lock().unwrap().inputs, 4);
    }

    #[test]
    fn cli_payload_builders() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&cli_input_json(&a(&["key", "ctrl", "+", "a"])).unwrap()).unwrap()["kind"], "key");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&cli_input_json(&a(&["text", "hello", "world"])).unwrap()).unwrap()["value"], "hello world");
        let v: serde_json::Value = serde_json::from_str(&cli_input_json(&a(&["click", "0.25", "0.75"])).unwrap()).unwrap();
        assert_eq!(v["kind"], "click_left");
        assert!((v["x"].as_f64().unwrap() - 0.25).abs() < 1e-9);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&cli_input_json(&a(&["rclick", "0.5", "0.5"])).unwrap()).unwrap()["kind"], "click_right");
        let v: serde_json::Value = serde_json::from_str(&cli_input_json(&a(&["drag", "0.1", "0.2", "0.8", "0.9"])).unwrap()).unwrap();
        assert_eq!(v["kind"], "drag");
        assert_eq!(v["value"], "0.8,0.9");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&cli_input_json(&a(&["wheel", "-120"])).unwrap()).unwrap()["value"], "-120");
        assert!(cli_input_json(&a(&["click", "x", "0.5"])).is_err());
        assert!(cli_input_json(&a(&["key"])).is_err());
        assert!(cli_input_json(&a(&["nope"])).is_err());
        assert!(cli_input_json(&a(&["wheel"])).is_err());
        let n: serde_json::Value = serde_json::from_str(&cli_notify_json(&a(&["Build done", "All", "green"])).unwrap()).unwrap();
        assert_eq!(n["title"], "Build done");
        assert_eq!(n["body"], "All green");
        assert!(cli_notify_json(&a(&["Only title"])).is_err());
        assert!(cli_notify_json(&a(&["Title", "  "])).is_err());
    }

    #[test]
    fn api_plugins_and_routes() {
        let sh = shared(true);
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/plugins", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["plugins"][0]["name"], "Demo");
        assert_eq!(v["plugins"][0]["enabled"], true);
        assert_eq!(v["plugins"][0]["actions"][0]["label"], "Copy hi");
        assert_eq!(v["plugins"][0]["actions"][0]["kind"], "copy_text");
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/routes", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["routes"].as_array().unwrap().len(), 4);
        assert_eq!(v["routes"][0]["channel"], "files");
        assert_eq!(v["routes"][0]["target"], "Laptop");
        assert_eq!(v["routes"][1]["peer_id"], "p1");
        assert_eq!(v["routes"][3]["target"], "");
        // Auth still applies to the new endpoints.
        let (st, _, _) = build_api_response(&sh, "GET", "/v1/plugins", "", "", None);
        assert_eq!(st, "401 Unauthorized");
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/routes", "", "", Some("tok123"));
        assert_eq!(st, "405 Method Not Allowed");
    }

    #[test]
    fn api_send_files_validation() {
        let (paths, flick) = parse_send_files_json(r#"{"paths":["C:/a.txt","C:/a.txt","  ","C:/b.png"],"flick":true}"#).unwrap();
        assert_eq!(paths, vec!["C:/a.txt".to_string(), "C:/b.png".to_string()]);
        assert!(flick);
        let (_, flick2) = parse_send_files_json(r#"{"paths":["C:/a.txt"]}"#).unwrap();
        assert!(!flick2);
        assert!(parse_send_files_json(r#"{"paths":[]}"#).is_err());
        assert!(parse_send_files_json(r#"{"paths":["  "]}"#).is_err());
        assert!(parse_send_files_json(r#"{"nope":1}"#).is_err());
        let sh = shared(true);
        let (st, _, body) = build_api_response(&sh, "POST", "/v1/files/send", "", r#"{"paths":["C:/a.txt"],"flick":true}"#, Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("\"queued\":1"));
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/files/send", "", r#"{"paths":[]}"#, Some("tok123"));
        assert_eq!(st, "400 Bad Request");
    }

    #[test]
    fn api_activity_supports_kind_and_text_filters() {
        let sh = shared(true);
        {
            let mut g = sh.lock().unwrap();
            g.activity = vec![
                ("files".into(), "Sent report.pdf".into(), 3),
                ("clipboard".into(), "Copied hello".into(), 2),
                ("files".into(), "Pulled photo.jpg".into(), 1),
            ];
        }
        let (st, _, body) = build_api_response(&sh, "GET", "/v1/activity", "", "", Some("tok123"));
        assert_eq!(st, "200 OK");
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["count"], 3);
        let (_, _, body) = build_api_response(&sh, "GET", "/v1/activity", "kind=files", "", Some("tok123"));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["count"], 2);
        let (_, _, body) = build_api_response(&sh, "GET", "/v1/activity", "kind=files&q=PHOTO", "", Some("tok123"));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["count"], 1);
        assert_eq!(v["activity"][0]["text"], "Pulled photo.jpg");
        let (_, _, body) = build_api_response(&sh, "GET", "/v1/activity", "q=hello%20world", "", Some("tok123"));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["count"], 0);
        assert_eq!(query_param("k=t&q=hello+world", "q").as_deref(), Some("hello world"));
        assert_eq!(query_param("kind=files", "missing"), None);
    }

    #[test]
    fn api_drop_and_clipboard_validation() {
        let sh = shared(true);
        let (st, _, body) = build_api_response(&sh, "POST", "/v1/drop", "", "{\"text\":\"hello\"}", Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("Drop queued"));
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/drop", "", "{\"text\":\"   \"}", Some("tok123"));
        assert_eq!(st, "400 Bad Request");
        let (st, _, _) = build_api_response(&sh, "POST", "/v1/clipboard", "", "not json", Some("tok123"));
        assert_eq!(st, "400 Bad Request");
        let (st, _, body) = build_api_response(&sh, "POST", "/v1/clipboard", "", "{\"text\":\"clip\"}", Some("tok123"));
        assert_eq!(st, "200 OK");
        assert!(body.contains("Clipboard set"));
        assert_eq!(json_text("{\"text\":\" a b \"}"), Some("a b".into()));
        assert_eq!(json_text("{\"nope\":1}"), None);
        let (st, _, _) = build_api_response(&sh, "DELETE", "/v1/status", "", "", Some("tok123"));
        assert_eq!(st, "405 Method Not Allowed");
        let (st, _, _) = build_api_response(&sh, "GET", "/v1/nope", "", "", Some("tok123"));
        assert_eq!(st, "404 Not Found");
        let (st, _, _) = build_api_response(&sh, "GET", "/other", "", "", Some("tok123"));
        assert_eq!(st, "404 Not Found");
    }
}
