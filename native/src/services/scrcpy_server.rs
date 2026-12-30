// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// scrcpy server protocol (v5.2, bundled server jar, Apache-2.0): push the server, open an adb
// forward tunnel, read the hardware-encoded H.264/H.265 video stream (screen, camera or a new
// virtual display) into OpenH264 / rusty_h265, and inject touch/key/text/scroll control messages
// — including real multi-touch (pinch/drag).
use crate::events::AppEvent;
use crate::services::h265::H265Decoder;
use crate::services::video::{H264Decoder, VideoFrame};
use eframe::egui;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The bundled scrcpy server (v5.2). The client and server versions must match exactly.
pub const SERVER_VERSION: &str = "5.2";
pub const SERVER_JAR: &[u8] = include_bytes!("../../assets/scrcpy-server-v5.2");
pub const REMOTE_JAR: &str = "/data/local/tmp/scrcpy-server-5.2.jar";

/// Where the phone should take the video from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoSource {
    /// The phone's screen (default).
    Display,
    /// A phone camera (scrcpy `video_source=camera`).
    Camera,
    /// A new virtual display (scrcpy `new_display=WxH/DPI`): a separate desktop on the phone that
    /// apps can be launched into without touching the real screen.
    VirtualDisplay(u32, u32, u32),
}

/// scrcpy control message types (ControlMessage in the scrcpy server).
pub const MSG_INJECT_KEYCODE: u8 = 0;
pub const MSG_INJECT_TEXT: u8 = 1;
pub const MSG_INJECT_TOUCH_EVENT: u8 = 2;
pub const MSG_INJECT_SCROLL_EVENT: u8 = 3;
pub const MSG_BACK_OR_SCREEN_ON: u8 = 4;
/// scrcpy 3+ control message that asks the server to launch an app (on the virtual display when one is mirrored).
pub const MSG_START_APP: u8 = 16;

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
        // scrcpy 3+ (protocol v5.x): bit 63 = session block, bit 62 = config packet, bit 61 = key frame.
        // The PTS occupies the remaining 61 bits.
        config: (word >> 62) & 1 != 0,
        key: (word >> 61) & 1 != 0,
        pts: word & 0x1FFF_FFFF_FFFF_FFFF,
        size: u32::from_be_bytes([b[8], b[9], b[10], b[11]]),
    }
}

/// Video codec metadata of the old (<= 2.x) protocol: (codec id, width, height).
pub fn parse_video_meta(b: &[u8; 12]) -> (u32, u32, u32) {
    (u32::from_be_bytes([b[0], b[1], b[2], b[3]]), u32::from_be_bytes([b[4], b[5], b[6], b[7]]), u32::from_be_bytes([b[8], b[9], b[10], b[11]]))
}

/// High bit of the first word of the 12-byte session metadata sent by scrcpy 3+ before the first frame.
pub const SESSION_META_FLAG: u32 = 0x8000_0000;

/// scrcpy 3+ session metadata: (flags, width, height). The codec id now arrives in its own 4-byte
/// header right after the device name, and this 12-byte block follows before the first frame.
pub fn parse_session_meta(b: &[u8; 12]) -> (u32, u32, u32) {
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

/// START_APP: type byte, 1-byte length, UTF-8 app name (a package name like com.android.settings,
/// or `?Name` / `+package` as scrcpy accepts). Truncated to 255 bytes on a character boundary.
pub fn start_app_message(name: &str) -> Vec<u8> {
    let name = name.trim();
    let mut end = name.len().min(255);
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    let bytes = &name.as_bytes()[..end];
    let mut m = Vec::with_capacity(2 + bytes.len());
    m.push(MSG_START_APP);
    m.push(bytes.len() as u8);
    m.extend_from_slice(bytes);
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
/// `codec` is "h264" or "h265"; `source` selects the screen, a camera or a new virtual display.
pub fn server_shell_args(serial: &str, scid: u32, max_size: u32, bitrate: u32, max_fps: u32, audio: bool, codec: &str, source: VideoSource) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "-s".into(), serial.into(), "shell".into(),
        format!("CLASSPATH={REMOTE_JAR}"),
        "app_process".into(), "/".into(), "com.genymobile.scrcpy.Server".into(), SERVER_VERSION.into(),
        format!("scid={scid:08x}"),
        "log_level=info".into(),
    ];
    if audio {
        args.push("audio=true".into());
        args.push("audio_codec=opus".into());
        args.push("audio_bit_rate=128000".into());
        args.push("audio_source=output".into());
    } else {
        args.push("audio=false".into());
    }
    args.extend([
        "video=true".into(),
        "control=true".into(),
        "tunnel_forward=true".into(),
        format!("max_size={max_size}"),
        format!("video_bit_rate={bitrate}"),
        format!("max_fps={max_fps}"),
        format!("video_codec={}", if codec == "h265" { "h265" } else { "h264" }),
    ]);
    match source {
        VideoSource::Display => {}
        VideoSource::Camera => args.push("video_source=camera".into()),
        VideoSource::VirtualDisplay(w, h, dpi) => args.push(format!("new_display={}x{}/{dpi}", w.max(64), h.max(64))),
    }
    args.extend(["cleanup=false".into(), "power_on=true".into()]);
    args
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
    /// Video codec the phone is sending ("h264" or "h265").
    pub codec: &'static str,
    /// Human-readable audio status ("Opus → Speakers (…) 48000 Hz, 2 ch" or why audio is off).
    pub audio: Option<String>,
    /// Decoded Opus packets so far.
    pub audio_packets: Arc<AtomicU32>,
    /// Last audio reader error, if any.
    pub audio_error: Arc<Mutex<Option<String>>>,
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

    /// Ask the phone to launch an app: on the mirrored virtual display when there is one, otherwise on the screen.
    pub fn start_app(&self, name: &str) -> bool {
        let msg = start_app_message(name);
        if msg.len() <= 2 {
            return false;
        }
        self.send(&msg)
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

/// Either video decoder, so the reader thread can follow whatever codec the phone negotiated.
enum VideoDec {
    H264(H264Decoder),
    H265(H265Decoder),
}

impl VideoDec {
    fn decode(&mut self, data: &[u8]) -> Result<Option<VideoFrame>, String> {
        match self {
            VideoDec::H264(d) => d.decode(data),
            VideoDec::H265(d) => d.decode(data),
        }
    }
}

/// Start a scrcpy session: push the bundled server, forward a host port, launch the server, read
/// the device name + video metadata, then stream frames in a worker thread.
pub fn start(adb: PathBuf, serial: String, device_screen: (u32, u32), max_size: u32, bitrate: u32, max_fps: u32, with_audio: bool, codec: &'static str, source: VideoSource, tx: Sender<AppEvent>, ctx: egui::Context) -> Result<ScrcpySession, String> {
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
    // 3. Launch the server on the phone. stderr is drained by a small thread so the server never
    //    blocks on a full pipe, and its error text can be reported when startup fails.
    let mut cmd = Command::new(&adb);
    cmd.args(server_shell_args(&serial, scid, max_size, bitrate, max_fps, with_audio, codec, source)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    hidden(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| format!("scrcpy server could not start: {e}"))?;
    let stderr_text: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    if let Some(se) = child.stderr.take() {
        let buf = stderr_text.clone();
        let _ = std::thread::Builder::new().name("td-scrcpy-err".into()).spawn(move || {
            use std::io::BufRead;
            let reader = std::io::BufReader::new(se);
            for line in reader.lines().map_while(Result::ok) {
                let mut guard = buf.lock().unwrap();
                if guard.len() < 4000 {
                    guard.push_str(&line);
                    guard.push('\n');
                }
            }
        });
    }
    // Any failure from here on must kill the server process and remove the adb forward.
    let cleanup = |child: &mut Child, adb: &PathBuf, serial: &str, port: u16| {
        let _ = child.kill();
        let _ = child.wait();
        let mut cmd = Command::new(adb);
        cmd.args(remove_forward_args(serial, port));
        hidden(&mut cmd);
        let _ = cmd.output();
    };
    let with_stderr = |base: String, buf: &Arc<Mutex<String>>| -> String {
        let extra = buf.lock().unwrap().trim().to_string();
        if extra.is_empty() {
            base
        } else {
            format!("{base}\n{}", extra.chars().take(600).collect::<String>())
        }
    };
    // 4. Video socket: connect and read the 1-byte dummy. The server writes it as soon as it
    //    accepts the video socket, while the device name only comes after the control socket is
    //    accepted — so the order is: dummy → control socket → device name → codec metadata.
    //    In forward mode adb accepts the TCP connection even while the server is still starting and
    //    closes it at once when the abstract socket is not listening yet, so connect + read is retried.
    let deadline = Instant::now() + Duration::from_secs(12);
    let mut video: Option<TcpStream> = None;
    let mut last_err = String::new();
    while Instant::now() < deadline {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(mut s) => {
                let _ = s.set_nodelay(true);
                let _ = s.set_read_timeout(Some(Duration::from_millis(1500)));
                let mut dummy = [0u8; 1];
                match read_exact_timeout(&mut s, &mut dummy) {
                    Ok(()) => {
                        video = Some(s);
                        break;
                    }
                    Err(e) => last_err = e,
                }
            }
            Err(e) => last_err = format!("connect: {e}"),
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    let Some(mut video) = video else {
        cleanup(&mut child, &adb, &serial, port);
        return Err(with_stderr(format!("scrcpy server did not answer on the video socket: {last_err}"), &stderr_text));
    };
    // 5. Audio socket (optional): the server accepts sockets in the order video → audio → control.
    let audio_socket = if with_audio {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(s) => {
                let _ = s.set_nodelay(true);
                Some(s)
            }
            Err(e) => {
                cleanup(&mut child, &adb, &serial, port);
                return Err(with_stderr(format!("scrcpy audio socket failed: {e}"), &stderr_text));
            }
        }
    } else {
        None
    };
    // 6. Control socket: accepting it unblocks the server, which then sends the device name.
    let control = match TcpStream::connect(("127.0.0.1", port)) {
        Ok(s) => {
            let _ = s.set_nodelay(true);
            // Never let a dead server block the caller (UI thread) on a full socket buffer.
            let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
            s
        }
        Err(e) => {
            cleanup(&mut child, &adb, &serial, port);
            return Err(with_stderr(format!("scrcpy control socket failed: {e}"), &stderr_text));
        }
    };
    let _ = video.set_read_timeout(Some(Duration::from_secs(12)));
    let mut name_buf = [0u8; 64];
    let mut codec_buf = [0u8; 4];
    let mut smeta = [0u8; 12];
    // v5.2 stream order after the 64-byte device name: 4-byte codec id, then a 12-byte session
    // block (flags with the high bit set, width, height) right before the first frame.
    if let Err(e) = read_exact_timeout(&mut video, &mut name_buf).and_then(|_| read_exact_timeout(&mut video, &mut codec_buf)) {
        cleanup(&mut child, &adb, &serial, port);
        return Err(with_stderr(format!("scrcpy did not send its device metadata: {e}"), &stderr_text));
    }
    let device_name = device_name(&name_buf);
    let codec_id = u32::from_be_bytes(codec_buf);
    if codec_id != 0x6832_3634 && codec_id != 0x6832_3635 {
        cleanup(&mut child, &adb, &serial, port);
        return Err(with_stderr(format!("scrcpy sent the {} codec; only H.264 and H.265 are decoded", codec_name(codec_id)), &stderr_text));
    }
    if let Err(e) = read_exact_timeout(&mut video, &mut smeta) {
        cleanup(&mut child, &adb, &serial, port);
        return Err(with_stderr(format!("scrcpy did not send its session size: {e}"), &stderr_text));
    }
    let (sflags, vw, vh) = parse_session_meta(&smeta);
    if sflags & SESSION_META_FLAG == 0 || vw == 0 || vh == 0 || vw > 16_384 || vh > 16_384 {
        cleanup(&mut child, &adb, &serial, port);
        return Err(with_stderr(format!("scrcpy sent an unexpected session header (flags {sflags:#x}, {vw}×{vh})"), &stderr_text));
    }
    let codec = codec_name(codec_id);
    let control = Some(control);
    let _ = video.set_read_timeout(None);
    let stop = Arc::new(AtomicBool::new(false));
    let child = Arc::new(Mutex::new(Some(child)));
    let control = Arc::new(Mutex::new(control));
    // 7. Audio: read the 4-byte codec id, then decode Opus packets into the default output device.
    let audio_packets = Arc::new(AtomicU32::new(0));
    let audio_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let mut audio_status: Option<String> = None;
    let mut audio_socket = audio_socket;
    if let Some(sock) = audio_socket.as_mut() {
        use crate::services::phone_audio;
        let _ = sock.set_read_timeout(Some(Duration::from_secs(8)));
        let mut ameta = [0u8; 4];
        match read_exact_timeout(sock, &mut ameta) {
            Ok(()) => {
                let id = phone_audio::parse_audio_meta(&ameta);
                if id == 0 {
                    audio_status = Some("audio off: the phone did not provide audio for this source".into());
                } else if id == 1 {
                    audio_status = Some("audio off: the phone reported an audio configuration error".into());
                } else if id == 0x6f70_7573 {
                    match phone_audio::AudioSink::start() {
                        Ok(sink) => {
                            audio_status = Some(format!("Opus → {} ({} Hz, {} ch)", sink.name, sink.rate, sink.channels));
                            let stop_a = stop.clone();
                            let packets = audio_packets.clone();
                            let errs = audio_error.clone();
                            let sock_owned = audio_socket.take().unwrap();
                            let _ = std::thread::Builder::new().name("td-scrcpy-audio".into()).spawn(move || {
                                phone_audio::run_audio_reader(sock_owned, sink, stop_a, packets, errs);
                            });
                        }
                        Err(e) => audio_status = Some(format!("audio off: {e}")),
                    }
                } else {
                    audio_status = Some(format!("audio off: scrcpy sent the {} codec (only Opus is decoded)", phone_audio::audio_codec_name(id)));
                }
            }
            Err(e) => audio_status = Some(format!("audio off: {e}")),
        }
    }
    // 6. Reader thread: 12-byte frame headers + payloads → OpenH264 decoder → UI frames.
    {
        let stop2 = stop.clone();
        let child2 = child.clone();
        let adb2 = adb.clone();
        let serial2 = serial.clone();
        let stderr2 = stderr_text.clone();
        let tx2 = tx.clone();
        let ctx2 = ctx.clone();
        let _ = std::thread::Builder::new().name("td-scrcpy-video".into()).spawn(move || {
            let _ = video.set_read_timeout(None);
            let mut decoder: Option<VideoDec> = None;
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
                    decoder = if codec_id == 0x6832_3635 {
                        H265Decoder::new(vw as usize, vh as usize).ok().map(VideoDec::H265)
                    } else {
                        H264Decoder::new(vw as usize, vh as usize, max_fps).ok().map(VideoDec::H264)
                    };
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
            let error = error.map(|mut e| {
                let extra = stderr2.lock().unwrap().trim().to_string();
                if !extra.is_empty() {
                    e = format!("{e} — {}", extra.chars().take(300).collect::<String>());
                }
                e
            });
            let _ = tx2.send(AppEvent::ScrcpyEnded { error });
            ctx2.request_repaint();
        });
    }
    // A virtual display has its own coordinate space (the video size); the real screen keeps the device size.
    let session_screen = match source {
        VideoSource::VirtualDisplay(..) => (vw.clamp(1, u16::MAX as u32) as u16, vh.clamp(1, u16::MAX as u32) as u16),
        _ => (device_screen.0.clamp(1, u16::MAX as u32) as u16, device_screen.1.clamp(1, u16::MAX as u32) as u16),
    };
    Ok(ScrcpySession {
        adb,
        serial,
        port,
        screen: session_screen,
        control,
        child,
        stop,
        device_name,
        codec,
        audio: audio_status,
        audio_packets,
        audio_error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_header_and_metadata_parse() {
        // v5.2 flags: bit 63 = session, bit 62 = config packet, bit 61 = key frame.
        // Config packet, pts 0, size 42.
        let h = [0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 42];
        let fh = parse_frame_header(&h);
        assert!(fh.config && !fh.key);
        assert_eq!((fh.pts, fh.size), (0, 42));
        // A session-block word (bit 63) alone is neither config nor key.
        let hs = [0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7];
        let fhs = parse_frame_header(&hs);
        assert!(!fhs.config && !fhs.key);
        // Keyframe, pts 0x123456789, size 1000.
        let mut h2 = [0u8; 12];
        let word: u64 = (1u64 << 61) | 0x1_2345_6789;
        h2[..8].copy_from_slice(&word.to_be_bytes());
        h2[8..].copy_from_slice(&1000u32.to_be_bytes());
        let fh2 = parse_frame_header(&h2);
        assert!(!fh2.config && fh2.key);
        assert_eq!((fh2.pts, fh2.size), (0x1_2345_6789, 1000));
        // Config + key frame, max 61-bit pts.
        let word3: u64 = (1u64 << 62) | (1u64 << 61) | 0x1FFF_FFFF_FFFF_FFFF;
        let mut h3 = [0u8; 12];
        h3[..8].copy_from_slice(&word3.to_be_bytes());
        let fh3 = parse_frame_header(&h3);
        assert!(fh3.config && fh3.key);
        assert_eq!(fh3.pts, 0x1FFF_FFFF_FFFF_FFFF);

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
        assert_eq!(push_args("emu-1", "C:/tmp/s.jar"), vec!["-s", "emu-1", "push", "C:/tmp/s.jar", "/data/local/tmp/scrcpy-server-5.2.jar"]);
        assert_eq!(forward_args("emu-1", 27183, 0x00abcdef), vec!["-s", "emu-1", "forward", "tcp:27183", "localabstract:scrcpy_00abcdef"]);
        assert_eq!(remove_forward_args("emu-1", 27183), vec!["-s", "emu-1", "forward", "--remove", "tcp:27183"]);
        let s = server_shell_args("emu-1", 0x00001234, 800, 4_000_000, 30, false, "h264", VideoSource::Display);
        let sa = server_shell_args("emu-1", 0x00001234, 800, 4_000_000, 30, true, "h264", VideoSource::Display);
        assert!(sa.contains(&"audio=true".to_string()) && sa.contains(&"audio_codec=opus".to_string()) && sa.contains(&"audio_source=output".to_string()) && sa.contains(&"audio_bit_rate=128000".to_string()));
        assert!(!sa.contains(&"audio=false".to_string()));
        assert_eq!(&s[..4], &["-s", "emu-1", "shell", "CLASSPATH=/data/local/tmp/scrcpy-server-5.2.jar"]);
        assert_eq!(&s[4..9], &["app_process", "/", "com.genymobile.scrcpy.Server", "5.2", "scid=00001234"]);
        assert!(s.contains(&"tunnel_forward=true".to_string()));
        assert!(s.contains(&"audio=false".to_string()));
        assert!(s.contains(&"control=true".to_string()));
        assert!(s.contains(&"max_size=800".to_string()));
        assert!(s.contains(&"video_bit_rate=4000000".to_string()));
        assert!(s.contains(&"max_fps=30".to_string()));
        assert!(s.contains(&"video_codec=h264".to_string()));
        assert!(!s.iter().any(|a| a.starts_with("video_source=") || a.starts_with("new_display=")));
        // H.265, camera and virtual display variants.
        let sh = server_shell_args("emu-1", 0x00001234, 800, 4_000_000, 30, false, "h265", VideoSource::Display);
        assert!(sh.contains(&"video_codec=h265".to_string()));
        let sc = server_shell_args("emu-1", 0x00001234, 800, 4_000_000, 30, false, "h264", VideoSource::Camera);
        assert!(sc.contains(&"video_source=camera".to_string()) && sc.contains(&"video_codec=h264".to_string()));
        let sv = server_shell_args("emu-1", 0x00001234, 800, 4_000_000, 30, false, "h264", VideoSource::VirtualDisplay(1280, 720, 240));
        assert!(sv.contains(&"new_display=1280x720/240".to_string()) && !sv.contains(&"video_source=camera".to_string()));
        // Session metadata: high bit marks the session block; width/height follow.
        let sm = [0x80, 0, 0, 1, 0, 0, 0x02, 0xd0, 0, 0, 0x01, 0x68];
        assert_eq!(parse_session_meta(&sm), (0x8000_0001, 720, 360));
        assert_ne!(parse_session_meta(&sm).0 & SESSION_META_FLAG, 0);
        // The bundled server must match the version string the client announces.
        assert!(!SERVER_JAR.is_empty() && SERVER_JAR.len() > 10_000);
        assert_eq!(SERVER_VERSION, "5.2");
    }

    /// Live smoke test against a real USB-debugging device (run with `cargo test -- --ignored --nocapture`).
    /// Needs a device in `device` state; skipped with a message otherwise.
    #[test]
    #[ignore]
    fn scrcpy_live_device_smoke() {
        let Some(adb) = crate::services::adb::find_adb() else {
            eprintln!("SKIP: adb not found");
            return;
        };
        let devs = crate::services::adb::list_devices(&adb).unwrap_or_default();
        let Some(dev) = devs.into_iter().find(|d| d.state == "device") else {
            eprintln!("SKIP: no device in 'device' state");
            return;
        };
        eprintln!("device: {} {}", dev.serial, dev.model);
        let size = crate::services::adb::shell(&adb, &dev.serial, "wm size").ok().and_then(|t| crate::services::phone_stream::parse_wm_size(&t)).unwrap_or((1080, 2400));
        eprintln!("wm size: {size:?}");
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        let t0 = Instant::now();
        let sess = match start(adb.clone(), dev.serial.clone(), size, 800, 4_000_000, 30, false, "h264", VideoSource::Display, tx, ctx) {
            Ok(s) => s,
            Err(e) => panic!("scrcpy start failed: {e}"),
        };
        eprintln!("session started in {:?}: device_name={:?} screen={:?}", t0.elapsed(), sess.device_name, sess.screen);
        let deadline = Instant::now() + Duration::from_secs(25);
        let mut frames = 0usize;
        let mut dims = (0usize, 0usize);
        let mut first_frame: Option<Duration> = None;
        let mut bytes = 0usize;
        let mut ended: Option<Option<String>> = None;
        while Instant::now() < deadline && frames < 12 {
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(AppEvent::ScrcpyFrame { width, height, rgba }) => {
                    if first_frame.is_none() {
                        first_frame = Some(t0.elapsed());
                    }
                    dims = (width, height);
                    bytes += rgba.len();
                    frames += 1;
                }
                Ok(AppEvent::ScrcpyEnded { error }) => {
                    ended = Some(error);
                    break;
                }
                _ => {}
            }
        }
        eprintln!("frames={frames} dims={dims:?} first_frame_at={first_frame:?} bytes={bytes} ended={ended:?}");
        // Control socket: tap centre, two-finger pinch out, wheel scroll, typed text, then HOME.
        let (w, h) = sess.screen;
        let (cx, cy) = (w as i32 / 2, h as i32 / 2);
        let mut sent = Vec::new();
        sent.push(("tap", sess.tap(cx, cy)));
        sent.push(("down0", sess.touch(TouchAction::Down, 0, cx - 40, cy, 1.0)));
        sent.push(("down1", sess.touch(TouchAction::Down, 1, cx + 40, cy, 1.0)));
        for i in 1..=5 {
            sent.push(("move0", sess.touch(TouchAction::Move, 0, cx - 40 - i * 20, cy, 1.0)));
            sent.push(("move1", sess.touch(TouchAction::Move, 1, cx + 40 + i * 20, cy, 1.0)));
            std::thread::sleep(Duration::from_millis(16));
        }
        sent.push(("up0", sess.touch(TouchAction::Up, 0, cx - 140, cy, 0.0)));
        sent.push(("up1", sess.touch(TouchAction::Up, 1, cx + 140, cy, 0.0)));
        sent.push(("scroll", sess.scroll(cx, cy, 0.0, -1.0)));
        sent.push(("text", sess.text("td")));
        sent.push(("home", sess.press_key(3)));
        std::thread::sleep(Duration::from_millis(900));
        let mut more = 0usize;
        while let Ok(ev) = rx.recv_timeout(Duration::from_millis(400)) {
            if let AppEvent::ScrcpyFrame { .. } = ev {
                more += 1;
            }
        }
        eprintln!("frames after input: {more}; control results: {sent:?}");
        sess.stop();
        drop(sess);
        assert!(ended.is_none(), "scrcpy ended early: {ended:?}");
        assert!(frames >= 3, "expected at least 3 frames from scrcpy, got {frames}");
        assert!(dims.0 >= 64 && dims.1 >= 64, "unexpected frame size {dims:?}");
        assert!(sent.iter().all(|(_, ok)| *ok), "a control message failed: {sent:?}");
        eprintln!("scrcpy live smoke OK");
    }

    /// Live audio smoke test: start a scrcpy session with audio on a real device and wait for
    /// decoded Opus packets (`cargo test -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn scrcpy_audio_live_device_smoke() {
        let Some(adb) = crate::services::adb::find_adb() else {
            eprintln!("SKIP: adb not found");
            return;
        };
        let devs = crate::services::adb::list_devices(&adb).unwrap_or_default();
        let Some(dev) = devs.into_iter().find(|d| d.state == "device") else {
            eprintln!("SKIP: no device in 'device' state");
            return;
        };
        let size = crate::services::adb::shell(&adb, &dev.serial, "wm size").ok().and_then(|t| crate::services::phone_stream::parse_wm_size(&t)).unwrap_or((1080, 2400));
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        let sess = match start(adb.clone(), dev.serial.clone(), size, 800, 4_000_000, 30, true, "h264", VideoSource::Display, tx, ctx) {
            Ok(s) => s,
            Err(e) => panic!("scrcpy audio start failed: {e}"),
        };
        eprintln!("audio status: {:?}", sess.audio);
        // Keep the video channel drained while waiting for audio packets.
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut frames = 0usize;
        while Instant::now() < deadline {
            while let Ok(ev) = rx.try_recv() {
                if let AppEvent::ScrcpyFrame { .. } = ev {
                    frames += 1;
                }
            }
            if sess.audio_packets.load(Ordering::Relaxed) >= 10 {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let packets = sess.audio_packets.load(Ordering::Relaxed);
        let err = sess.audio_error.lock().unwrap().clone();
        let audio_status = sess.audio.clone();
        eprintln!("video frames={frames} audio packets={packets} audio_error={err:?}");
        sess.stop();
        drop(sess);
        assert!(!audio_status.as_deref().unwrap_or("").starts_with("audio off") || err.is_some(), "audio did not start: {audio_status:?}");
        assert!(packets >= 1, "expected decoded Opus packets, got {packets} (error: {err:?})");
    }

    #[test]
    fn start_app_message_matches_scrcpy_layout() {
        // type 16, 1-byte length, UTF-8 name.
        assert_eq!(start_app_message("com.android.settings"), {
            let mut v = vec![16u8, 20];
            v.extend_from_slice(b"com.android.settings");
            v
        });
        assert_eq!(start_app_message("  abc  "), vec![16u8, 3, b'a', b'b', b'c']);
        assert_eq!(start_app_message(""), vec![16u8, 0]);
        // Overlong names are cut on a character boundary to at most 255 bytes.
        let long = "é".repeat(200);
        let m = start_app_message(&long);
        assert_eq!(m[0], 16);
        assert!(m[1] as usize <= 255 && m[1] % 2 == 0 && m.len() == 2 + m[1] as usize);
        assert_eq!(MSG_START_APP, 16);
    }

    fn live_adb_and_device() -> Option<(std::path::PathBuf, crate::services::adb::AdbDevice, (u32, u32))> {
        let adb = crate::services::adb::find_adb()?;
        let dev = crate::services::adb::list_devices(&adb).unwrap_or_default().into_iter().find(|d| d.state == "device")?;
        let size = crate::services::adb::shell(&adb, &dev.serial, "wm size").ok().and_then(|t| crate::services::phone_stream::parse_wm_size(&t)).unwrap_or((1080, 2400));
        Some((adb, dev, size))
    }

    fn collect_frames(rx: &std::sync::mpsc::Receiver<AppEvent>, _t0: Instant, want: usize, secs: u64) -> (usize, (usize, usize), Option<Option<String>>) {
        let deadline = Instant::now() + Duration::from_secs(secs);
        let mut frames = 0usize;
        let mut dims = (0usize, 0usize);
        let mut ended: Option<Option<String>> = None;
        while Instant::now() < deadline && frames < want {
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(AppEvent::ScrcpyFrame { width, height, .. }) => {
                    dims = (width, height);
                    frames += 1;
                }
                Ok(AppEvent::ScrcpyEnded { error }) => {
                    ended = Some(error);
                    break;
                }
                _ => {}
            }
        }
        (frames, dims, ended)
    }

    /// Live: H.265 (HEVC) hardware stream decoded by the pure-Rust rusty_h265 decoder.
    #[test]
    #[ignore]
    fn scrcpy_h265_live_device_smoke() {
        let Some((adb, dev, size)) = live_adb_and_device() else { eprintln!("SKIP: no device in 'device' state"); return; };
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        let t0 = Instant::now();
        let sess = match start(adb.clone(), dev.serial.clone(), size, 800, 4_000_000, 30, false, "h265", VideoSource::Display, tx, ctx) {
            Ok(s) => s,
            Err(e) => panic!("scrcpy h265 start failed: {e}"),
        };
        eprintln!("h265 session started in {:?}: codec={} device={:?} screen={:?}", t0.elapsed(), sess.codec, sess.device_name, sess.screen);
        assert_eq!(sess.codec, "h265");
        let (frames, dims, ended) = collect_frames(&rx, t0, 12, 30);
        eprintln!("h265 frames={frames} dims={dims:?} ended={ended:?}");
        assert!(ended.is_none(), "h265 stream ended early: {ended:?}");
        assert!(frames >= 3, "expected at least 3 H.265 frames, got {frames}");
        assert!(dims.0 >= 64 && dims.1 >= 64, "unexpected H.265 frame size {dims:?}");
        // Control still works on the H.265 stream.
        let (w, h) = sess.screen;
        assert!(sess.tap(w as i32 / 2, h as i32 / 2));
        sess.stop();
        eprintln!("scrcpy h265 live smoke OK");
    }

    /// Live: the phone's camera as the video source (video_source=camera).
    #[test]
    #[ignore]
    fn scrcpy_camera_live_device_smoke() {
        let Some((adb, dev, size)) = live_adb_and_device() else { eprintln!("SKIP: no device in 'device' state"); return; };
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        let t0 = Instant::now();
        let sess = match start(adb.clone(), dev.serial.clone(), size, 800, 4_000_000, 30, false, "h264", VideoSource::Camera, tx, ctx) {
            Ok(s) => s,
            Err(e) => panic!("scrcpy camera start failed: {e}"),
        };
        eprintln!("camera session started in {:?}: codec={} device={:?}", t0.elapsed(), sess.codec, sess.device_name);
        let (frames, dims, ended) = collect_frames(&rx, t0, 8, 30);
        eprintln!("camera frames={frames} dims={dims:?} ended={ended:?}");
        assert!(ended.is_none(), "camera stream ended early: {ended:?}");
        assert!(frames >= 2, "expected at least 2 camera frames, got {frames}");
        assert!(dims.0 >= 64 && dims.1 >= 64, "unexpected camera frame size {dims:?}");
        sess.stop();
        eprintln!("scrcpy camera live smoke OK");
    }

    /// Live: a separate 1280×720 virtual display on the phone (new_display).
    #[test]
    #[ignore]
    fn scrcpy_virtual_display_live_device_smoke() {
        let Some((adb, dev, size)) = live_adb_and_device() else { eprintln!("SKIP: no device in 'device' state"); return; };
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        let t0 = Instant::now();
        let sess = match start(adb.clone(), dev.serial.clone(), size, 800, 4_000_000, 30, false, "h264", VideoSource::VirtualDisplay(1280, 720, 240), tx, ctx) {
            Ok(s) => s,
            Err(e) => panic!("scrcpy virtual display start failed: {e}"),
        };
        eprintln!("vdisplay session started in {:?}: codec={} device={:?} screen={:?}", t0.elapsed(), sess.codec, sess.device_name, sess.screen);
        let (frames, dims, ended) = collect_frames(&rx, t0, 10, 30);
        eprintln!("vdisplay frames={frames} dims={dims:?} ended={ended:?}");
        assert!(ended.is_none(), "virtual display stream ended early: {ended:?}");
        assert!(frames >= 3, "expected at least 3 virtual display frames, got {frames}");
        assert!(dims.0 >= 64 && dims.1 >= 64, "unexpected virtual display frame size {dims:?}");
        // The virtual display has its own coordinate space: touch coordinates are clamped to its size.
        let (w, h) = sess.screen;
        eprintln!("vdisplay touch space: {w}x{h}");
        assert!(sess.tap(w as i32 / 2, h as i32 / 2));
        // Ask the server to launch Settings on the virtual display and check the stream keeps going.
        assert!(sess.start_app("com.android.settings"));
        let (more, dims2, ended2) = collect_frames(&rx, t0, 6, 15);
        eprintln!("vdisplay frames after start_app: {more} dims={dims2:?} ended={ended2:?}");
        assert!(ended2.is_none() && more >= 2, "virtual display stream stopped after start_app: {more} frames, {ended2:?}");
        sess.stop();
        eprintln!("scrcpy virtual display live smoke OK");
    }


    /// Live: start_app on a virtual display really opens the app on that virtual display (dumpsys shows it
    /// resumed on a non-primary display) while the stream keeps producing frames.
    #[test]
    #[ignore]
    fn scrcpy_start_app_on_virtual_display_live_device_smoke() {
        let Some((adb, dev, size)) = live_adb_and_device() else { eprintln!("SKIP: no device in 'device' state"); return; };
        // Put the real screen on the launcher so a resumed Settings activity can only be on the virtual display.
        let _ = crate::services::adb::keyevent(&adb, &dev.serial, 3);
        std::thread::sleep(Duration::from_millis(800));
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        let t0 = Instant::now();
        let sess = match start(adb.clone(), dev.serial.clone(), size, 800, 4_000_000, 30, false, "h264", VideoSource::VirtualDisplay(1280, 720, 240), tx, ctx) {
            Ok(s) => s,
            Err(e) => panic!("scrcpy virtual display start failed: {e}"),
        };
        let (first, dims, ended) = collect_frames(&rx, t0, 6, 15);
        eprintln!("vdisplay first frames: {first} dims={dims:?} ended={ended:?}");
        assert!(first >= 2 && ended.is_none(), "virtual display produced no frames: {first} frames, {ended:?}");
        assert!(sess.start_app("com.android.settings"), "start_app message was not sent");
        std::thread::sleep(Duration::from_secs(3));
        let acts = crate::services::adb::shell(&adb, &dev.serial, "dumpsys activity activities").unwrap_or_default();
        let mut display = String::new();
        let mut displays: Vec<String> = Vec::new();
        let mut found: Option<(String, String)> = None;
        for line in acts.lines() {
            let l = line.trim();
            if l.starts_with("Display #") {
                display = l.to_string();
                displays.push(display.clone());
            }
            if l.contains("ResumedActivity") && l.contains("com.android.settings") && found.is_none() {
                found = Some((display.clone(), l.to_string()));
            }
        }
        eprintln!("displays: {displays:?}");
        eprintln!("settings resumed on: {found:?}");
        let (more, dims2, ended2) = collect_frames(&rx, t0, 6, 15);
        eprintln!("vdisplay frames after start_app: {more} dims={dims2:?} ended={ended2:?}");
        assert!(ended2.is_none() && more >= 2, "virtual display stream stopped after start_app: {more} frames, {ended2:?}");
        let (disp, act) = found.expect("com.android.settings is not resumed on any display after start_app");
        assert!(!disp.starts_with("Display #0"), "Settings was resumed on the primary display, not the virtual display: {disp} | {act}");
        sess.stop();
        eprintln!("scrcpy start_app on virtual display live OK");
    }

}
