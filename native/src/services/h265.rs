// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// H.265 / HEVC decoding with the pure-Rust rusty_h265 decoder (Apache-2.0, no C/FFI) for
// scrcpy's video_codec=h265 mode: Annex-B access units in, RGBA frames out.
use crate::services::video::VideoFrame;
use rusty_h265::{Decoder, Error as H265Error};

/// Pure-Rust HEVC decoder wrapper. Feed it Annex-B access units (start codes included).
pub struct H265Decoder {
    dec: Decoder,
    width: usize,
    height: usize,
}

impl H265Decoder {
    /// Create a decoder. `width`/`height` are the stream's nominal size (reported by scrcpy); the
    /// real size comes from the SPS and is updated on every decoded picture.
    pub fn new(width: usize, height: usize) -> Result<Self, String> {
        Ok(Self { dec: Decoder::new(), width, height })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Decode one access unit. Returns the newest finished picture, if any.
    pub fn decode(&mut self, data: &[u8]) -> Result<Option<VideoFrame>, String> {
        if data.is_empty() {
            return Ok(None);
        }
        // A single malformed NAL should not kill the stream: keep going with what was pushed.
        match self.dec.push_annexb(data, None) {
            Ok(()) => {}
            Err(H265Error::Again) | Err(H265Error::Eof) => {}
            Err(H265Error::InvalidData(_)) | Err(H265Error::Unsupported(_)) => {
                // Fall through to draining: earlier NALs of the access unit may still have decoded.
            }
            Err(H265Error::Unimplemented(_)) => {}
            Err(_) => {}
        }
        let mut frame: Option<VideoFrame> = None;
        loop {
            match self.dec.next_frame() {
                Ok(f) => {
                    let rgba = frame_to_rgba(&f);
                    self.width = f.width;
                    self.height = f.height;
                    frame = Some(VideoFrame { width: f.width, height: f.height, rgba });
                }
                Err(H265Error::Again) | Err(H265Error::Eof) => break,
                Err(_) => break,
            }
        }
        Ok(frame)
    }
}

/// Convert a decoded HEVC frame (cropped window, 8-bit or higher planes) to RGBA (BT.601 limited range).
pub fn frame_to_rgba(f: &rusty_h265::Frame) -> Vec<u8> {
    let p = &f.picture;
    let (cx, cy, cw, ch) = p.crop;
    let w = cw.min(f.width).min(p.planes[0].width.saturating_sub(cx));
    let h = ch.min(f.height).min(p.planes[0].height.saturating_sub(cy));
    if w == 0 || h == 0 {
        return Vec::new();
    }
    let (sx, sy) = match p.chroma_format_idc {
        0 => (0usize, 0usize),
        1 => (2, 2),
        2 => (2, 1),
        _ => (1, 1),
    };
    let shift_y = p.bit_depth_luma.saturating_sub(8);
    let shift_c = p.bit_depth_chroma.saturating_sub(8);
    let yp = &p.planes[0];
    let cp = &p.planes[1];
    let rp = &p.planes[2];
    let (ccx, ccy) = (cx / sx.max(1), cy / sy.max(1));
    let mut rgba = vec![0u8; w * h * 4];
    for row in 0..h {
        let y_row = (cy + row).min(yp.height.saturating_sub(1)) * yp.stride;
        let c_row = if sx == 0 { 0 } else { (ccy + row / sy).min(cp.height.saturating_sub(1)) * cp.stride };
        for col in 0..w {
            let yv = (yp.data.get(y_row + cx + col).copied().unwrap_or(4096) >> shift_y) as i32;
            let (u, v) = if sx == 0 {
                (128i32, 128i32)
            } else {
                let ci = c_row + ccx + col / sx;
                let u = (cp.data.get(ci).copied().unwrap_or(32768) >> shift_c) as i32;
                let v = (rp.data.get(ci).copied().unwrap_or(32768) >> shift_c) as i32;
                (u, v)
            };
            let c = (yv - 16).max(0);
            let d = u - 128;
            let e = v - 128;
            let r = ((298 * c + 409 * e + 128) >> 8).clamp(0, 255) as u8;
            let g = ((298 * c - 100 * d - 208 * e + 128) >> 8).clamp(0, 255) as u8;
            let b = ((298 * c + 516 * d + 128) >> 8).clamp(0, 255) as u8;
            let i = (row * w + col) * 4;
            rgba[i] = r;
            rgba[i + 1] = g;
            rgba[i + 2] = b;
            rgba[i + 3] = 255;
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h265_decoder_ignores_empty_and_garbage_input() {
        let mut dec = H265Decoder::new(64, 64).expect("decoder");
        assert!(dec.decode(&[]).unwrap().is_none());
        // Not HEVC: must not panic; either an error-free no-op or an Err.
        let _ = dec.decode(&[0, 0, 0, 1, 0x40, 0x01, 0x0c, 0x01, 0xff, 0xfe]);
        assert_eq!(dec.width(), 64);
    }
}
