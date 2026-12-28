// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Basic TwinDesk Web companion: status page + Drop form on a local HTTP port (off by default).
use crate::events::AppEvent;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Default)]
pub struct WebShared {
    pub enabled: bool,
    pub name: String,
    pub peer: String,
    pub clipboard: usize,
    pub transfers_done: usize,
    pub clip_preview: Vec<String>,
    pub activity: Vec<String>,
    pub requests: u64,
    pub port: u16,
}

#[derive(Clone)]
pub struct WebHandle {
    shared: Arc<Mutex<WebShared>>,
    pub port: u16,
}

impl WebHandle {
    pub fn set_enabled(&self, on: bool) { self.shared.lock().unwrap().enabled = on; }
    pub fn enabled(&self) -> bool { self.shared.lock().unwrap().enabled }
    pub fn requests(&self) -> u64 { self.shared.lock().unwrap().requests }
    pub fn update(&self, name: &str, peer: &str, clipboard: usize, transfers_done: usize, activity: Vec<String>, clip_preview: Vec<String>) {
        let mut s = self.shared.lock().unwrap();
        s.name = name.to_string();
        s.peer = peer.to_string();
        s.clipboard = clipboard;
        s.transfers_done = transfers_done;
        s.activity = activity;
        s.clip_preview = clip_preview;
    }
}

pub fn start(port: u16, enabled: bool, events: Sender<AppEvent>, ctx: egui::Context) -> Result<WebHandle, String> {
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
    let shared = Arc::new(Mutex::new(WebShared { enabled, port: actual_port, ..Default::default() }));
    let sh = shared.clone();
    thread::Builder::new().name("td-web".into()).spawn(move || {
        for stream in listener.incoming() {
            if let Ok(s) = stream {
                let sh2 = sh.clone();
                let ev = events.clone();
                let cx = ctx.clone();
                thread::spawn(move || handle_client(sh2, s, ev, cx));
            }
        }
    }).map_err(|e| e.to_string())?;
    Ok(WebHandle { shared, port: actual_port })
}

fn handle_client(shared: Arc<Mutex<WebShared>>, mut stream: TcpStream, events: Sender<AppEvent>, ctx: egui::Context) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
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
    let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let content_length: usize = lines.find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.trim().eq_ignore_ascii_case("content-length") { v.trim().parse::<usize>().ok() } else { None }
    }).unwrap_or(0).min(64 * 1024);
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
    let (status, ctype, resp) = build_response(&shared, &method, &path, &body_text);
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
    let response = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{resp}", resp.len());
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn form_text(body: &str) -> String {
    let raw = body.trim();
    let raw = raw.strip_prefix("body=").unwrap_or(raw);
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

/// Pure request router so it can be unit-tested without sockets.
pub fn build_response(shared: &Arc<Mutex<WebShared>>, method: &str, path: &str, body: &str) -> (&'static str, &'static str, String) {
    {
        let mut s = shared.lock().unwrap();
        if !s.enabled && path != "/favicon.ico" {
            return ("503 Service Unavailable", "text/html; charset=utf-8", page_off());
        }
        s.requests = s.requests.wrapping_add(1);
    }
    let snap = {
        let s = shared.lock().unwrap();
        (s.name.clone(), s.peer.clone(), s.clipboard, s.transfers_done, s.activity.clone(), s.clip_preview.clone())
    };
    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => ("200 OK", "text/html; charset=utf-8", page_home(&snap.0, &snap.1, snap.2, snap.3, &snap.4, &snap.5)),
        ("GET", "/api/status") => {
            let json = serde_json::json!({
                "app": "TwinDesk Native",
                "version": crate::app::VERSION,
                "name": snap.0,
                "peer": if snap.1.is_empty() { serde_json::Value::Null } else { serde_json::Value::String(snap.1.clone()) },
                "clipboard_items": snap.2,
                "transfers_done": snap.3,
                "activity": snap.4,
            });
            ("200 OK", "application/json; charset=utf-8", json.to_string())
        }
        ("POST", "/drop") => {
            let text = form_text(body);
            if text.is_empty() {
                ("400 Bad Request", "text/plain; charset=utf-8", "Empty Drop message".into())
            } else {
                ("303 See Other", "text/html; charset=utf-8", "<html><body>Sent. <a href=\"/\">Back</a></body></html>".into())
            }
        }
        ("POST", "/clipboard") => {
            let text = form_text(body);
            if text.is_empty() {
                ("400 Bad Request", "text/plain; charset=utf-8", "Empty clipboard text".into())
            } else {
                ("303 See Other", "text/html; charset=utf-8", "<html><body>Sent. <a href=\"/\">Back</a></body></html>".into())
            }
        }
        ("GET", "/favicon.ico") => ("204 No Content", "image/x-icon", String::new()),
        _ => ("404 Not Found", "text/plain; charset=utf-8", "Not found".into()),
    }
}

fn page_off() -> String {
    "<!doctype html><html><head><meta charset=\"utf-8\"><title>TwinDesk Native Web</title></head><body style=\"font-family:Segoe UI,sans-serif;background:#0c1118;color:#e9eef6;padding:40px\"><h1>TwinDesk Web is off</h1><p>Turn on <b>Web access</b> in TwinDesk Native → TwinDesk Web on the computer.</p></body></html>".to_string()
}

fn page_home(name: &str, peer: &str, clipboard: usize, transfers: usize, activity: &[String], clips: &[String]) -> String {
    let peer_html = if peer.is_empty() { "<span style=\"color:#ff9f0a\">not connected</span>".to_string() } else { format!("<span style=\"color:#34c759\">{}</span>", esc(peer)) };
    let items: String = activity.iter().map(|a| format!("<li>{}</li>", esc(a))).collect();
    let clip_items: String = clips.iter().map(|c| format!("<li><code style=\"color:#b8c2d1\">{}</code></li>", esc(c))).collect();
    format!("<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta http-equiv=\"refresh\" content=\"4\"><title>TwinDesk Native Web</title></head><body style=\"font-family:Segoe UI,system-ui,sans-serif;background:#0c1118;color:#e9eef6;margin:0;padding:24px\"><div style=\"max-width:640px;margin:0 auto\"><h1 style=\"margin:0 0 4px\">TwinDesk <span style=\"color:#0a84ff\">Web</span></h1><p style=\"color:#8d9aae;margin-top:0\">Basic companion: live status and Drop. The full upstream web client (screen, files, clipboard, remote, Deck) is not ported yet.</p><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><div style=\"color:#5f6c80;font-size:12px\">COMPUTER</div><div style=\"font-size:22px;font-weight:600\">{}</div><div style=\"margin-top:8px\">Connected peer: {}</div><div style=\"margin-top:4px;color:#8d9aae\">Clipboard items: {} · Transfers done: {}</div></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Drop a message or link</h2><form method=\"post\" action=\"/drop\"><textarea name=\"x\" id=\"t\" rows=\"3\" style=\"width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit\" placeholder=\"Type here, then Send\"></textarea><button type=\"submit\" style=\"margin-top:8px;background:#0a84ff;color:white;border:0;border-radius:9px;padding:9px 16px;font-weight:600\">Send Drop</button></form></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Send clipboard text</h2><form method=\"post\" action=\"/clipboard\"><textarea name=\"body\" rows=\"2\" style=\"width:100%;box-sizing:border-box;background:#0f151e;color:#e9eef6;border:1px solid #232d3d;border-radius:10px;padding:10px;font:inherit\" placeholder=\"Text to put on the computer clipboard (and sync to its peer)\"></textarea><button type=\"submit\" style=\"margin-top:8px;background:#30b0c7;color:white;border:0;border-radius:9px;padding:9px 16px;font-weight:600\">Send clipboard</button></form><h3 style=\"margin:14px 0 6px;font-size:14px;color:#8d9aae\">Recent text</h3><ul style=\"margin:0;padding-left:18px\">{}</ul></div><div style=\"background:#141b26;border:1px solid #232d3d;border-radius:14px;padding:16px;margin:14px 0\"><h2 style=\"margin:0 0 8px;font-size:17px\">Recent activity</h2><ul style=\"margin:0;padding-left:18px;color:#b8c2d1\">{}</ul></div><p style=\"color:#5f6c80;font-size:12px\">TwinDesk Native · GPL-3.0 · local network only</p></div></body></html>", esc(name), peer_html, clipboard, transfers, if clip_items.is_empty() { "<li style=\"color:#5f6c80\">No text clipboard items yet</li>".to_string() } else { clip_items }, if items.is_empty() { "<li>No activity yet</li>".to_string() } else { items })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(enabled: bool) -> Arc<Mutex<WebShared>> {
        Arc::new(Mutex::new(WebShared { enabled, name: "PC".into(), peer: "Laptop".into(), clipboard: 3, transfers_done: 2, clip_preview: vec!["hello".into()], activity: vec!["Connected".into()], requests: 0, port: 47810 }))
    }

    #[test]
    fn routes_status_and_drop() {
        let sh = snap(true);
        let (st, ct, body) = build_response(&sh, "GET", "/", "");
        assert_eq!(st, "200 OK");
        assert!(ct.starts_with("text/html"));
        assert!(body.contains("PC") && body.contains("Laptop"));
        let (st, ct, body) = build_response(&sh, "GET", "/api/status", "");
        assert_eq!(st, "200 OK");
        assert!(ct.starts_with("application/json"));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["clipboard_items"], 3);
        let (st, _, _) = build_response(&sh, "POST", "/drop", "body=hello+world%21");
        assert_eq!(st, "303 See Other");
        assert_eq!(form_text("body=hello+world%21"), "hello world!");
        let (st, _, _) = build_response(&sh, "POST", "/drop", "   ");
        assert_eq!(st, "400 Bad Request");
        let (st, _, _) = build_response(&sh, "POST", "/clipboard", "body=copy+me%21");
        assert_eq!(st, "303 See Other");
        let (st, _, _) = build_response(&sh, "POST", "/clipboard", "body=");
        assert_eq!(st, "400 Bad Request");
        let (_, _, page) = build_response(&sh, "GET", "/", "");
        assert!(page.contains("Send clipboard text") && page.contains("hello"));
        let (st, _, _) = build_response(&sh, "GET", "/nope", "");
        assert_eq!(st, "404 Not Found");
        let off = snap(false);
        let (st, _, _) = build_response(&off, "GET", "/", "");
        assert_eq!(st, "503 Service Unavailable");
        assert_eq!(off.lock().unwrap().requests, 0);
    }

    #[test]
    fn escapes_html() {
        assert_eq!(esc("<b>&\"x\"</b>"), "&lt;b&gt;&amp;&quot;x&quot;&lt;/b&gt;");
    }
}
