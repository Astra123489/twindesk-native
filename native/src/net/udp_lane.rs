// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// tdv2 UDP input lane: opt-in, token-authenticated, fire-and-forget JSON datagrams carrying the
// same input events as the Web / Local API (move, click_left, click_right, drag, wheel, text, key).
// It skips the TCP/TLS session for low-latency pointer traffic; received events are routed exactly
// like Local API input (input channel target, plus remote-control consent on the receiving side).
use crate::events::AppEvent;
use std::net::UdpSocket;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Largest datagram accepted (text input is capped at 5000 chars, so 16 KiB is plenty).
pub const MAX_DATAGRAM: usize = 16 * 1024;

#[derive(Default, Clone, Debug)]
pub struct LaneStats {
    pub enabled: bool,
    pub port: u16,
    /// Set when the configured port could not be bound (the lane then listens on an ephemeral port).
    pub error: Option<String>,
    pub received: u64,
    pub accepted: u64,
    pub rejected: u64,
    pub last_from: String,
}

struct LaneShared {
    enabled: bool,
    port: u16,
    token: String,
    error: Option<String>,
    received: u64,
    accepted: u64,
    rejected: u64,
    last_from: String,
}

#[derive(Clone)]
pub struct UdpLane {
    shared: Arc<Mutex<LaneShared>>,
    sock: Arc<UdpSocket>,
}

/// Comparison that does not stop at the first mismatching byte, so the token check
/// does not leak a prefix match through timing.
fn token_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Validate a lane datagram: {"token":"…","kind":"move","x":0.5,"y":0.5,"value":""}.
pub fn parse_datagram(text: &str, token: &str) -> Result<(String, f32, f32, String), String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| "Expected a JSON datagram".to_string())?;
    let got = v.get("token").and_then(|t| t.as_str()).unwrap_or("");
    if token.is_empty() || !token_eq(got, token) {
        return Err("Bad or missing lane token".into());
    }
    crate::net::web::parse_input_json(text)
}

/// Build the JSON datagram for one input event.
pub fn build_datagram(token: &str, kind: &str, x: f32, y: f32, value: &str) -> String {
    serde_json::json!({ "token": token, "kind": kind, "x": x, "y": y, "value": value }).to_string()
}

/// Send a pre-built datagram to a lane address ("host:port"). Fire-and-forget.
pub fn send_raw(addr: &str, datagram: &str) -> Result<usize, String> {
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("Cannot open a UDP socket: {e}"))?;
    sock.send_to(datagram.as_bytes(), addr).map_err(|e| format!("UDP send to {addr} failed: {e}"))
}

/// Build and send one input event to a lane address.
pub fn send_input(addr: &str, token: &str, kind: &str, x: f32, y: f32, value: &str) -> Result<usize, String> {
    send_raw(addr, &build_datagram(token, kind, x, y, value))
}

impl UdpLane {
    pub fn start(port: u16, enabled: bool, token: String, events: Sender<AppEvent>, ctx: egui::Context) -> Result<Self, String> {
        let (sock, actual_port, error) = match UdpSocket::bind(("0.0.0.0", port)) {
            Ok(s) => {
                let p = s.local_addr().map(|a| a.port()).unwrap_or(port);
                (s, p, None)
            }
            Err(e) => {
                let s = UdpSocket::bind(("0.0.0.0", 0)).map_err(|e2| format!("tdv2 UDP lane could not bind: {e2} ({e})"))?;
                let p = s.local_addr().map(|a| a.port()).unwrap_or(0);
                (s, p, Some(format!("UDP port {port} is already in use ({e}); the lane listens on {p} instead")))
            }
        };
        let sock = Arc::new(sock);
        let shared = Arc::new(Mutex::new(LaneShared {
            enabled,
            port: actual_port,
            token,
            error,
            received: 0,
            accepted: 0,
            rejected: 0,
            last_from: String::new(),
        }));
        let s2 = sock.clone();
        let sh2 = shared.clone();
        thread::Builder::new().name("td-udp-lane".into()).spawn(move || {
            let _ = s2.set_read_timeout(Some(Duration::from_millis(300)));
            let mut buf = vec![0u8; MAX_DATAGRAM];
            loop {
                match s2.recv_from(&mut buf) {
                    Ok((n, from)) => {
                        let text = String::from_utf8_lossy(&buf[..n]).to_string();
                        let (enabled, token) = {
                            let g = sh2.lock().unwrap();
                            (g.enabled, g.token.clone())
                        };
                        let parsed = if enabled { parse_datagram(&text, &token) } else { Err("tdv2 UDP lane is off".to_string()) };
                        let mut g = sh2.lock().unwrap();
                        g.received += 1;
                        g.last_from = from.ip().to_string();
                        match parsed {
                            Ok((kind, x, y, value)) => {
                                g.accepted += 1;
                                drop(g);
                                let _ = events.send(AppEvent::LaneInput { kind, x, y, value });
                                ctx.request_repaint();
                            }
                            Err(_) => {
                                g.rejected += 1;
                            }
                        }
                    }
                    Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                    Err(_) => thread::sleep(Duration::from_millis(50)),
                }
            }
        }).map_err(|e| e.to_string())?;
        Ok(Self { shared, sock })
    }

    pub fn stats(&self) -> LaneStats {
        let g = self.shared.lock().unwrap();
        LaneStats {
            enabled: g.enabled,
            port: g.port,
            error: g.error.clone(),
            received: g.received,
            accepted: g.accepted,
            rejected: g.rejected,
            last_from: g.last_from.clone(),
        }
    }

    /// The port the lane is actually listening on (may differ from the setting if it was busy).
    pub fn port(&self) -> u16 { self.shared.lock().unwrap().port }

    pub fn set_enabled(&self, on: bool) { self.shared.lock().unwrap().enabled = on; }

    pub fn set_token(&self, token: &str) { self.shared.lock().unwrap().token = token.to_string(); }

    pub fn token(&self) -> String { self.shared.lock().unwrap().token.clone() }

    /// Send one input event through the bound lane socket to `addr`, using the current lane token.
    pub fn send_test(&self, addr: &str, kind: &str, x: f32, y: f32, value: &str) -> Result<usize, String> {
        let token = self.token();
        let d = build_datagram(&token, kind, x, y, value);
        self.sock.send_to(d.as_bytes(), addr).map_err(|e| format!("UDP send to {addr} failed: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn datagram_requires_matching_token_and_valid_kind() {
        let d = build_datagram("tok123", "move", 0.25, 0.75, "");
        assert_eq!(parse_datagram(&d, "tok123").unwrap(), ("move".to_string(), 0.25, 0.75, String::new()));
        assert!(parse_datagram(&d, "other").is_err());
        assert!(parse_datagram(&d, "").is_err());
        assert!(parse_datagram("not json", "tok123").is_err());
        let bad = build_datagram("tok123", "exec", 0.5, 0.5, "");
        assert!(parse_datagram(&bad, "tok123").is_err());
        let key = build_datagram("tok123", "key", 0.0, 0.0, "ctrl+a");
        assert_eq!(parse_datagram(&key, "tok123").unwrap().3, "ctrl+a");
        // A datagram without any token field is rejected.
        assert!(parse_datagram("{\"kind\":\"move\",\"x\":0.1,\"y\":0.1}", "tok123").is_err());
    }

    #[test]
    fn lane_delivers_accepted_and_counts_rejected_datagrams() {
        let (tx, rx) = channel();
        let lane = UdpLane::start(0, true, "lanetok".into(), tx, egui::Context::default()).unwrap();
        let addr = format!("127.0.0.1:{}", lane.port());
        send_input(&addr, "lanetok", "move", 0.3, 0.6, "").unwrap();
        let ev = rx.recv_timeout(Duration::from_secs(2)).expect("lane event");
        match ev {
            AppEvent::LaneInput { kind, x, y, .. } => {
                assert_eq!(kind, "move");
                assert!((x - 0.3).abs() < 1e-3 && (y - 0.6).abs() < 1e-3);
            }
            other => panic!("unexpected event: {other:?}"),
        }
        // Wrong token is counted as rejected and never delivered.
        send_input(&addr, "wrong", "click_left", 0.5, 0.5, "").unwrap();
        send_input(&addr, "lanetok", "click_left", 0.1, 0.2, "").unwrap();
        let ev2 = rx.recv_timeout(Duration::from_secs(2)).expect("second lane event");
        assert!(matches!(ev2, AppEvent::LaneInput { ref kind, .. } if kind == "click_left"));
        let st = lane.stats();
        assert!(st.accepted >= 2 && st.rejected >= 1, "accepted {} rejected {}", st.accepted, st.rejected);
        // Turning the lane off rejects everything, even with the right token.
        lane.set_enabled(false);
        send_input(&addr, "lanetok", "move", 0.5, 0.5, "").unwrap();
        for _ in 0..40 {
            if lane.stats().rejected >= 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(rx.try_recv().is_err());
        assert!(lane.stats().rejected >= 2);
    }

    #[test]
    fn send_test_uses_the_current_lane_token_and_rotating_it_revokes() {
        let (tx_a, _rx_a) = channel();
        let a = UdpLane::start(0, true, "shared-token".into(), tx_a, egui::Context::default()).unwrap();
        let (tx_b, rx_b) = channel();
        let b = UdpLane::start(0, true, "shared-token".into(), tx_b, egui::Context::default()).unwrap();
        let addr_b = format!("127.0.0.1:{}", b.port());
        a.send_test(&addr_b, "move", 0.4, 0.4, "").unwrap();
        let ev = rx_b.recv_timeout(Duration::from_secs(2)).expect("peer lane event");
        assert!(matches!(ev, AppEvent::LaneInput { ref kind, .. } if kind == "move"));
        // Rotating the receiver's token immediately rejects datagrams that still carry the old one.
        b.set_token("rotated-token");
        a.send_test(&addr_b, "move", 0.4, 0.4, "").unwrap();
        a.send_test(&addr_b, "move", 0.4, 0.4, "").unwrap();
        for _ in 0..40 {
            if b.stats().rejected >= 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(rx_b.try_recv().is_err(), "rotated token must not deliver input");
        assert!(b.stats().rejected >= 2);
    }
}
