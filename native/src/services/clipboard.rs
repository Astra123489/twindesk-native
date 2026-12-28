// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Clipboard polling with echo suppression: text and PNG-encoded images.
use crate::events::{AppEvent, ClipImage};
use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Cursor;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

#[derive(Default)]
struct Seen {
    text: String,
    image_hash: u64,
}

#[derive(Clone)]
pub struct ClipService {
    seen: Arc<Mutex<Seen>>,
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

pub fn encode_png(width: usize, height: usize, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let img = image::RgbaImage::from_raw(width as u32, height as u32, rgba.to_vec()).ok_or("bad RGBA buffer size")?;
    let mut buf = Vec::new();
    image::DynamicImage::ImageRgba8(img).write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(buf)
}

pub fn encode_rgb_png(width: usize, height: usize, rgb: &[u8]) -> Result<Vec<u8>, String> {
    let img = image::RgbImage::from_raw(width as u32, height as u32, rgb.to_vec()).ok_or("bad RGB buffer size")?;
    let mut buf = Vec::new();
    image::DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(buf)
}

impl ClipService {
    pub fn spawn(events: Sender<AppEvent>, ctx: egui::Context) -> Self {
        let seen = Arc::new(Mutex::new(Seen::default()));
        let seen2 = seen.clone();
        let _ = thread::Builder::new().name("td-clipboard".into()).spawn(move || {
            let mut cb = match arboard::Clipboard::new() {
                Ok(c) => c,
                Err(_) => return,
            };
            // Seed with whatever is on the clipboard at start so we don't treat it as a new copy.
            {
                let mut s = seen2.lock().unwrap();
                if let Ok(t) = cb.get_text() {
                    s.text = t;
                } else if let Ok(img) = cb.get_image() {
                    s.image_hash = hash_bytes(&img.bytes);
                }
            }
            loop {
                thread::sleep(Duration::from_millis(500));
                match cb.get_text() {
                    Ok(t) => {
                        let mut s = seen2.lock().unwrap();
                        if t != s.text {
                            s.text = t.clone();
                            s.image_hash = 0;
                            drop(s);
                            let _ = events.send(AppEvent::ClipboardLocal(t));
                            ctx.request_repaint();
                        }
                    }
                    Err(_) => {
                        // No text: maybe an image (screenshot, copied picture).
                        if let Ok(img) = cb.get_image() {
                            if img.bytes.is_empty() {
                                continue;
                            }
                            let hv = hash_bytes(&img.bytes);
                            let mut s = seen2.lock().unwrap();
                            if hv != s.image_hash {
                                s.image_hash = hv;
                                s.text.clear();
                                drop(s);
                                if img.bytes.len() <= MAX_IMAGE_BYTES {
                                    if let Ok(png) = encode_png(img.width, img.height, &img.bytes) {
                                        let _ = events.send(AppEvent::ClipboardLocalImage(ClipImage { width: img.width, height: img.height, png }));
                                        ctx.request_repaint();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });
        Self { seen }
    }

    /// Put text on the system clipboard and remember it so the poller doesn't echo it back.
    pub fn set_text(&self, text: &str) -> Result<(), String> {
        {
            let mut s = self.seen.lock().unwrap();
            s.text = text.to_string();
            s.image_hash = 0;
        }
        let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        cb.set_text(text.to_string()).map_err(|e| e.to_string())
    }

    /// Put an RGBA image on the system clipboard and remember it so the poller doesn't echo it back.
    pub fn set_image(&self, width: usize, height: usize, rgba: &[u8]) -> Result<(), String> {
        {
            let mut s = self.seen.lock().unwrap();
            s.text.clear();
            s.image_hash = hash_bytes(rgba);
        }
        let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        cb.set_image(arboard::ImageData { width, height, bytes: Cow::Borrowed(rgba) }).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_png_roundtrip() {
        let rgb: Vec<u8> = (0..(4 * 3 * 3)).map(|i| (i * 5 % 256) as u8).collect();
        let png = encode_rgb_png(4, 3, &rgb).unwrap();
        assert_eq!(&png[..4], &[0x89, b'P', b'N', b'G']);
        let dec = image::load_from_memory(&png).unwrap().to_rgb8();
        assert_eq!(dec.dimensions(), (4, 3));
        assert_eq!(dec.into_raw(), rgb);
        assert!(encode_rgb_png(4, 3, &[0u8; 2]).is_err());
    }

    #[test]
    fn png_roundtrip() {
        let rgba: Vec<u8> = (0..(8 * 4 * 4)).map(|i| (i * 7 % 256) as u8).collect();
        let png = encode_png(8, 4, &rgba).unwrap();
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        let dec = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(dec.dimensions(), (8, 4));
        assert_eq!(dec.into_raw(), rgba);
        assert!(encode_png(8, 4, &[0u8; 10]).is_err());
    }
}
