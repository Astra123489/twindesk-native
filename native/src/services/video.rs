// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// H.264 video for streaming: Cisco OpenH264 encoder/decoder (via the openh264 crate, built from
// bundled source — no system codecs, no runtime install) plus small pure-Rust helpers for
// RGB → I420 conversion, downscaling and Annex-B NAL inspection.
use openh264::decoder::Decoder;
use openh264::encoder::{BitRate, Complexity, Encoder, EncoderConfig, FrameRate, IntraFramePeriod, RateControlMode, UsageType};
use openh264::formats::{YUVBuffer, YUVSource};
use openh264::OpenH264API;

/// Split an Annex-B byte stream into NAL units (start codes stripped, trailing zero bytes trimmed).
pub fn nals(data: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut start: Option<usize> = None;
    while i + 2 < data.len() {
        let sc3 = data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1;
        let sc4 = i + 3 < data.len() && data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 0 && data[i + 3] == 1;
        if sc3 || sc4 {
            if let Some(s) = start {
                let mut e = i;
                while e > s && data[e - 1] == 0 {
                    e -= 1;
                }
                if e > s {
                    out.push(&data[s..e]);
                }
            }
            i += if sc4 { 4 } else { 3 };
            start = Some(i);
        } else {
            i += 1;
        }
    }
    if let Some(s) = start {
        if s < data.len() {
            out.push(&data[s..]);
        }
    }
    out
}

/// True when an Annex-B H.264 byte stream carries an IDR slice (type 5) or an SPS (type 7).
pub fn is_keyframe(annexb: &[u8]) -> bool {
    nals(annexb).iter().any(|n| matches!(n[0] & 0x1f, 5 | 7))
}

/// True when an Annex-B HEVC byte stream carries an IRAP picture (BLA/IDR/CRA, types 16–21) or a VPS/SPS (32/33).
pub fn is_keyframe_hevc(annexb: &[u8]) -> bool {
    nals(annexb).iter().any(|n| matches!((n[0] >> 1) & 0x3f, 16..=21 | 32 | 33))
}

/// Convert packed RGB (3 bytes per pixel, top-down) to planar I420 (Y, then U, then V), BT.601 video range.
/// Both dimensions are rounded down to even numbers; returns an empty vec when the input is too small.
pub fn rgb_to_i420(rgb: &[u8], width: usize, height: usize) -> Vec<u8> {
    let (w, h) = (width & !1, height & !1);
    if w < 2 || h < 2 || rgb.len() < w * h * 3 {
        return Vec::new();
    }
    let y_size = w * h;
    let c_size = (w / 2) * (h / 2);
    let mut out = vec![0u8; y_size + 2 * c_size];
    let (y_plane, chroma) = out.split_at_mut(y_size);
    let (u_plane, v_plane) = chroma.split_at_mut(c_size);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 3;
            let (r, g, b) = (rgb[i] as i32, rgb[i + 1] as i32, rgb[i + 2] as i32);
            y_plane[y * w + x] = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16).clamp(0, 255) as u8;
        }
    }
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let mut rs = 0i32;
            let mut gs = 0i32;
            let mut bs = 0i32;
            for dy in 0..2 {
                for dx in 0..2 {
                    let i = ((y + dy) * w + (x + dx)) * 3;
                    rs += rgb[i] as i32;
                    gs += rgb[i + 1] as i32;
                    bs += rgb[i + 2] as i32;
                }
            }
            let (r, g, b) = (rs / 4, gs / 4, bs / 4);
            let ci = (y / 2) * (w / 2) + x / 2;
            u_plane[ci] = (((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
            v_plane[ci] = (((112 * r - 94 * g - 18 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
        }
    }
    out
}

/// Downscale a packed RGB frame (nearest neighbour) so streaming fits a sane resolution.
pub fn scale_rgb(rgb: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    if sw == dw && sh == dh {
        return rgb.to_vec();
    }
    let mut out = vec![0u8; dw * dh * 3];
    for y in 0..dh {
        let sy = (y * sh / dh).min(sh.saturating_sub(1));
        for x in 0..dw {
            let sx = (x * sw / dw).min(sw.saturating_sub(1));
            let si = (sy * sw + sx) * 3;
            let di = (y * dw + x) * 3;
            if si + 2 < rgb.len() {
                out[di..di + 3].copy_from_slice(&rgb[si..si + 3]);
            }
        }
    }
    out
}

/// Pick an even streaming size that fits within `max_w`×`max_h`, keeping the aspect ratio.
pub fn stream_size(w: usize, h: usize, max_w: usize, max_h: usize) -> (usize, usize) {
    if w == 0 || h == 0 {
        return (0, 0);
    }
    let scale = ((max_w as f32 / w as f32).min(max_h as f32 / h as f32)).min(1.0);
    let nw = ((w as f32 * scale).round() as usize).max(2) & !1;
    let nh = ((h as f32 * scale).round() as usize).max(2) & !1;
    (nw, nh)
}

/// One decoded RGBA frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// OpenH264 encoder: packed RGB in, Annex-B H.264 out (one access unit per frame, zero frame delay).
pub struct H264Encoder {
    enc: Encoder,
    width: usize,
    height: usize,
    fps: u32,
}

impl H264Encoder {
    pub fn new(width: usize, height: usize, fps: u32, bitrate_kbps: u32) -> Result<Self, String> {
        let w = (width.max(2)) & !1;
        let h = (height.max(2)) & !1;
        let fps = fps.clamp(1, 60);
        let config = EncoderConfig::new()
            .bitrate(BitRate::from_bps(bitrate_kbps.clamp(50, 50_000) * 1000))
            .max_frame_rate(FrameRate::from_hz(fps as f32))
            .usage_type(UsageType::ScreenContentRealTime)
            .rate_control_mode(RateControlMode::Bitrate)
            .complexity(Complexity::Low)
            .skip_frames(false)
            .scene_change_detect(false)
            .adaptive_quantization(false)
            .background_detection(false)
            .intra_frame_period(IntraFramePeriod::from_num_frames(fps * 2))
            .num_threads(1);
        let enc = Encoder::with_api_config(OpenH264API::from_source(), config).map_err(|e| format!("OpenH264 encoder: {e}"))?;
        Ok(Self { enc, width: w, height: h, fps })
    }

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }
    pub fn fps(&self) -> u32 { self.fps }

    /// Ask the encoder to make the next frame an IDR keyframe (new viewers can start decoding immediately).
    pub fn force_keyframe(&mut self) {
        self.enc.force_intra_frame();
    }

    /// Encode one packed RGB frame (top-down, 3 bytes per pixel). Returns an Annex-B H.264 access unit
    /// (empty when the encoder skipped the frame).
    pub fn encode_rgb(&mut self, rgb: &[u8]) -> Result<Vec<u8>, String> {
        let i420 = rgb_to_i420(rgb, self.width, self.height);
        if i420.is_empty() {
            return Err("frame size does not match the encoder".into());
        }
        let yuv = YUVBuffer::from_vec(i420, self.width, self.height);
        let bitstream = self.enc.encode(&yuv).map_err(|e| format!("OpenH264 encode: {e}"))?;
        Ok(bitstream.to_vec())
    }
}

/// OpenH264 decoder: Annex-B H.264 in, RGBA frames out.
pub struct H264Decoder {
    dec: Decoder,
    width: usize,
    height: usize,
}

impl H264Decoder {
    pub fn new(width: usize, height: usize, _fps: u32) -> Result<Self, String> {
        let dec = Decoder::new().map_err(|e| format!("OpenH264 decoder: {e}"))?;
        Ok(Self { dec, width: width.max(2) & !1, height: height.max(2) & !1 })
    }

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }

    /// Decode one Annex-B access unit. Returns the decoded RGBA frame when the bitstream produced one.
    pub fn decode(&mut self, data: &[u8]) -> Result<Option<VideoFrame>, String> {
        if data.is_empty() {
            return Ok(None);
        }
        let yuv = self.dec.decode(data).map_err(|e| format!("OpenH264 decode: {e}"))?;
        let Some(yuv) = yuv else { return Ok(None) };
        let (w, h) = yuv.dimensions();
        if w == 0 || h == 0 {
            return Ok(None);
        }
        let mut rgba = vec![0u8; w * h * 4];
        yuv.write_rgba8(&mut rgba);
        self.width = w;
        self.height = h;
        Ok(Some(VideoFrame { width: w, height: h, rgba }))
    }
}

/// True when an OpenH264 encoder and decoder can be created (always true in builds with the bundled source).
pub fn encoder_available() -> bool {
    H264Encoder::new(160, 120, 15, 300).is_ok() && H264Decoder::new(160, 120, 15).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annexb_nals_and_keyframe_detection() {
        let data = [0, 0, 0, 1, 0x67, 0x42, 0x00, 0x1e, 0, 0, 1, 0x68, 0xce, 0, 0, 0, 1, 0x65, 0x88, 0x84, 0x00];
        let n = nals(&data);
        assert_eq!(n.len(), 3);
        assert_eq!(n[0][0] & 0x1f, 7);
        assert_eq!(n[1][0] & 0x1f, 8);
        assert_eq!(n[2][0] & 0x1f, 5);
        assert!(is_keyframe(&data));
        let delta = [0, 0, 0, 1, 0x41, 0x9a, 0x01];
        assert!(!is_keyframe(&delta));
        assert!(!is_keyframe(&[]));
        assert!(nals(&[]).is_empty());
    }

    #[test]
    fn i420_conversion_has_expected_planes() {
        let (w, h) = (8usize, 6usize);
        let mut rgb = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 3;
                rgb[i] = 250; // strong red
                rgb[i + 1] = 0;
                rgb[i + 2] = 0;
            }
        }
        let i420 = rgb_to_i420(&rgb, w, h);
        assert_eq!(i420.len(), w * h * 3 / 2);
        let y_plane = &i420[..w * h];
        let u_plane = &i420[w * h..w * h + (w / 2) * (h / 2)];
        let v_plane = &i420[w * h + (w / 2) * (h / 2)..];
        // Red: Y ≈ 81 (BT.601 video range), U < 128 (low blue), V > 128 (high red).
        assert!((y_plane[0] as i32 - 81).abs() <= 3, "Y = {}", y_plane[0]);
        assert!(u_plane[0] < 120, "U = {}", u_plane[0]);
        assert!(v_plane[0] > 200, "V = {}", v_plane[0]);
        // Odd sizes are rounded down to even and too-small inputs are rejected.
        assert_eq!(rgb_to_i420(&rgb, 7, 5).len(), (6 * 4) * 3 / 2);
        assert!(rgb_to_i420(&[0u8; 3], 4, 4).is_empty());
        // Blue has the opposite chroma signature.
        let mut blue = vec![0u8; w * h * 3];
        for px in blue.chunks_mut(3) {
            px[2] = 250;
        }
        let b = rgb_to_i420(&blue, w, h);
        assert!(b[w * h] > 200, "blue U = {}", b[w * h]);
        assert!(b[w * h + (w / 2) * (h / 2)] < 120);
    }

    #[test]
    fn scaling_and_stream_size_keep_aspect_and_even() {
        assert_eq!(stream_size(1920, 1080, 1280, 720), (1280, 720));
        assert_eq!(stream_size(1920, 1080, 2560, 1440), (1920, 1080));
        assert_eq!(stream_size(800, 600, 1280, 720), (800, 600));
        let (w, h) = stream_size(1366, 768, 1280, 720);
        assert!(w % 2 == 0 && h % 2 == 0 && w <= 1280 && h <= 720);
        assert_eq!(stream_size(0, 10, 1280, 720), (0, 0));
        let src = vec![10u8, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120];
        let scaled = scale_rgb(&src, 2, 2, 1, 1);
        assert_eq!(scaled, vec![10, 20, 30]);
        assert_eq!(scale_rgb(&src, 2, 2, 2, 2), src);
    }

    #[test]
    fn h264_encode_decode_roundtrip_is_low_latency() {
        let (w, h) = (320usize, 240usize);
        let mut enc = H264Encoder::new(w, h, 15, 500).expect("encoder");
        let mut dec = H264Decoder::new(w, h, 15).expect("decoder");
        assert_eq!((enc.width(), enc.height(), enc.fps()), (w, h, 15));
        let mut decoded: Vec<VideoFrame> = Vec::new();
        let mut keyframes = 0usize;
        for f in 0..4usize {
            let mut rgb = vec![0u8; w * h * 3];
            for y in 0..h {
                for x in 0..w {
                    let i = (y * w + x) * 3;
                    rgb[i] = ((x * 255 / w) as u8).wrapping_add((f as u8).wrapping_mul(30));
                    rgb[i + 1] = (y * 255 / h) as u8;
                    rgb[i + 2] = if (x / 32 + y / 32) % 2 == 0 { 220 } else { 30 };
                }
            }
            let au = enc.encode_rgb(&rgb).expect("encode");
            assert!(!au.is_empty(), "frame {f} produced no H.264 output (encoder should have no lookahead)");
            if is_keyframe(&au) {
                keyframes += 1;
            }
            if let Some(frame) = dec.decode(&au).expect("decode") {
                assert_eq!((frame.width, frame.height), (w, h));
                assert_eq!(frame.rgba.len(), w * h * 4);
                // Not a blank frame: the pixels differ and alpha is opaque.
                let first = &frame.rgba[0..4];
                assert!(frame.rgba.chunks(4).any(|p| p != first));
                assert!(frame.rgba.chunks(4).all(|p| p[3] == 255));
                decoded.push(frame);
            }
        }
        assert!(keyframes >= 1, "expected at least one keyframe in the first GOP");
        assert_eq!(decoded.len(), 4, "every frame should decode with zero delay");
        // A forced keyframe makes the next access unit an IDR again.
        enc.force_keyframe();
        let blank = vec![128u8; w * h * 3];
        let au = enc.encode_rgb(&blank).expect("encode keyframe");
        assert!(is_keyframe(&au));
        assert!(encoder_available());
    }

    #[test]
    fn hevc_keyframe_detection_sees_irap_and_parameter_sets() {
        // VPS (type 32) + IDR_W_RADL (19) in Annex-B: keyframe.
        assert!(is_keyframe_hevc(&[0, 0, 0, 1, 0x40, 0x01, 0x0c, 0, 0, 0, 1, 0x26, 0x01, 0xaf]));
        // TRAIL_R slice (type 1): not a keyframe.
        assert!(!is_keyframe_hevc(&[0, 0, 0, 1, 0x02, 0x01, 0xd0, 0x11]));
        assert!(!is_keyframe_hevc(&[]));
    }
}
