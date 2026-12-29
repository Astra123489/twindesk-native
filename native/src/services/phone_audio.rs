// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Phone audio for the scrcpy stream: Opus packets from the scrcpy audio socket are decoded with
// libopus (audiopus, built from bundled source) and played through this computer's default output
// device with cpal (WASAPI on Windows).
use audiopus::coder::Decoder as OpusDecoder;
use audiopus::packet::Packet;
use audiopus::{Channels, MutSignals, SampleRate};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// Opus always decodes at 48 kHz.
pub const OPUS_RATE: u32 = 48_000;
/// The scrcpy audio stream is stereo.
pub const OPUS_CHANNELS: usize = 2;
/// Maximum samples per channel in one Opus packet (120 ms at 48 kHz).
pub const MAX_OPUS_SAMPLES: usize = 5760;

/// The 4-byte codec id at the start of the scrcpy audio socket ("opus" = 0x6f707573).
pub fn parse_audio_meta(b: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*b)
}

pub fn audio_codec_name(id: u32) -> &'static str {
    match id {
        0x6f70_7573 => "opus",
        0x0061_6163 | 0x6161_6320 => "aac",
        0x0072_6177 | 0x7261_7720 => "raw",
        _ => "unknown",
    }
}

/// Decodes a stream of Opus packets (one per scrcpy audio frame) into interleaved stereo f32 samples.
pub struct OpusStreamDecoder {
    dec: OpusDecoder,
    scratch: Vec<i16>,
}

impl OpusStreamDecoder {
    pub fn new() -> Result<Self, String> {
        let dec = OpusDecoder::new(SampleRate::Hz48000, Channels::Stereo).map_err(|e| format!("Opus decoder: {e}"))?;
        Ok(Self { dec, scratch: vec![0i16; MAX_OPUS_SAMPLES * OPUS_CHANNELS] })
    }

    /// Decode one packet; returns `samples_per_channel` and appends the stereo f32 samples to `out`.
    pub fn decode_into(&mut self, packet: &[u8], out: &mut Vec<f32>) -> Result<usize, String> {
        if packet.is_empty() {
            return Ok(0);
        }
        let pkt = Packet::try_from(packet).map_err(|e| format!("Opus packet rejected: {e}"))?;
        let signals = MutSignals::try_from(self.scratch.as_mut_slice()).map_err(|e| format!("Opus buffer: {e}"))?;
        let n = self.dec.decode(Some(pkt), signals, false).map_err(|e| format!("Opus decode: {e}"))?;
        out.extend(self.scratch[..n * OPUS_CHANNELS].iter().map(|&s| s as f32 / 32768.0));
        Ok(n)
    }
}

/// Convert stereo 48 kHz samples to the device rate (linear interpolation) and channel count.
pub fn adapt_format(stereo: &[f32], in_rate: u32, out_rate: u32, out_channels: usize) -> Vec<f32> {
    let frames = stereo.len() / 2;
    if frames == 0 || out_channels == 0 {
        return Vec::new();
    }
    // First resample the stereo signal if the device does not run at 48 kHz.
    let resampled: Vec<f32>;
    let src: &[f32] = if out_rate == in_rate || out_rate == 0 {
        stereo
    } else {
        let ratio = in_rate as f64 / out_rate as f64;
        let out_frames = ((frames as f64) / ratio).floor() as usize;
        let mut v = vec![0f32; out_frames * 2];
        for i in 0..out_frames {
            let pos = i as f64 * ratio;
            let i0 = (pos.floor() as usize).min(frames - 1);
            let i1 = (i0 + 1).min(frames - 1);
            let t = (pos - pos.floor()) as f32;
            for c in 0..2 {
                v[i * 2 + c] = stereo[i0 * 2 + c] * (1.0 - t) + stereo[i1 * 2 + c] * t;
            }
        }
        resampled = v;
        &resampled
    };
    let n = src.len() / 2;
    let mut out = vec![0f32; n * out_channels];
    for i in 0..n {
        let (l, r) = (src[i * 2], src[i * 2 + 1]);
        if out_channels == 1 {
            out[i] = (l + r) * 0.5;
        } else {
            out[i * out_channels] = l;
            out[i * out_channels + 1] = r;
            // Extra surround channels stay silent.
        }
    }
    out
}

fn fill_output<T: cpal::Sample + cpal::FromSample<f32>>(data: &mut [T], q: &Arc<Mutex<VecDeque<f32>>>) {
    let mut guard = q.lock().unwrap();
    for d in data.iter_mut() {
        *d = T::from_sample(guard.pop_front().unwrap_or(0.0));
    }
}

/// Plays decoded phone audio on this computer's default output device.
pub struct AudioSink {
    queue: Arc<Mutex<VecDeque<f32>>>,
    _stream: cpal::Stream,
    pub name: String,
    pub rate: u32,
    pub channels: usize,
    /// Total f32 samples pushed into the queue (for status and tests).
    pub pushed: Arc<AtomicU32>,
}

impl AudioSink {
    pub fn start() -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or_else(|| "no audio output device".to_string())?;
        let name = device.description().map(|d| d.name().to_string()).unwrap_or_else(|_| "output device".to_string());
        let supported = device.default_output_config().map_err(|e| format!("audio output config: {e}"))?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.config();
        let rate = config.sample_rate;
        let channels = config.channels as usize;
        let queue: Arc<Mutex<VecDeque<f32>>> = Arc::new(Mutex::new(VecDeque::new()));
        let q = queue.clone();
        let err_fn = |e| eprintln!("phone audio stream error: {e}");
        let stream = match format {
            cpal::SampleFormat::F32 => device.build_output_stream(config.clone(), move |data: &mut [f32], _| fill_output(data, &q), err_fn, None),
            cpal::SampleFormat::I16 => device.build_output_stream(config.clone(), move |data: &mut [i16], _| fill_output(data, &q), err_fn, None),
            cpal::SampleFormat::U16 => device.build_output_stream(config.clone(), move |data: &mut [u16], _| fill_output(data, &q), err_fn, None),
            cpal::SampleFormat::I32 => device.build_output_stream(config.clone(), move |data: &mut [i32], _| fill_output(data, &q), err_fn, None),
            other => return Err(format!("unsupported output sample format {other:?}")),
        }
        .map_err(|e| format!("audio output stream: {e}"))?;
        stream.play().map_err(|e| format!("audio output play: {e}"))?;
        Ok(Self { queue, _stream: stream, name, rate, channels, pushed: Arc::new(AtomicU32::new(0)) })
    }

    /// Queue interleaved stereo 48 kHz samples for playback (resampled and mapped to the device).
    pub fn push(&self, stereo_48k: &[f32]) {
        let adapted = adapt_format(stereo_48k, OPUS_RATE, self.rate, self.channels);
        if adapted.is_empty() {
            return;
        }
        let mut q = self.queue.lock().unwrap();
        // Keep latency bounded: never hold more than ~0.6 s of audio.
        let max = (self.rate as usize * self.channels * 6) / 10;
        let overflow = q.len() + adapted.len();
        if overflow > max {
            let drop_n = overflow - max;
            for _ in 0..drop_n.min(q.len()) {
                q.pop_front();
            }
        }
        q.extend(adapted.iter().copied());
        self.pushed.fetch_add(stereo_48k.len() as u32, Ordering::Relaxed);
    }

    /// Current number of queued samples (diagnostics).
    pub fn queued(&self) -> usize {
        self.queue.lock().unwrap().len()
    }
}

/// Reads scrcpy audio frames (12-byte header + Opus payload) from `stream` and plays them.
/// Returns the number of decoded packets. Stops when `stop` is set or the socket closes.
pub fn run_audio_reader(mut stream: std::net::TcpStream, sink: AudioSink, stop: Arc<AtomicBool>, packets: Arc<AtomicU32>, errors: Arc<Mutex<Option<String>>>) {
    use std::io::Read;
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(400)));
    let mut dec = match OpusStreamDecoder::new() {
        Ok(d) => d,
        Err(e) => {
            *errors.lock().unwrap() = Some(e);
            return;
        }
    };
    let mut pcm: Vec<f32> = Vec::with_capacity(MAX_OPUS_SAMPLES * OPUS_CHANNELS);
    let mut hdr = [0u8; 12];
    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        // Read the 12-byte header (tolerating read timeouts so stop is noticed).
        let mut got = 0usize;
        while got < 12 {
            match stream.read(&mut hdr[got..]) {
                Ok(0) => return,
                Ok(n) => got += n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                }
                Err(_) => return,
            }
        }
        let word = u64::from_be_bytes([hdr[0], hdr[1], hdr[2], hdr[3], hdr[4], hdr[5], hdr[6], hdr[7]]);
        // scrcpy 3+ frame header: bit 62 marks a config packet (bit 63 is the session flag).
        let config = (word >> 62) & 1 != 0;
        let size = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
        if size == 0 || size > 64 * 1024 {
            *errors.lock().unwrap() = Some(format!("scrcpy sent an unexpected audio frame size ({size} bytes)"));
            return;
        }
        let mut payload = vec![0u8; size];
        let mut filled = 0usize;
        while filled < size {
            match stream.read(&mut payload[filled..]) {
                Ok(0) => return,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                }
                Err(_) => return,
            }
        }
        // Config packets (codec extradata) are not needed by the Opus decoder.
        if config {
            continue;
        }
        pcm.clear();
        match dec.decode_into(&payload, &mut pcm) {
            Ok(n) if n > 0 => {
                sink.push(&pcm);
                packets.fetch_add(1, Ordering::Relaxed);
            }
            Ok(_) => {}
            Err(e) => {
                *errors.lock().unwrap() = Some(e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_codec_ids_and_names() {
        let id = parse_audio_meta(b"opus");
        assert_eq!(id, 0x6f70_7573);
        assert_eq!(audio_codec_name(id), "opus");
        assert_eq!(audio_codec_name(0x0061_6163), "aac");
        assert_eq!(audio_codec_name(0x6161_6320), "aac");
        assert_eq!(audio_codec_name(0x7261_7720), "raw");
        assert_eq!(audio_codec_name(0), "unknown");
    }

    #[test]
    fn adapt_format_resamples_and_maps_channels() {
        // 48 kHz stereo, device 48 kHz stereo: unchanged.
        let s = vec![0.1f32, -0.1, 0.2, -0.2];
        assert_eq!(adapt_format(&s, 48_000, 48_000, 2), s);
        // Stereo -> mono averages the channels.
        assert_eq!(adapt_format(&[1.0, 0.0], 48_000, 48_000, 1), vec![0.5]);
        // 4 channels: L/R go to the first two, the rest stay silent.
        assert_eq!(adapt_format(&[0.5, -0.5], 48_000, 48_000, 4), vec![0.5, -0.5, 0.0, 0.0]);
        // 48 kHz -> 24 kHz halves the frame count, keeping both channels.
        let out = adapt_format(&[0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0], 48_000, 24_000, 2);
        assert_eq!(out.len(), 4); // 4 input frames -> 2 output frames * 2 channels
        assert!((out[0] - 0.0).abs() < 1e-6);
        assert!((out[1] - 0.0).abs() < 1e-6);
        assert!((out[2] - 1.0).abs() < 1e-6);
        assert!((out[3] - 1.0).abs() < 1e-6);
        // Empty input.
        assert!(adapt_format(&[], 48_000, 48_000, 2).is_empty());
    }

    #[test]
    fn opus_encode_decode_roundtrip() {
        use audiopus::coder::Encoder;
        use audiopus::Application;
        let mut enc = Encoder::new(SampleRate::Hz48000, Channels::Stereo, Application::Voip).expect("opus encoder");
        let mut dec = OpusStreamDecoder::new().expect("opus decoder");
        // One 20 ms frame (960 samples per channel) of a 440 Hz stereo tone.
        let mut pcm = vec![0i16; 960 * 2];
        for i in 0..960 {
            let v = ((i as f32 * 2.0 * std::f32::consts::PI * 440.0 / 48_000.0).sin() * 8000.0) as i16;
            pcm[i * 2] = v;
            pcm[i * 2 + 1] = v;
        }
        let mut buf = vec![0u8; 4000];
        let n = enc.encode(&pcm, &mut buf).expect("encode");
        let packet = &buf[..n];
        let mut out = Vec::new();
        let samples = dec.decode_into(packet, &mut out).expect("decode");
        assert_eq!(samples, 960, "a 20 ms Opus frame decodes to 960 samples per channel");
        assert_eq!(out.len(), 960 * 2);
        // The decoded tone is not silence.
        let peak = out.iter().fold(0f32, |m, &v| m.max(v.abs()));
        assert!(peak > 0.05, "decoded peak {peak} too low");
        // Empty packets are ignored.
        assert_eq!(dec.decode_into(&[], &mut out).unwrap(), 0);
    }
}
