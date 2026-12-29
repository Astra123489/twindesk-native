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
    pub requests: u64,
    pub drops: u64,
    pub clips: u64,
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

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &self,
        name: &str,
        peer: &str,
        peers: Vec<ApiPeer>,
        clipboard: usize,
        transfers_done: usize,
        activity: Vec<(String, String, i64)>,
        received_files: Vec<(String, u64)>,
    ) {
        let mut s = self.shared.lock().unwrap();
        s.name = name.to_string();
        s.peer = peer.to_string();
        s.peers = peers;
        s.clipboard = clipboard;
        s.transfers_done = transfers_done;
        s.activity = activity;
        s.received_files = received_files;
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
        if let Some(text) = json_text(&body_text) {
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
        })),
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
            let items: Vec<serde_json::Value> = st.activity.iter().map(|(k, t, ts)| serde_json::json!({"kind": k, "text": t, "ts": ts})).collect();
            j("200 OK", serde_json::json!({"ok": true, "activity": items}))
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
        (_, "/v1/status") | (_, "/v1/peers") | (_, "/v1/files") | (_, "/v1/activity") | (_, "/v1/drop") | (_, "/v1/clipboard") => {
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
            port: 47811,
            ..Default::default()
        }))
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
