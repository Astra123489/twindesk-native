// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Hardware H.264 / HEVC encoding through Media Foundation encoder MFTs (NVENC, Quick Sync, AMF…).
// Frames go in as packed RGB, come out as Annex-B access units; the caller falls back to the
// software OpenH264 encoder whenever no hardware MFT can be created.
#![cfg(windows)]
use std::mem::ManuallyDrop;
use std::sync::Once;
use windows::core::{Interface, PWSTR};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_MULTITHREADED};

static MF_INIT: Once = Once::new();
static MF_OK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn ensure_mf() -> Result<(), String> {
    MF_INIT.call_once(|| {
        let ok = unsafe {
            // COM is per thread; a different apartment model on this thread is fine for MFTs.
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, 0).is_ok()
        };
        MF_OK.store(ok, std::sync::atomic::Ordering::Relaxed);
    });
    if MF_OK.load(std::sync::atomic::Ordering::Relaxed) {
        Ok(())
    } else {
        Err("Media Foundation could not be started".into())
    }
}

/// Convert packed RGB (top-down, 3 bytes per pixel) to NV12 (Y plane, then interleaved U/V for each
/// 2×2 block), BT.601 limited range — the same colour matrix as the OpenH264 path.
pub fn rgb_to_nv12(rgb: &[u8], width: usize, height: usize) -> Vec<u8> {
    let w = width & !1;
    let h = height & !1;
    if w < 2 || h < 2 || rgb.len() < width * height * 3 {
        return Vec::new();
    }
    let mut out = vec![0u8; w * h * 3 / 2];
    let (y_plane, uv_plane) = out.split_at_mut(w * h);
    for y in 0..h {
        let row = y * width * 3;
        for x in 0..w {
            let i = row + x * 3;
            let (r, g, b) = (rgb[i] as i32, rgb[i + 1] as i32, rgb[i + 2] as i32);
            y_plane[y * w + x] = ((66 * r + 129 * g + 25 * b + 128) >> 8).saturating_add(16).min(235) as u8;
        }
    }
    for by in (0..h).step_by(2) {
        for bx in (0..w).step_by(2) {
            let (mut r, mut g, mut b) = (0i32, 0i32, 0i32);
            for dy in 0..2 {
                for dx in 0..2 {
                    let i = ((by + dy) * width + bx + dx) * 3;
                    r += rgb[i] as i32;
                    g += rgb[i + 1] as i32;
                    b += rgb[i + 2] as i32;
                }
            }
            r /= 4;
            g /= 4;
            b /= 4;
            let u = ((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128;
            let v = ((112 * r - 94 * g - 18 * b + 128) >> 8) + 128;
            let o = ((by / 2) * (w / 2) + bx / 2) * 2;
            uv_plane[o] = u.clamp(0, 255) as u8;
            uv_plane[o + 1] = v.clamp(0, 255) as u8;
        }
    }
    out
}

/// Normalise encoder output to Annex-B: streams that already use start codes pass through, length
/// prefixed (AVCC / HVCC style) output gets 4-byte lengths rewritten to start codes.
pub fn to_annexb(data: &[u8]) -> Vec<u8> {
    if data.len() >= 4 && data[0] == 0 && data[1] == 0 && (data[2] == 1 || (data[2] == 0 && data[3] == 1)) {
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(data.len() + 16);
    let mut i = 0usize;
    while i + 4 <= data.len() {
        let len = u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]) as usize;
        if len == 0 || i + 4 + len > data.len() {
            // Not a valid length prefix — return the original bytes untouched.
            return data.to_vec();
        }
        out.extend_from_slice(&[0, 0, 0, 1]);
        out.extend_from_slice(&data[i + 4..i + 4 + len]);
        i += 4 + len;
    }
    if i != data.len() {
        return data.to_vec();
    }
    out
}

/// A hardware Media Foundation encoder (H.264 or HEVC).
pub struct HwEncoder {
    mft: IMFTransform,
    width: usize,
    height: usize,
    fps: u32,
    hevc: bool,
    name: String,
    frame: i64,
    provide_samples: bool,
    out_size: usize,
    events: Option<IMFMediaEventGenerator>,
    need_input: bool,
    have_output: bool,
}

fn friendly_name(act: &IMFActivate) -> String {
    unsafe {
        let mut p = PWSTR::null();
        let mut len = 0u32;
        if act.GetAllocatedString(&MFT_FRIENDLY_NAME_Attribute, &mut p, &mut len).is_ok() && !p.is_null() {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
            return s;
        }
    }
    String::new()
}

fn media_type(width: usize, height: usize, fps: u32, subtype: windows::core::GUID) -> Result<IMFMediaType, String> {
    unsafe {
        let mt = MFCreateMediaType().map_err(|e| format!("MFCreateMediaType: {e}"))?;
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
        mt.SetGUID(&MF_MT_SUBTYPE, &subtype).map_err(|e| e.to_string())?;
        mt.SetUINT64(&MF_MT_FRAME_SIZE, ((width as u64) << 32) | height as u64).map_err(|e| e.to_string())?;
        mt.SetUINT64(&MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1).map_err(|e| e.to_string())?;
        mt.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
        mt.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1).map_err(|e| e.to_string())?;
        Ok(mt)
    }
}

fn mft_name(clsid: windows::core::GUID) -> String {
    unsafe {
        let mut p = PWSTR::null();
        if MFTGetInfo(clsid, Some(&mut p), None, None, None, None, None).is_ok() && !p.is_null() {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
            return s;
        }
    }
    String::new()
}

fn try_open(hevc: bool, width: usize, height: usize, fps: u32, bitrate_kbps: u32) -> Result<HwEncoder, String> {
    ensure_mf()?;
    unsafe {
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
        let out_info = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: if hevc { MFVideoFormat_HEVC } else { MFVideoFormat_H264 } };
        // MFTEnumEx finds every hardware encoder (including the HEVC ones), but the objects created
        // through IMFActivate::ActivateObject do not answer QueryInterface for IMFAttributes, which is
        // needed to unlock asynchronous MFTs — so take the CLSID from the activate object and create
        // the MFT with CoCreateInstance instead.
        let mut ptr: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count: u32 = 0;
        MFTEnumEx(MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER, None, Some(&out_info), &mut ptr, &mut count)
            .map_err(|e| format!("MFTEnumEx: {e}"))?;
        let mut clss: Vec<(windows::core::GUID, String)> = Vec::new();
        if !ptr.is_null() {
            for i in 0..count as usize {
                if let Some(act) = (*ptr.add(i)).clone() {
                    if let Ok(clsid) = act.GetGUID(&MFT_TRANSFORM_CLSID_Attribute) {
                        let n = friendly_name(&act);
                        clss.push((clsid, if n.is_empty() { mft_name(clsid) } else { n }));
                    }
                }
            }
            CoTaskMemFree(Some(ptr as *const core::ffi::c_void));
        }
        if clss.is_empty() {
            return Err(format!("no hardware {} encoder MFT on this machine", if hevc { "HEVC" } else { "H.264" }));
        }
        let mut last_err = String::new();
        for (clsid, name) in &clss {
            let name = name.clone();
            let mft: IMFTransform = match CoCreateInstance(clsid, None, CLSCTX_INPROC_SERVER) {
                Ok(m) => m,
                Err(e) => {
                    last_err = format!("{name}: CoCreateInstance failed: {e}");
                    continue;
                }
            };
            // Hardware MFTs are asynchronous on Windows 8+; unlocking them lets this code drive them
            // with the plain synchronous ProcessInput/ProcessOutput calls (the documented pattern).
            match mft.GetAttributes() {
                Ok(attrs) => {
                    let _ = attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
                }
                Err(e) => {
                    last_err = format!("{name}: GetAttributes failed: {e}");
                    continue;
                }
            }
            // Output type (encoded stream). The profile is best-effort: some MFTs reject it.
            let mut out = media_type(width, height, fps, if hevc { MFVideoFormat_HEVC } else { MFVideoFormat_H264 })?;
            let _ = out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate_kbps.clamp(50, 50_000) * 1000);
            let _ = out.SetUINT32(&MF_MT_MPEG2_PROFILE, if hevc { 1u32 } else { 100u32 }); // HEVC Main / H.264 High
            if let Err(e) = mft.SetOutputType(0, &out, 0) {
                let mut out2 = media_type(width, height, fps, if hevc { MFVideoFormat_HEVC } else { MFVideoFormat_H264 })?;
                let _ = out2.SetUINT32(&MF_MT_AVG_BITRATE, bitrate_kbps.clamp(50, 50_000) * 1000);
                if let Err(e2) = mft.SetOutputType(0, &out2, 0) {
                    last_err = format!("{name}: SetOutputType failed: {e} / {e2}");
                    continue;
                }
            }
            // Input type: NV12 at the same size and rate.
            let mut inp = media_type(width, height, fps, MFVideoFormat_NV12)?;
            let _ = inp.SetUINT32(&MF_MT_DEFAULT_STRIDE, width as u32);
            if let Err(e) = mft.SetInputType(0, &inp, 0) {
                last_err = format!("{name}: SetInputType(NV12) failed: {e}");
                continue;
            }
            if let Err(e) = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0) {
                last_err = format!("{name}: BEGIN_STREAMING failed: {e}");
                continue;
            }
            let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
            let info = mft.GetOutputStreamInfo(0).map_err(|e| format!("GetOutputStreamInfo: {e}"))?;
            let provide_samples = (info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32) != 0;
            let out_size = (info.cbSize as usize).max(width * height * 2).max(256 * 1024);
            let events: Option<IMFMediaEventGenerator> = mft.cast().ok();
            return Ok(HwEncoder { mft, width, height, fps, hevc, name: if name.is_empty() { "Hardware encoder".into() } else { name }, frame: 0, provide_samples, out_size, events, need_input: false, have_output: false });
        }
        Err(if last_err.is_empty() { "no hardware encoder could be opened".into() } else { last_err })
    }
}

impl HwEncoder {
    /// Open a hardware encoder for `width`×`height` (rounded down to even numbers), `fps` frames per second.
    pub fn new(width: usize, height: usize, fps: u32, bitrate_kbps: u32, hevc: bool) -> Result<Self, String> {
        let w = (width.max(2)) & !1;
        let h = (height.max(2)) & !1;
        let fps = fps.clamp(1, 60);
        try_open(hevc, w, h, fps, bitrate_kbps)
    }

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }
    pub fn fps(&self) -> u32 { self.fps }
    pub fn is_hevc(&self) -> bool { self.hevc }
    /// Friendly name of the MFT in use (e.g. "NVIDIA H.264 Encoder MFT").
    pub fn name(&self) -> &str { &self.name }

    /// True when a hardware encoder of this codec can be opened (cheap probe: 320×240 test instance).
    pub fn available(hevc: bool) -> bool {
        Self::new(320, 240, 10, 400, hevc).is_ok()
    }

    /// Name of the hardware encoder for this codec, or None when there is none.
    pub fn probe_name(hevc: bool) -> Option<String> {
        Self::new(320, 240, 10, 400, hevc).ok().map(|e| e.name)
    }

    /// Drain the MFT's event queue without blocking (hardware MFTs signal NeedInput / HaveOutput).
    fn poll_events(&mut self) {
        if let Some(gen) = &self.events {
            loop {
                match unsafe { gen.GetEvent(MF_EVENT_FLAG_NO_WAIT) } {
                    Ok(ev) => {
                        let t = unsafe { ev.GetType() }.unwrap_or(0);
                        if t == METransformNeedInput.0 as u32 {
                            self.need_input = true;
                        } else if t == METransformHaveOutput.0 as u32 {
                            self.have_output = true;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
    }

    /// Encode one packed RGB frame. Returns an Annex-B access unit (empty when the encoder needs
    /// more input before it emits a packet).
    pub fn encode_rgb(&mut self, rgb: &[u8]) -> Result<Vec<u8>, String> {
        let nv12 = rgb_to_nv12(rgb, self.width, self.height);
        if nv12.is_empty() {
            return Err("frame size does not match the encoder".into());
        }
        unsafe {
            let buf = MFCreateMemoryBuffer(nv12.len() as u32).map_err(|e| format!("MFCreateMemoryBuffer: {e}"))?;
            let mut p: *mut u8 = std::ptr::null_mut();
            buf.Lock(&mut p, None, None).map_err(|e| format!("buffer lock: {e}"))?;
            std::ptr::copy_nonoverlapping(nv12.as_ptr(), p, nv12.len());
            let _ = buf.SetCurrentLength(nv12.len() as u32);
            buf.Unlock().map_err(|e| format!("buffer unlock: {e}"))?;
            let sample = MFCreateSample().map_err(|e| format!("MFCreateSample: {e}"))?;
            sample.AddBuffer(&buf).map_err(|e| format!("AddBuffer: {e}"))?;
            let dur = 10_000_000i64 / self.fps as i64;
            let _ = sample.SetSampleTime(self.frame * dur);
            let _ = sample.SetSampleDuration(dur);
            self.frame += 1;

            // Hardware MFTs work asynchronously: ProcessInput is only accepted after a NeedInput event.
            let mut sent = self.events.is_none();
            for _ in 0..100 {
                self.poll_events();
                if sent {
                    break;
                }
                if self.need_input {
                    match self.mft.ProcessInput(0, &sample, 0) {
                        Ok(()) => {
                            self.need_input = false;
                            sent = true;
                            break;
                        }
                        Err(e) if e.code() == MF_E_NOTACCEPTING => {}
                        Err(e) => return Err(format!("ProcessInput: {e}")),
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            if !sent {
                return Err("hardware encoder did not accept the frame (no NeedInput event)".into());
            }

            let mut out: Vec<u8> = Vec::new();
            let mut idle_ms = 0u32;
            for _ in 0..400 {
                self.poll_events();
                let ready = self.events.is_none() || self.have_output;
                if ready {
                    self.have_output = false;
                    let mut got_output = false;
                    for _ in 0..8 {
                        let mut db = MFT_OUTPUT_DATA_BUFFER { dwStreamID: 0, pSample: ManuallyDrop::new(None), dwStatus: 0, pEvents: ManuallyDrop::new(None) };
                        if !self.provide_samples {
                            let os = MFCreateSample().map_err(|e| format!("MFCreateSample (out): {e}"))?;
                            let ob = MFCreateMemoryBuffer(self.out_size as u32).map_err(|e| format!("MFCreateMemoryBuffer (out): {e}"))?;
                            os.AddBuffer(&ob).map_err(|e| format!("AddBuffer (out): {e}"))?;
                            db.pSample = ManuallyDrop::new(Some(os));
                        }
                        let mut status = 0u32;
                        let mut arr = [db];
                        match self.mft.ProcessOutput(0, &mut arr, &mut status) {
                            Ok(()) => {
                                let s = ManuallyDrop::take(&mut arr[0].pSample);
                                let _ = ManuallyDrop::take(&mut arr[0].pEvents);
                                if let Some(s) = s {
                                    if let Ok(cb) = s.ConvertToContiguousBuffer() {
                                        let mut p: *mut u8 = std::ptr::null_mut();
                                        let mut cur = 0u32;
                                        if cb.Lock(&mut p, None, Some(&mut cur)).is_ok() {
                                            if !p.is_null() && cur > 0 {
                                                out.extend_from_slice(std::slice::from_raw_parts(p, cur as usize));
                                                got_output = true;
                                            }
                                            let _ = cb.Unlock();
                                        }
                                    }
                                }
                                // Asynchronous MFTs announce each output packet with a HaveOutput event;
                                // calling ProcessOutput again without one is an error, so stop here.
                                if self.events.is_some() {
                                    break;
                                }
                            }
                            Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => {
                                let _ = ManuallyDrop::take(&mut arr[0].pSample);
                                let _ = ManuallyDrop::take(&mut arr[0].pEvents);
                                break;
                            }
                            Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                                let _ = ManuallyDrop::take(&mut arr[0].pSample);
                                let _ = ManuallyDrop::take(&mut arr[0].pEvents);
                                continue;
                            }
                            Err(e) => {
                                let _ = ManuallyDrop::take(&mut arr[0].pSample);
                                let _ = ManuallyDrop::take(&mut arr[0].pEvents);
                                return Err(format!("ProcessOutput: {e}"));
                            }
                        }
                    }
                    if got_output || self.events.is_none() {
                        break;
                    }
                }
                idle_ms += 1;
                if idle_ms > 60 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            Ok(if out.is_empty() { out } else { to_annexb(&out) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nv12_conversion_has_expected_planes_and_colours() {
        // 4×2 red frame: Y = 16 + (66*255+128)>>8 = 82, U = 128 + (-38*255+128)>>8 = 90, V = 128 + (112*255+128)>>8 = 240.
        let rgb = vec![255u8, 0, 0].repeat(8);
        let nv12 = rgb_to_nv12(&rgb, 4, 2);
        assert_eq!(nv12.len(), 4 * 2 * 3 / 2);
        assert!(nv12[..8].iter().all(|&y| y == 82), "Y plane: {:?}", &nv12[..8]);
        assert_eq!(&nv12[8..], &[90, 240, 90, 240]);
        // Black frame: Y 16, U/V 128.
        let black = rgb_to_nv12(&vec![0u8; 4 * 2 * 3], 4, 2);
        assert!(black[..8].iter().all(|&y| y == 16));
        assert!(black[8..].iter().all(|&c| c == 128));
        // Too small / short input gives an empty buffer instead of panicking.
        assert!(rgb_to_nv12(&[0u8; 3], 1, 1).is_empty());
        assert!(rgb_to_nv12(&[0u8; 6], 4, 2).is_empty());
    }

    #[test]
    fn annexb_normalisation_handles_start_codes_and_length_prefixes() {
        let annexb = [0u8, 0, 0, 1, 0x67, 0x42, 0, 0, 0, 1, 0x65, 0x88];
        assert_eq!(to_annexb(&annexb), annexb.to_vec());
        let three = [0u8, 0, 1, 0x65, 0x88];
        assert_eq!(to_annexb(&three), three.to_vec());
        // Two length-prefixed NAL units become start-code prefixed.
        let avcc = [0u8, 0, 0, 2, 0x67, 0x42, 0, 0, 0, 2, 0x65, 0x88];
        assert_eq!(to_annexb(&avcc), vec![0, 0, 0, 1, 0x67, 0x42, 0, 0, 0, 1, 0x65, 0x88]);
        // Garbage is returned untouched.
        let junk = [0u8, 0, 0, 0xFF, 1, 2, 3, 4];
        assert_eq!(to_annexb(&junk), junk.to_vec());
    }

    /// Live pass: hardware H.264 and HEVC encode → decode roundtrip on this machine.
    /// Run with `cargo test -- --ignored --nocapture mf_hardware_encoder_live_pass`.
    #[test]
    #[ignore]
    fn mf_hardware_encoder_live_pass() {
        let (w, h) = (320usize, 240usize);
        let mut rgb = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 3;
                rgb[i] = (x * 255 / w) as u8;
                rgb[i + 1] = (y * 255 / h) as u8;
                rgb[i + 2] = if (x / 16 + y / 16) % 2 == 0 { 200 } else { 40 };
            }
        }
        // H.264
        let mut enc = HwEncoder::new(w, h, 10, 800, false).expect("hardware H.264 encoder");
        println!("H.264 MFT: {} ({}×{})", enc.name(), enc.width(), enc.height());
        let mut dec = crate::services::video::H264Decoder::new(w, h, 10).expect("OpenH264 decoder");
        let mut bytes = 0usize;
        let mut keyframes = 0usize;
        let mut decoded = None;
        for i in 0..15 {
            let mut frame = rgb.clone();
            frame[0] = i as u8; // make every frame different
            let au = enc.encode_rgb(&frame).expect("h264 encode");
            if au.is_empty() {
                continue;
            }
            bytes += au.len();
            if crate::services::video::is_keyframe(&au) {
                keyframes += 1;
            }
            if let Ok(Some(f)) = dec.decode(&au) {
                decoded = Some((f.width, f.height));
            }
            if i == 0 {
                println!("first H.264 AU: {} bytes, head={:02x?}", au.len(), &au[..au.len().min(12)]);
            }
        }
        println!("H.264: {bytes} bytes in 15 frames, keyframes={keyframes}, decoded={decoded:?}");
        assert!(bytes > 0, "hardware H.264 encoder produced no output");
        assert!(keyframes >= 1, "no keyframe in the H.264 stream");
        let (dw, dh) = decoded.expect("OpenH264 did not decode a hardware H.264 frame");
        assert_eq!((dw, dh), (w, h));

        // HEVC
        match HwEncoder::new(w, h, 10, 800, true) {
            Ok(mut enc) => {
                println!("HEVC MFT: {}", enc.name());
                let mut dec = crate::services::h265::H265Decoder::new(w, h).expect("rusty_h265 decoder");
                let mut bytes = 0usize;
                let mut decoded = None;
                for i in 0..15 {
                    let mut frame = rgb.clone();
                    frame[1] = i as u8;
                    let au = enc.encode_rgb(&frame).expect("hevc encode");
                    if au.is_empty() {
                        continue;
                    }
                    bytes += au.len();
                    if let Ok(Some(f)) = dec.decode(&au) {
                        decoded = Some((f.width, f.height));
                    }
                    if i == 0 {
                        println!("first HEVC AU: {} bytes, head={:02x?}", au.len(), &au[..au.len().min(12)]);
                    }
                }
                println!("HEVC: {bytes} bytes in 15 frames, decoded={decoded:?}");
                assert!(bytes > 0, "hardware HEVC encoder produced no output");
                let (dw, dh) = decoded.expect("rusty_h265 did not decode a hardware HEVC frame");
                assert_eq!((dw, dh), (w, h));
            }
            Err(e) => panic!("hardware HEVC encoder unavailable: {e}"),
        }
        println!("hardware encoder live pass OK");
    }
}
