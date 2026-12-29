// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// In-app phone mirroring: stream the phone screen as H.264 over ADB using Android's built-in
// `screenrecord` (no APK or jar to install), split the Annex-B byte stream into access units,
// decode them with OpenH264 and hand RGBA frames to the UI.
use crate::events::AppEvent;
use crate::services::video::{H264Decoder, VideoFrame};
use eframe::egui;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

/// Parse `adb shell wm size` output ("Physical size: 1080x2400", optional "Override size: …").
/// The override wins when present; lines without a WxH pair are ignored.
pub fn parse_wm_size(text: &str) -> Option<(u32, u32)> {
    let mut physical = None;
    let mut over = None;
    for line in text.lines() {
        let low = line.to_ascii_lowercase();
        let Some(val) = line.rsplit(':').next().map(|s| s.trim()) else { continue };
        let Some((w, h)) = val.split_once('x') else { continue };
        let (Ok(w), Ok(h)) = (w.trim().parse::<u32>(), h.trim().parse::<u32>()) else { continue };
        if w == 0 || h == 0 {
            continue;
        }
        if low.contains("override") {
            over = Some((w, h));
        } else if low.contains("physical") {
            physical = Some((w, h));
        }
    }
    over.or(physical)
}

/// Streaming size for `screenrecord`: the long side is capped at `max_long` and both sides are
/// floored to multiples of 16 (many devices reject other sizes), never exceeding the screen itself.
pub fn stream_size(w: u32, h: u32, max_long: u32) -> (u32, u32) {
    if w == 0 || h == 0 || max_long == 0 {
        return (0, 0);
    }
    let long = w.max(h);
    let scale = (max_long as f32 / long as f32).min(1.0);
    let align = |v: u32| -> u32 { ((((v as f32 * scale) / 16.0).floor() as u32) * 16).max(16).min(v.max(16)) };
    (align(w), align(h))
}

/// Arguments for `adb -s <serial> exec-out screenrecord --output-format=h264 … -`.
pub fn screenrecord_args(serial: &str, w: u32, h: u32, bitrate: u32) -> Vec<String> {
    vec![
        "-s".into(),
        serial.into(),
        "exec-out".into(),
        "screenrecord".into(),
        "--output-format=h264".into(),
        format!("--size={w}x{h}"),
        format!("--bit-rate={bitrate}"),
        "--time-limit=180".into(),
        "-".into(),
    ]
}

fn find_start_code(buf: &[u8], from: usize) -> Option<usize> {
    let mut i = from;
    while i + 2 < buf.len() {
        if buf[i] == 0 && buf[i + 1] == 0 {
            if buf[i + 2] == 1 {
                return Some(i);
            }
            if i + 3 < buf.len() && buf[i + 2] == 0 && buf[i + 3] == 1 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Splits a raw Annex-B H.264 byte stream (as written by `screenrecord`) into access units:
/// SPS/PPS/SEI NALs stay attached to the slice that follows them, and a new access unit begins
/// when a slice arrives after the previous one (or when a parameter set follows a slice).
#[derive(Default)]
pub struct AuSplitter {
    buf: Vec<u8>,
    cur: Vec<u8>,
    cur_has_vcl: bool,
}

impl AuSplitter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed bytes; returns every complete access unit found so far. The trailing partial NAL stays
    /// buffered, and an access unit is emitted as soon as the next NAL's start code arrives
    /// (one NAL of look-ahead, i.e. no extra frame of delay for single-slice screenrecord frames).
    pub fn push(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        self.buf.extend_from_slice(data);
        let mut out = Vec::new();
        loop {
            let Some(sc) = find_start_code(&self.buf, 0) else {
                // Keep a possible partial start code (up to 3 bytes) for the next chunk.
                if self.buf.len() > 3 {
                    let cut = self.buf.len() - 3;
                    self.buf.drain(..cut);
                }
                break;
            };
            if sc > 0 {
                self.buf.drain(..sc);
            }
            let sc_len = if self.buf.len() >= 4 && self.buf[0] == 0 && self.buf[1] == 0 && self.buf[2] == 0 && self.buf[3] == 1 { 4 } else { 3 };
            if self.buf.len() <= sc_len {
                break; // header byte has not arrived yet
            }
            let t = self.buf[sc_len] & 0x1f;
            let vcl = (1..=5).contains(&t);
            if self.cur_has_vcl && (vcl || matches!(t, 6 | 7 | 8 | 9)) {
                out.push(std::mem::take(&mut self.cur));
                self.cur_has_vcl = false;
            }
            match find_start_code(&self.buf, sc_len) {
                Some(next) => {
                    let nal: Vec<u8> = self.buf.drain(..next).collect();
                    self.cur.extend_from_slice(&nal);
                    if vcl {
                        self.cur_has_vcl = true;
                    }
                }
                None => break, // this NAL is still arriving
            }
        }
        out
    }

    /// Emit whatever is pending (call at end of stream): the open access unit plus any trailing
    /// NAL that was never followed by another start code.
    pub fn flush(&mut self) -> Option<Vec<u8>> {
        if !self.buf.is_empty() {
            let extra = std::mem::take(&mut self.buf);
            if extra.len() > 3 {
                self.cur.extend_from_slice(&extra);
            }
        }
        if self.cur.is_empty() {
            None
        } else {
            self.cur_has_vcl = false;
            Some(std::mem::take(&mut self.cur))
        }
    }
}

/// Handle to a running phone screen stream. Dropping it stops the stream and kills `screenrecord`.
pub struct PhoneStream {
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
}

impl PhoneStream {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(mut c) = self.child.lock().unwrap().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    pub fn is_running(&self) -> bool {
        !self.stop.load(Ordering::Relaxed)
    }
}

impl Drop for PhoneStream {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Start streaming the phone screen: `adb exec-out screenrecord` → Annex-B splitter → OpenH264
/// decoder → `AppEvent::PhoneStreamFrame` for every decoded frame. `screenrecord` ends by itself
/// after 3 minutes, so the worker restarts it until the handle is dropped or `stop()` is called.
pub fn start(adb: PathBuf, serial: String, screen: (u32, u32), bitrate: u32, tx: Sender<AppEvent>, ctx: egui::Context) -> PhoneStream {
    let (w, h) = stream_size(screen.0, screen.1, 800);
    let stop = Arc::new(AtomicBool::new(false));
    let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    let stop2 = stop.clone();
    let child2 = child.clone();
    let _ = std::thread::Builder::new().name("td-phone-stream".into()).spawn(move || {
        let mut decoder: Option<H264Decoder> = None;
        let mut last_error: Option<String> = None;
        while !stop2.load(Ordering::Relaxed) {
            if w < 16 || h < 16 {
                last_error = Some("The phone did not report a usable screen size".into());
                break;
            }
            let args = screenrecord_args(&serial, w, h, bitrate);
            let mut cmd = Command::new(&adb);
            cmd.args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            let Ok(mut c) = cmd.spawn() else {
                last_error = Some("screenrecord could not start (adb missing?)".into());
                break;
            };
            let mut stdout = c.stdout.take();
            *child2.lock().unwrap() = Some(c);
            let mut splitter = AuSplitter::new();
            let mut buf = vec![0u8; 32 * 1024];
            loop {
                if stop2.load(Ordering::Relaxed) {
                    break;
                }
                let Some(out) = stdout.as_mut() else { break };
                let n = match out.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => n,
                };
                for au in splitter.push(&buf[..n]) {
                    if decoder.is_none() {
                        decoder = H264Decoder::new(w as usize, h as usize, 30).ok();
                    }
                    if let Some(dec) = decoder.as_mut() {
                        if let Ok(Some(VideoFrame { width, height, rgba })) = dec.decode(&au) {
                            let _ = tx.send(AppEvent::PhoneStreamFrame { width, height, rgba });
                            ctx.request_repaint();
                        }
                    }
                }
            }
            // Stream ended (3-minute limit, device error or stop): collect stderr for the message.
            let mut err_text = String::new();
            if let Some(mut c) = child2.lock().unwrap().take() {
                if let Some(mut se) = c.stderr.take() {
                    let _ = se.read_to_string(&mut err_text);
                }
                let _ = c.kill();
                let _ = c.wait();
            }
            if stop2.load(Ordering::Relaxed) {
                break;
            }
            let err_low = err_text.to_lowercase();
            if err_low.contains("inaccessible") || err_low.contains("permission") || err_low.contains("not found") || err_low.contains("unable") || err_low.contains("invalid") {
                last_error = Some(err_text.trim().chars().take(300).collect());
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        let _ = tx.send(AppEvent::PhoneStreamEnded { error: last_error });
        ctx.request_repaint();
    });
    PhoneStream { stop, child }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nal(t: u8, payload: &[u8]) -> Vec<u8> {
        let mut v = vec![0, 0, 0, 1, t & 0x1f];
        v.extend_from_slice(payload);
        v
    }

    #[test]
    fn wm_size_prefers_override_and_ignores_noise() {
        assert_eq!(parse_wm_size("Physical size: 1080x2400\r\n"), Some((1080, 2400)));
        assert_eq!(parse_wm_size("Physical size: 1080x2400\nOverride size: 720x1600\n"), Some((720, 1600)));
        assert_eq!(parse_wm_size("WARNING: linker: foo\nPhysical size: 720x1280\n"), Some((720, 1280)));
        assert_eq!(parse_wm_size("garbage\n"), None);
        assert_eq!(parse_wm_size("Physical size: 0x2400\n"), None);
        assert_eq!(parse_wm_size(""), None);
    }

    #[test]
    fn stream_size_is_16_aligned_and_bounded() {
        assert_eq!(stream_size(1080, 2400, 800), (352, 800));
        assert_eq!(stream_size(2400, 1080, 800), (800, 352));
        // Never larger than the phone screen itself.
        let (w, h) = stream_size(720, 1280, 2000);
        assert!(w <= 720 && h <= 1280 && w % 16 == 0 && h % 16 == 0);
        assert_eq!(stream_size(1080, 1080, 800), (800, 800));
        assert_eq!(stream_size(0, 1080, 800), (0, 0));
        assert_eq!(stream_size(100, 100, 0), (0, 0));
    }

    #[test]
    fn screenrecord_arguments_are_exact() {
        let a = screenrecord_args("emulator-5554", 352, 800, 4_000_000);
        assert_eq!(a, vec![
            "-s", "emulator-5554", "exec-out", "screenrecord",
            "--output-format=h264", "--size=352x800", "--bit-rate=4000000", "--time-limit=180", "-",
        ]);
    }

    #[test]
    fn splitter_groups_parameter_sets_with_slices_across_chunks() {
        // SPS + PPS + IDR (frame 0), then two P slices (frames 1 and 2).
        let mut stream = Vec::new();
        stream.extend(nal(7, &[0x42, 0x00, 0x1e])); // SPS
        stream.extend(nal(8, &[0xce, 0x3c, 0x80])); // PPS
        stream.extend(nal(5, &[0x88, 0x84, 0x21, 0xa0])); // IDR slice
        stream.extend(nal(1, &[0x9a, 0x01, 0x02])); // P slice 1
        stream.extend(nal(1, &[0x9a, 0x03, 0x04])); // P slice 2

        let mut sp = AuSplitter::new();
        let mut aus = Vec::new();
        // Feed in awkward 7-byte chunks so start codes and NALs straddle chunk boundaries.
        for chunk in stream.chunks(7) {
            aus.extend(sp.push(chunk));
        }
        // The last slice is still open until another NAL (or flush) closes it.
        assert_eq!(aus.len(), 2, "expected two closed access units");
        assert_eq!(aus[0], [nal(7, &[0x42, 0x00, 0x1e]), nal(8, &[0xce, 0x3c, 0x80]), nal(5, &[0x88, 0x84, 0x21, 0xa0])].concat());
        assert_eq!(aus[1], nal(1, &[0x9a, 0x01, 0x02]));
        let last = sp.flush().expect("pending slice flushed");
        assert_eq!(last, nal(1, &[0x9a, 0x03, 0x04]));
        assert!(sp.flush().is_none());

        // A new SPS after a slice also closes the current access unit (stream restart / new keyframe).
        let mut sp2 = AuSplitter::new();
        let mut s2 = Vec::new();
        s2.extend(nal(7, &[0x42]));
        s2.extend(nal(8, &[0xce]));
        s2.extend(nal(5, &[0x88]));
        s2.extend(nal(7, &[0x42]));
        s2.extend(nal(8, &[0xce]));
        s2.extend(nal(5, &[0x88]));
        let got = sp2.push(&s2);
        assert_eq!(got.len(), 1, "SPS after a slice starts a new access unit");
        assert!(crate::services::video::is_keyframe(&got[0]));
    }

    #[test]
    fn splitter_handles_three_byte_start_codes_and_junk() {
        let mut sp = AuSplitter::new();
        let mut s = vec![1, 2, 3, 0, 0, 1, 0x67, 0x42, 0, 0, 1, 0x68, 0xce, 0, 0, 1, 0x65, 0x88, 0, 0, 1, 0x41, 0x9a];
        let got = sp.push(&s);
        assert_eq!(got.len(), 1);
        assert!(crate::services::video::is_keyframe(&got[0]));
        s.clear();
        assert!(sp.flush().is_some());
    }

    /// Live smoke test of the screenrecord stream against a real device (`cargo test -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn phone_stream_live_device_smoke() {
        let Some(adb) = crate::services::adb::find_adb() else {
            eprintln!("SKIP: adb not found");
            return;
        };
        let devs = crate::services::adb::list_devices(&adb).unwrap_or_default();
        let Some(dev) = devs.into_iter().find(|d| d.state == "device") else {
            eprintln!("SKIP: no device in 'device' state");
            return;
        };
        let size = crate::services::adb::shell(&adb, &dev.serial, "wm size").ok().and_then(|t| parse_wm_size(&t)).unwrap_or((1080, 2400));
        eprintln!("device {} wm size {size:?} -> stream size {:?}", dev.serial, stream_size(size.0, size.1, 800));
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        let t0 = std::time::Instant::now();
        let stream = start(adb, dev.serial.clone(), size, 4_000_000, tx, ctx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let mut frames = 0usize;
        let mut dims = (0usize, 0usize);
        let mut first: Option<std::time::Duration> = None;
        while std::time::Instant::now() < deadline && frames < 4 {
            match rx.recv_timeout(std::time::Duration::from_millis(500)) {
                Ok(crate::events::AppEvent::PhoneStreamFrame { width, height, rgba }) => {
                    if first.is_none() {
                        first = Some(t0.elapsed());
                    }
                    dims = (width, height);
                    assert_eq!(rgba.len(), width * height * 4);
                    frames += 1;
                }
                Ok(crate::events::AppEvent::PhoneStreamEnded { error }) => panic!("stream ended early: {error:?}"),
                _ => {}
            }
        }
        eprintln!("phone stream frames={frames} dims={dims:?} first_frame_at={first:?}");
        stream.stop();
        drop(stream);
        assert!(frames >= 1, "expected at least one frame from screenrecord, got {frames}");
        assert!(dims.0 >= 16 && dims.1 >= 16);
    }
}
