// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Sound sharing between computers: capture what this computer is playing with WASAPI loopback,
// encode it as Opus (48 kHz stereo, 20 ms frames) and hand the packets to the caller; on the
// receiving side decode Opus packets and play them on the default output device (cpal).
use audiopus::coder::Encoder as OpusEncoder;
use audiopus::Application;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

pub const OPUS_RATE: u32 = 48_000;
pub const OPUS_CHANNELS: usize = 2;
/// 20 ms at 48 kHz.
pub const FRAME_SAMPLES: usize = 960;
pub const FRAME_INTERLEAVED: usize = FRAME_SAMPLES * OPUS_CHANNELS;
pub const BITRATE_BPS: i32 = 96_000;

/// Convert 20 ms of interleaved stereo float samples (what WASAPI hands out) to i16 PCM.
pub fn f32_to_i16(input: &[f32], out: &mut Vec<i16>) {
    out.clear();
    out.reserve(input.len());
    for &s in input {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round();
        out.push(v as i16);
    }
}

/// One Opus encoder configured for music-ish stereo at 96 kb/s.
pub fn new_encoder() -> Result<OpusEncoder, String> {
    let mut enc = OpusEncoder::new(audiopus::SampleRate::Hz48000, audiopus::Channels::Stereo, Application::Audio).map_err(|e| format!("Opus encoder: {e}"))?;
    let _ = enc.set_bitrate(audiopus::Bitrate::BitsPerSecond(BITRATE_BPS));
    Ok(enc)
}

/// Encode one 20 ms interleaved stereo frame (960 × 2 i16 samples) into an Opus packet.
pub fn encode_frame(enc: &mut OpusEncoder, pcm: &[i16], buf: &mut Vec<u8>) -> Result<usize, String> {
    if pcm.len() < FRAME_INTERLEAVED {
        return Err(format!("need {} samples, got {}", FRAME_INTERLEAVED, pcm.len()));
    }
    if buf.len() < 4000 {
        buf.resize(4000, 0);
    }
    enc.encode(&pcm[..FRAME_INTERLEAVED], buf).map_err(|e| format!("Opus encode: {e}"))
}

/// A running loopback capture thread. Dropping it (or calling `stop`) ends the thread.
pub struct SystemAudio {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl SystemAudio {
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for SystemAudio {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Start capturing the default output device (WASAPI loopback) and call `sink` with every
/// encoded Opus packet. Fails immediately when the loopback client cannot be opened.
pub fn start_capture(sink: impl Fn(Vec<u8>) + Send + 'static) -> Result<SystemAudio, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
    let stop2 = stop.clone();
    let handle = std::thread::Builder::new().name("td-audio-share".into()).spawn(move || {
        let res = capture_loop(stop2, sink, ready_tx);
        if let Err(e) = res {
            eprintln!("td-audio-share: {e}");
        }
    }).map_err(|e| format!("audio capture thread: {e}"))?;
    match ready_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => Ok(SystemAudio { stop, thread: Some(handle) }),
        Ok(Err(e)) => {
            stop.store(true, Ordering::Relaxed);
            let _ = handle.join();
            Err(e)
        }
        Err(_) => Err("audio capture did not start in time".into()),
    }
}

fn capture_loop(stop: Arc<AtomicBool>, sink: impl Fn(Vec<u8>), ready: Sender<Result<(), String>>) -> Result<(), String> {
    use wasapi::*;
    let init = initialize_mta();
    if init.is_err() {
        let _ = ready.send(Err("WASAPI COM initialisation failed".into()));
        return Err("WASAPI COM initialisation failed".into());
    }
    let setup = (|| -> Result<(AudioClient, AudioCaptureClient, Handle, u32), String> {
        let enumerator = DeviceEnumerator::new().map_err(|e| format!("audio devices: {e}"))?;
        let device = enumerator.get_default_device(Direction::Render).map_err(|e| format!("default output device: {e}"))?;
        let mut audio_client = device.get_iaudioclient().map_err(|e| format!("audio client: {e}"))?;
        // 48 kHz stereo float32: shared mode with autoconvert makes WASAPI resample the mix format for us.
        let format = WaveFormat::new(32, 32, SampleType::Float, OPUS_RATE as usize, OPUS_CHANNELS, None);
        let (def_time, min_time) = audio_client.get_device_period().map_err(|e| format!("device period: {e}"))?;
        let period = if min_time > 0 { min_time } else { def_time };
        // A render device initialised for capture is a loopback capture of what is playing.
        audio_client.initialize_client(&format, Direction::Capture, StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: period }, None)
            .map_err(|e| format!("loopback init: {e}"))?;
        let event = audio_client.set_get_eventhandle().map_err(|e| format!("audio event: {e}"))?;
        let capture = audio_client.get_audiocaptureclient().map_err(|e| format!("capture client: {e}"))?;
        audio_client.start_stream().map_err(|e| format!("start capture: {e}"))?;
        let blockalign = format.get_blockalign();
        Ok((audio_client, capture, event, blockalign))
    })();
    let (audio_client, capture, event, blockalign) = match setup {
        Ok(v) => {
            let _ = ready.send(Ok(()));
            v
        }
        Err(e) => {
            let _ = ready.send(Err(e.clone()));
            return Err(e);
        }
    };
    let mut enc = match new_encoder() {
        Ok(e) => e,
        Err(e) => {
            let _ = audio_client.stop_stream();
            return Err(e);
        }
    };
    let frames_per_chunk = blockalign as usize;
    let mut queue: std::collections::VecDeque<u8> = std::collections::VecDeque::with_capacity(FRAME_INTERLEAVED * 4);
    let mut floats: Vec<f32> = Vec::with_capacity(FRAME_INTERLEAVED * 2);
    let mut pcm: Vec<i16> = Vec::with_capacity(FRAME_INTERLEAVED * 2);
    let mut buf: Vec<u8> = vec![0u8; 4000];
    while !stop.load(Ordering::Relaxed) {
        let _ = event.wait_for_event(200);
        let _ = capture.read_from_device_to_deque(&mut queue);
        // Only whole 20 ms frames are encoded; leftovers stay queued for the next round.
        while queue.len() >= FRAME_INTERLEAVED * 4 {
            floats.clear();
            for _ in 0..FRAME_INTERLEAVED {
                let b = [queue.pop_front().unwrap_or(0), queue.pop_front().unwrap_or(0), queue.pop_front().unwrap_or(0), queue.pop_front().unwrap_or(0)];
                floats.push(f32::from_le_bytes(b));
            }
            f32_to_i16(&floats, &mut pcm);
            match encode_frame(&mut enc, &pcm, &mut buf) {
                Ok(n) if n > 0 => sink(buf[..n].to_vec()),
                Ok(_) => {}
                Err(e) => eprintln!("td-audio-share: {e}"),
            }
        }
        // Keep the queue bounded if the device produces far more than we consume.
        if queue.len() > frames_per_chunk * 480 {
            let drop_n = queue.len() - frames_per_chunk * 96;
            for _ in 0..drop_n.min(queue.len()) {
                queue.pop_front();
            }
        }
    }
    let _ = audio_client.stop_stream();
    Ok(())
}

/// Playback side: a thread that decodes incoming Opus packets and plays them on the default output.
pub struct AudioPlayer {
    tx: Sender<Vec<u8>>,
    packets: Arc<std::sync::atomic::AtomicU32>,
    error: Arc<std::sync::Mutex<Option<String>>>,
}

impl AudioPlayer {
    /// Start the playback thread. `gain` is a shared 0..=100 volume percentage (0 = muted), read per packet.
    pub fn start(gain: Arc<std::sync::atomic::AtomicU32>) -> Result<AudioPlayer, String> {
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        let packets = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let error: Arc<std::sync::Mutex<Option<String>>> = Arc::new(std::sync::Mutex::new(None));
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
        let packets2 = packets.clone();
        let error2 = error.clone();
        std::thread::Builder::new().name("td-audio-play".into()).spawn(move || {
            play_loop(rx, packets2, error2, ready_tx, gain);
        }).map_err(|e| format!("audio playback thread: {e}"))?;
        match ready_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(AudioPlayer { tx, packets, error }),
            Ok(Err(e)) => Err(e),
            Err(_) => Err("audio playback did not start in time".into()),
        }
    }

    /// Queue one Opus packet for playback.
    pub fn play(&self, packet: Vec<u8>) {
        let _ = self.tx.send(packet);
    }

    pub fn packets(&self) -> u32 {
        self.packets.load(Ordering::Relaxed)
    }

    pub fn last_error(&self) -> Option<String> {
        self.error.lock().unwrap().clone()
    }
}

fn play_loop(rx: Receiver<Vec<u8>>, packets: Arc<std::sync::atomic::AtomicU32>, error: Arc<std::sync::Mutex<Option<String>>>, ready: Sender<Result<(), String>>, gain: Arc<std::sync::atomic::AtomicU32>) {
    use crate::services::phone_audio::{AudioSink, OpusStreamDecoder};
    let sink = match AudioSink::start() {
        Ok(s) => {
            let _ = ready.send(Ok(()));
            s
        }
        Err(e) => {
            let _ = ready.send(Err(e.clone()));
            *error.lock().unwrap() = Some(e);
            return;
        }
    };
    let mut dec = match OpusStreamDecoder::new() {
        Ok(d) => d,
        Err(e) => {
            *error.lock().unwrap() = Some(e);
            return;
        }
    };
    let mut pcm: Vec<f32> = Vec::with_capacity(FRAME_INTERLEAVED * 2);
    loop {
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(packet) => {
                pcm.clear();
                match dec.decode_into(&packet, &mut pcm) {
                    Ok(n) if n > 0 => {
                        let g = gain.load(Ordering::Relaxed).min(100) as f32 / 100.0;
                        if g <= 0.0 {
                            // Muted: keep the stream alive and counted, just play nothing.
                        } else if (g - 1.0).abs() < 0.001 {
                            sink.push(&pcm);
                        } else {
                            let scaled: Vec<f32> = pcm.iter().map(|s| s * g).collect();
                            sink.push(&scaled);
                        }
                        packets.fetch_add(1, Ordering::Relaxed);
                    }
                    Ok(_) => {}
                    Err(e) => *error.lock().unwrap() = Some(e),
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_to_i16_clamps_and_scales() {
        let mut out = Vec::new();
        f32_to_i16(&[0.0, 1.0, -1.0, 2.5, -2.5, 0.5], &mut out);
        assert_eq!(out, vec![0, 32767, -32767, 32767, -32767, 16384]);
    }

    #[test]
    fn encodes_20ms_stereo_frames_that_decode_back() {
        use crate::services::phone_audio::OpusStreamDecoder;
        let mut enc = new_encoder().expect("encoder");
        let mut pcm = vec![0i16; FRAME_INTERLEAVED];
        for i in 0..FRAME_SAMPLES {
            let v = ((i as f32 * 2.0 * std::f32::consts::PI * 440.0 / 48_000.0).sin() * 9000.0) as i16;
            pcm[i * 2] = v;
            pcm[i * 2 + 1] = v;
        }
        let mut buf = Vec::new();
        let n = encode_frame(&mut enc, &pcm, &mut buf).expect("encode");
        assert!(n > 10 && n < 4000, "unexpected Opus packet size {n}");
        let mut dec = OpusStreamDecoder::new().expect("decoder");
        let mut out = Vec::new();
        let samples = dec.decode_into(&buf[..n], &mut out).expect("decode");
        assert_eq!(samples, FRAME_SAMPLES);
        let peak = out.iter().fold(0f32, |m, &v| m.max(v.abs()));
        assert!(peak > 0.05, "decoded peak {peak} too low");
        // Short input is rejected instead of encoding garbage.
        assert!(encode_frame(&mut enc, &pcm[..100], &mut buf).is_err());
    }

    #[test]
    fn loopback_capture_starts_or_reports_a_clear_error() {
        // On a machine with an output device this starts capturing (silence is fine, no packets
        // are asserted); without one it must fail with a readable message, never panic.
        let got = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let g2 = got.clone();
        match start_capture(move |_pkt| { g2.fetch_add(1, Ordering::Relaxed); }) {
            Ok(mut cap) => {
                std::thread::sleep(Duration::from_millis(600));
                cap.stop();
                eprintln!("loopback capture started; packets in 600 ms: {}", got.load(Ordering::Relaxed));
            }
            Err(e) => {
                eprintln!("loopback capture unavailable: {e}");
                assert!(!e.is_empty());
            }
        }
    }
}
