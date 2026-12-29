// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// scrcpy server protocol (v2.7, bundled server jar, Apache-2.0): push the server, open an adb
// forward tunnel, read the H.264 video stream (hardware MediaCodec on the phone) into OpenH264,
// and inject touch/key/text/scroll control messages — including real multi-touch (pinch/drag).
use crate::events::AppEvent;
use crate::services::video::{H264Decoder, VideoFrame};
use eframe::egui;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The bundled scrcpy server (v2.7). The client and server versions must match exactly.
pub const SERVER_VERSION: &str = "2.7";
pub const SERVER_JAR: &[u8] = include_bytes!("../../assets/scrcpy-server-v2.7");
pub const REMOTE_JAR: &str = "/data/local/tmp/scrcpy-server-2.7.jar";

/// scrcpy control message types (ControlMessage in the scrcpy server).
pub const MSG_INJECT_KEYCODE: u8 = 0;
pub const MSG_INJECT_TEXT: u8 = 1;
pub const MSG_INJECT_TOUCH_EVENT: u8 = 2;
pub const MSG_INJECT_SCROLL_EVENT: u8 = 3;
pub const MSG_BACK_OR_SCREEN_ON: u8 = 4;

/// Touch actions use Android's MotionEvent values (what the server compares against).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchAction {
    Down = 0,
    Up = 1,
    Move = 2,
}

/// Parsed 12-byte scrcpy frame header (config flag, key flag, 62-bit PTS, payload size).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameHeader {
    pub config: bool,
    pub key: bool,
    pub pts: u64,
    pub size: u32,
}

pub fn parse_frame_header(b: &[u8; 12]) -> FrameHeader {
    let word = u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
    FrameHeader {
        config: (word >> 63) != 0,
        key: (word >> 62) & 1 != 0,
        pts: word & 0x3FFF_FFFF_FFFF_FFFF,
        size: u32::from_be_bytes([b[8], b[9], b[10], b[11]]),
    }
}

/// Video codec metadata: (codec id, width, height).
pub fn parse_video_meta(b: &[u8; 12]) -> (u32, u32, u32) {
    (u32::from_be_bytes([b[0], b[1], b[2], b[3]]), u32::from_be_bytes([b[4], b[5], b[6], b[7]]), u32::from_be_bytes([b[8], b[9], b[10], b[11]]))
}

pub fn codec_name(id: u32) -> &'static str {
    match id {
        0x68323634 => "h264",
        0x68323635 => "h265",
        0x00617631 => "av1",
        _ => "unknown",
    }
}

/// Device name from the 64-byte metadata field (NUL padded UTF-8).
pub fn device_name(bytes: &[u8; 64]) -> String {
    let end = bytes.iter().position(|&c| c == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_string()
}

fn fixed_u16(v: f32) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0).round() as u16
}

fn fixed_i16(v: f32) -> i16 {
    (v.clamp(-1.0, 1.0) * 32767.0).round() as i16
}

/// INJECT_TOUCH_EVENT (32 bytes): action, pointer id (i64), x, y, screen w, h, pressure, action button, buttons.
pub fn touch_message(action: TouchAction, pointer_id: u64, x: i32, y: i32, screen_w: u16, screen_h: u16, pressure: f32) -> Vec<u8> {
    let mut m = Vec::with_capacity(32);
    m.push(MSG_INJECT_TOUCH_EVENT);
    m.push(action as u8);
    m.extend_from_slice(&pointer_id.to_be_bytes());
    m.extend_from_slice(&x.to_be_bytes());
    m.extend_from_slice(&y.to_be_bytes());
    m.extend_from_slice(&screen_w.to_be_bytes());
    m.extend_from_slice(&screen_h.to_be_bytes());
    m.extend_from_slice(&fixed_u16(pressure).to_be_bytes());
    m.extend_from_slice(&0u32.to_be_bytes()); // action button
    m.extend_from_slice(&0u32.to_be_bytes()); // buttons
    m
}

/// INJECT_SCROLL_EVENT (21 bytes): position, horizontal and vertical scroll (fixed-point i16), buttons.
pub fn scroll_message(x: i32, y: i32, screen_w: u16, screen_h: u16, hscroll: f32, vscroll: f32) -> Vec<u8> {
    let mut m = Vec::with_capacity(21);
    m.push(MSG_INJECT_SCROLL_EVENT);
    m.extend_from_slice(&x.to_be_bytes());
    m.extend_from_slice(&y.to_be_bytes());
    m.extend_from_slice(&screen_w.to_be_bytes());
    m.extend_from_slice(&screen_h.to_be_bytes());
    m.extend_from_slice(&fixed_i16(hscroll).to_be_bytes());
    m.extend_from_slice(&fixed_i16(vscroll).to_be_bytes());
    m.extend_from_slice(&0u32.to_be_bytes());
    m
}

/// INJECT_KEYCODE (14 bytes): action (0 down, 1 up), Android keycode, repeat, metastate.
pub fn keycode_message(action: u8, keycode: u32, repeat: u32, metastate: u32) -> Vec<u8> {
    let mut m = Vec::with_capacity(14);
    m.push(MSG_INJECT_KEYCODE);
    m.push(action);
    m.extend_from_slice(&keycode.to_be_bytes());
    m.extend_from_slice(&repeat.to_be_bytes());
    m.extend_from_slice(&metastate.to_be_bytes());
    m
}

/// INJECT_TEXT: 4-byte length + UTF-8 text, truncated to 300 bytes on a character boundary.
pub fn text_message(text: &str) -> Vec<u8> {
    let mut end = text.len().min(300);
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let bytes = &text.as_bytes()[..end];
    let mut m = Vec::with_capacity(5 + bytes.len());
    m.push(MSG_INJECT_TEXT);
    m.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    m.extend_from_slice(bytes);
    m
}

/// BACK_OR_SCREEN_ON (2 bytes): action (0 down, 1 up).
pub fn back_or_screen_on_message(action: u8) -> Vec<u8> {
    vec![MSG_BACK_OR_SCREEN_ON, action]
}

/// `adb push` arguments for the bundled server jar.
pub fn push_args(serial: &str, local_jar: &str) -> Vec<String> {
    vec!["-s".into(), serial.into(), "push".into(), local_jar.into(), REMOTE_JAR.into()]
}

/// `adb forward` arguments exposing the server's abstract socket on a host port.
pub fn forward_args(serial: &str, port: u16, scid: u32) -> Vec<String> {
    vec!["-s".into(), serial.into(), "forward".into(), format!("tcp:{port}"), format!("localabstract:scrcpy_{scid:08x}")]
}

pub fn remove_forward_args(serial: &str, port: u16) -> Vec<String> {
    vec!["-s".into(), serial.into(), "forward".into(), "--remove".into(), format!("tcp:{port}")]
}

/// `adb shell` arguments that start the scrcpy server in forward-tunnel mode.
pub fn server_shell_args(serial: &str, scid: u32, max_size: u32, bitrate: u32, max_fps: u32) -> Vec<String> {
    vec![
        "-s".into(), serial.into(), "shell".into(),
        format!("CLASSPATH={REMOTE_JAR}"),
        "app_process".into(), "/".into(), "com.genymobile.scrcpy.Server".into(), SERVER_VERSION.into(),
        format!("scid={scid:08x}"),
        "log_level=info".into(),
        "audio=false".into(),
        "video=true".into(),
        "control=true".into(),
        "tunnel_forward=true".into(),
        format!("max_size={max_size}"),
        format!("video_bit_rate={bitrate}"),
        format!("max_fps={max_fps}"),
        "cleanup=false".into(),
        "power_on=true".into(),
    ]
}

fn hidden(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(27183)
}

/// A running scrcpy session: video frames arrive through `AppEvent::ScrcpyFrame`, control messages
/// are sent through the separate control socket.
pub struct ScrcpySession {
    adb: PathBuf,
    serial: String,
    port: u16,
    /// Device screen size in pixels (what touch coordinates are expressed in).
    pub screen: (u16, u16),
    control: Arc<Mutex<Option<TcpStream>>>,
    child: Arc<Mutex<Option<Child>>>,
    stop: Arc<AtomicBool>,
    pub device_name: String,
}

impl ScrcpySession {
    fn send(&self, msg: &[u8]) -> bool {
        let mut guard = self.control.lock().unwrap();
        match guard.as_mut() {
            Some(stream) => stream.write_all(msg).is_ok() && stream.flush().is_ok(),
            None => false,
        }
    }

    /// Send one touch event. `x`/`y` are in device screen pixels; use pointer ids 0, 1, … for fingers.
    pub fn touch(&self, action: TouchAction, pointer_id: u64, x: i32, y: i32, pressure: f32) -> bool {
        let (w, h) = self.screen;
        self.send(&touch_message(action, pointer_id, x.clamp(0, w as i32 - 1), y.clamp(0, h as i32 - 1), w, h, pressure))
    }

    pub fn tap(&self, x: i32, y: i32) -> bool {
        self.touch(TouchAction::Down, 0, x, y, 1.0) && self.touch(TouchAction::Up, 0, x, y, 0.0)
    }

    pub fn scroll(&self, x: i32, y: i32, hscroll: f32, vscroll: f32) -> bool {
        let (w, h) = self.screen;
        self.send(&scroll_message(x, y, w, h, hscroll, vscroll))
    }

    pub fn keycode(&self, action: u8, keycode: u32) -> bool {
        self.send(&keycode_message(action, keycode, 0, 0))
    }

    /// Press and release an Android keycode.
    pub fn press_key(&self, keycode: u32) -> bool {
        self.keycode(0, keycode) && self.keycode(1, keycode)
    }

    pub fn text(&self, text: &str) -> bool {
        self.send(&text_message(text))
    }

    pub fn back_or_screen_on(&self, action: u8) -> bool {
        self.send(&back_or_screen_on_message(action))
    }

    pub fn is_running(&self) -> bool {
        !self.stop.load(Ordering::Relaxed)
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(mut c) = self.child.lock().unwrap().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let mut guard = self.control.lock().unwrap();
        *guard = None;
        let mut cmd = Command::new(&self.adb);
        cmd.args(remove_forward_args(&self.serial, self.port));
        hidden(&mut cmd);
        let _ = cmd.output();
    }
}

impl Drop for ScrcpySession {
    fn drop(&mut self) {
        self.stop();
    }
}

fn read_exact_timeout(stream: &mut TcpStream, buf: &mut [u8]) -> Result<(), String> {
    stream.read_exact(buf).map_err(|e| format!("scrcpy stream ended: {e}"))
}

/// Start a scrcpy session: push the bundled server, forward a host port, launch the server, read
/// the device name + video metadata, then stream frames in a worker thread.
pub fn start(adb: PathBuf, serial: String, device_screen: (u32, u32), max_size: u32, bitrate: u32, max_fps: u32, tx: Sender<AppEvent>, ctx: egui::Context) -> Result<ScrcpySession, String> {
    let scid = (crate::model::now_ms() as u32) & 0x7fff_ffff;
    let port = free_port();
    // 1. Write the bundled server jar to a temp file and push it to the phone.
    let local = std::env::temp_dir().join(format!("tdn-scrcpy-server-{SERVER_VERSION}.jar"));
    if std::fs::metadata(&local).map(|m| m.len() as usize != SERVER_JAR.len()).unwrap_or(true) {
        std::fs::write(&local, SERVER_JAR).map_err(|e| format!("Could not write the scrcpy server jar: {e}"))?;
    }
    let mut cmd = Command::new(&adb);
    cmd.args(push_args(&serial, &local.to_string_lossy()));
    hidden(&mut cmd);
    let out = cmd.output().map_err(|e| format!("adb push failed: {e}"))?;
    if !out.status.success() {
        return Err(format!("adb push failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    // 2. Forward a host port to the server's abstract socket.
    let mut cmd = Command::new(&adb);
    cmd.args(forward_args(&serial, port, scid));
    hidden(&mut cmd);
    let out = cmd.output().map_err(|e| format!("adb forward failed: {e}"))?;
    if !out.status.success() {
        return Err(format!("adb forward failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    // 3. Launch the server on the phone.
    let mut cmd = Command::new(&adb);
    cmd.args(server_shell_args(&serial, scid, max_size, bitrate, max_fps)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    hidden(&mut cmd);
    let child = cmd.spawn().map_err(|e| format!("scrcpy server could not start: {e}"))?;
    // 4. Connect the video socket (forward tunnel sends a dummy byte, then the device name, then metadata).
    let mut video = None;
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if let Ok(s) = TcpStream::connect(("127.0.0.1", port)) {
            video = Some(s);
            break;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    let Some(mut video) = video else {
        let mut cmd = Command::new(&adb);
        cmd.args(remove_forward_args(&serial, port));
        hidden(&mut cmd);
        let _ = cmd.output();
        return Err("Could not connect to the scrcpy server (is the phone unlocked and USB debugging allowed?)".into());
    };
    let _ = video.set_nodelay(true);
    let _ = video.set_read_timeout(Some(Duration::from_secs(10)));
    let mut dummy = [0u8; 1];
    read_exact_timeout(&mut video, &mut dummy)?;
    let mut name_buf = [0u8; 64];
    read_exact_timeout(&mut video, &mut name_buf)?;
    let device_name = device_name(&name_buf);
    let mut meta = [0u8; 12];
    read_exact_timeout(&mut video, &mut meta)?;
    let (codec, vw, vh) = parse_video_meta(&meta);
    if codec != 0x68323634 {
        let _ = Command::new(&adb).args(remove_forward_args(&serial, port)).output();
        return Err(format!("scrcpy sent the {} codec ({}×{}); only H.264 is decoded right now", codec_name(codec), vw, vh));
    }
    // 5. Connect the control socket (second connection, no metadata on it).
    let control = match TcpStream::connect(("127.0.0.1", port)) {
        Ok(s) => {
            let _ = s.set_nodelay(true);
            Some(s)
        }
        Err(e) => {
            let _ = Command::new(&adb).args(remove_forward_args(&serial, port)).output();
            return Err(format!("scrcpy control socket failed: {e}"));
        }
    };
    let stop = Arc::new(AtomicBool::new(false));
    let child = Arc::new(Mutex::new(Some(child)));
    let control = Arc::new(Mutex::new(control));
    // 6. Reader thread: 12-byte frame headers + payloads → OpenH264 decoder → UI frames.
    {
        let stop2 = stop.clone();
        let child2 = child.clone();
        let adb2 = adb.clone();
        let serial2 = serial.clone();
        let tx2 = tx.clone();
        let ctx2 = ctx.clone();
        let _ = std::thread::Builder::new().name("td-scrcpy-video".into()).spawn(move || {
            let _ = video.set_read_timeout(None);
            let mut decoder: Option<H264Decoder> = None;
            let mut config: Vec<u8> = Vec::new();
            let mut error: Option<String> = None;
            loop {
                if stop2.load(Ordering::Relaxed) {
                    break;
                }
                let mut hdr = [0u8; 12];
                if let Err(e) = video.read_exact(&mut hdr) {
                    if !stop2.load(Ordering::Relaxed) && e.kind() != std::io::ErrorKind::UnexpectedEof {
                        error = Some(format!("scrcpy video ended: {e}"));
                    }
                    break;
                }
                let fh = parse_frame_header(&hdr);
                let size = fh.size as usize;
                if size == 0 || size > 8 * 1024 * 1024 {
                    error = Some(format!("scrcpy sent an unexpected frame size ({size} bytes)"));
                    break;
                }
                let mut payload = vec![0u8; size];
                if let Err(e) = video.read_exact(&mut payload) {
                    if !stop2.load(Ordering::Relaxed) {
                        error = Some(format!("scrcpy video ended: {e}"));
                    }
                    break;
                }
                if fh.config {
                    config.extend_from_slice(&payload);
                    if config.len() > 64 * 1024 {
                        config.drain(..config.len() - 64 * 1024);
                    }
                    continue;
                }
                if decoder.is_none() {
                    decoder = H264Decoder::new(vw as usize, vh as usize, max_fps).ok();
                }
                // SPS/PPS travel in separate config packets: prepend the latest config to every keyframe.
                let packet: Vec<u8> = if fh.key && !config.is_empty() {
                    let mut p = config.clone();
                    p.extend_from_slice(&payload);
                    p
                } else {
                    payload
                };
                if let Some(dec) = decoder.as_mut() {
                    if let Ok(Some(VideoFrame { width, height, rgba })) = dec.decode(&packet) {
                        let _ = tx2.send(AppEvent::ScrcpyFrame { width, height, rgba });
                        ctx2.request_repaint();
                    }
                }
            }
            if let Some(mut c) = child2.lock().unwrap().take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            let mut cmd = Command::new(&adb2);
            cmd.args(remove_forward_args(&serial2, port));
            hidden(&mut cmd);
            let _ = cmd.output();
            let _ = tx2.send(AppEvent::ScrcpyEnded { error });
            ctx2.request_repaint();
        });
    }
    Ok(ScrcpySession {
        adb,
        serial,
        port,
        screen: (device_screen.0.clamp(1, u16::MAX as u32) as u16, device_screen.1.clamp(1, u16::MAX as u32) as u16),
        control,
        child,
        stop,
        device_name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_header_and_metadata_parse() {
        // Config packet, pts 0, size 42.
        let h = [0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 42];
        let fh = parse_frame_header(&h);
        assert!(fh.config && !fh.key);
        assert_eq!((fh.pts, fh.size), (0, 42));
        // Keyframe, pts 0x123456789, size 1000.
        let mut h2 = [0u8; 12];
        let word: u64 = (1u64 << 62) | 0x1_2345_6789;
        h2[..8].copy_from_slice(&word.to_be_bytes());
        h2[8..].copy_from_slice(&1000u32.to_be_bytes());
        let fh2 = parse_frame_header(&h2);
        assert!(!fh2.config && fh2.key);
        assert_eq!((fh2.pts, fh2.size), (0x1_2345_6789, 1000));
        // Both flags, max 62-bit pts.
        let word3: u64 = (1u64 << 63) | (1u64 << 62) | 0x3FFF_FFFF_FFFF_FFFF;
        let mut h3 = [0u8; 12];
        h3[..8].copy_from_slice(&word3.to_be_bytes());
        let fh3 = parse_frame_header(&h3);
        assert!(fh3.config && fh3.key);
        assert_eq!(fh3.pts, 0x3FFF_FFFF_FFFF_FFFF);

        let mut meta = [0u8; 12];
        meta[..4].copy_from_slice(b"h264");
        meta[4..8].copy_from_slice(&1080u32.to_be_bytes());
        meta[8..].copy_from_slice(&2400u32.to_be_bytes());
        let (codec, w, hh) = parse_video_meta(&meta);
        assert_eq!(codec_name(codec), "h264");
        assert_eq!((w, hh), (1080, 2400));
        assert_eq!(codec_name(0x68323635), "h265");
        assert_eq!(codec_name(0x00617631), "av1");
        assert_eq!(codec_name(0), "unknown");

        let mut nb = [0u8; 64];
        nb[..9].copy_from_slice(b"Pixel 7a ");
        assert_eq!(device_name(&nb), "Pixel 7a");
        assert_eq!(device_name(&[0u8; 64]), "");
    }

    #[test]
    fn control_messages_match_scrcpy_layout() {
        let t = touch_message(TouchAction::Down, 2, 300, 400, 1080, 2400, 1.0);
        assert_eq!(t.len(), 32);
        assert_eq!(t[0], 2);
        assert_eq!(t[1], 0);
        assert_eq!(&t[2..10], &2u64.to_be_bytes());
        assert_eq!(&t[10..14], &300i32.to_be_bytes());
        assert_eq!(&t[14..18], &400i32.to_be_bytes());
        assert_eq!(&t[18..20], &1080u16.to_be_bytes());
        assert_eq!(&t[20..22], &2400u16.to_be_bytes());
        assert_eq!(&t[22..24], &65535u16.to_be_bytes());
        assert_eq!(&t[24..32], &[0u8; 8]);
        let up = touch_message(TouchAction::Up, 1, 0, 0, 1080, 2400, 0.0);
        assert_eq!(up[1], 1);
        assert_eq!(&up[22..24], &0u16.to_be_bytes());
        assert_eq!(touch_message(TouchAction::Move, 1, 1, 2, 10, 20, 0.5)[1], 2);

        let s = scroll_message(10, 20, 1080, 2400, 0.0, -1.0);
        assert_eq!(s.len(), 21);
        assert_eq!(s[0], 3);
        assert_eq!(&s[1..5], &10i32.to_be_bytes());
        assert_eq!(&s[5..9], &20i32.to_be_bytes());
        assert_eq!(&s[9..11], &1080u16.to_be_bytes());
        assert_eq!(&s[11..13], &2400u16.to_be_bytes());
        assert_eq!(&s[13..15], &0i16.to_be_bytes());
        assert_eq!(&s[15..17], &(-32767i16).to_be_bytes());
        assert_eq!(&s[17..21], &0u32.to_be_bytes());

        let k = keycode_message(0, 4, 0, 0);
        assert_eq!(k.len(), 14);
        assert_eq!(&k[..2], &[0, 0]);
        assert_eq!(&k[2..6], &4u32.to_be_bytes());

        let tx = text_message("héllo");
        assert_eq!(tx[0], 1);
        assert_eq!(&tx[1..5], &6u32.to_be_bytes());
        assert_eq!(&tx[5..], "héllo".as_bytes());
        // Truncation stays on a UTF-8 boundary (300 bytes max).
        let long = "é".repeat(400);
        let txl = text_message(&long);
        let len = u32::from_be_bytes([txl[1], txl[2], txl[3], txl[4]]) as usize;
        assert!(len <= 300 && len % 2 == 0);
        assert_eq!(&txl[5..], &long.as_bytes()[..len]);

        assert_eq!(back_or_screen_on_message(0), vec![4, 0]);
    }

    #[test]
    fn adb_commands_for_server_are_exact() {
        assert_eq!(push_args("emu-1", "C:/tmp/s.jar"), vec!["-s", "emu-1", "push", "C:/tmp/s.jar", "/data/local/tmp/scrcpy-server-2.7.jar"]);
        assert_eq!(forward_args("emu-1", 27183, 0x00abcdef), vec!["-s", "emu-1", "forward", "tcp:27183", "localabstract:scrcpy_00abcdef"]);
        assert_eq!(remove_forward_args("emu-1", 27183), vec!["-s", "emu-1", "forward", "--remove", "tcp:27183"]);
        let s = server_shell_args("emu-1", 0x00001234, 800, 4_000_000, 30);
        assert_eq!(&s[..4], &["-s", "emu-1", "shell", "CLASSPATH=/data/local/tmp/scrcpy-server-2.7.jar"]);
        assert_eq!(&s[4..9], &["app_process", "/", "com.genymobile.scrcpy.Server", "2.7", "scid=00001234"]);
        assert!(s.contains(&"tunnel_forward=true".to_string()));
        assert!(s.contains(&"audio=false".to_string()));
        assert!(s.contains(&"control=true".to_string()));
        assert!(s.contains(&"max_size=800".to_string()));
        assert!(s.contains(&"video_bit_rate=4000000".to_string()));
        assert!(s.contains(&"max_fps=30".to_string()));
        // The bundled server must match the version string the client announces.
        assert!(!SERVER_JAR.is_empty() && SERVER_JAR.len() > 10_000);
        assert_eq!(SERVER_VERSION, "2.7");
    }
}
