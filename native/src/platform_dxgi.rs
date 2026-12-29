// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// GPU screen capture through DXGI Desktop Duplication (one shared D3D11 device for the process).
// Falls back to the GDI BitBlt capture in platform.rs when duplication is unavailable
// (secure desktop, RDP session without a hardware output, driver without duplication support…).
#![cfg(windows)]
use crate::platform::Capture;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CMONITORS};

/// 0 = nothing captured yet, 1 = last frame came from DXGI, 2 = last frame came from GDI.
static BACKEND: AtomicU8 = AtomicU8::new(0);

pub fn note_gdi() {
    BACKEND.store(2, Ordering::Relaxed);
}

/// "DXGI" or "GDI" — which backend produced the last captured frame.
pub fn backend_name() -> &'static str {
    match BACKEND.load(Ordering::Relaxed) {
        1 => "DXGI",
        2 => "GDI",
        _ => "—",
    }
}

struct Session {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    dupl: IDXGIOutputDuplication,
    staging: Option<ID3D11Texture2D>,
    last: Option<Capture>,
    adapter: String,
    width: u32,
    height: u32,
}

// The D3D11 device is free-threaded; the immediate context and the duplication object are only
// ever touched while holding the SESSION mutex.
struct SessionBox(Session);
unsafe impl Send for SessionBox {}

static SESSION: Mutex<Option<SessionBox>> = Mutex::new(None);

enum Grab {
    Timeout,
    Lost(String),
}

fn open() -> Result<Session, String> {
    unsafe {
        let levels: [D3D_FEATURE_LEVEL; 2] = [D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_0];
        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, Some(&levels), D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut context))
            .map_err(|e| format!("D3D11CreateDevice failed: {e}"))?;
        let device = device.ok_or_else(|| "D3D11CreateDevice returned no device".to_string())?;
        let context = context.ok_or_else(|| "D3D11CreateDevice returned no context".to_string())?;
        let dxgi_device: IDXGIDevice = device.cast().map_err(|e| format!("IDXGIDevice cast failed: {e}"))?;
        let adapter = dxgi_device.GetAdapter().map_err(|e| format!("GetAdapter failed: {e}"))?;
        let adapter = adapter.cast::<IDXGIAdapter1>().map_err(|e| format!("IDXGIAdapter1 cast failed: {e}"))?;
        let desc = adapter.GetDesc1().map_err(|e| format!("adapter GetDesc1 failed: {e}"))?;
        let end = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
        let adapter_name = String::from_utf16_lossy(&desc.Description[..end]).trim().to_string();
        let mut i = 0u32;
        loop {
            let output = match adapter.EnumOutputs(i) { Ok(o) => o, Err(_) => break };
            i += 1;
            let odesc = match output.GetDesc() { Ok(d) => d, Err(_) => continue };
            if !odesc.AttachedToDesktop.as_bool() {
                continue;
            }
            let output1: IDXGIOutput1 = match output.cast() { Ok(o) => o, Err(_) => continue };
            let dupl = match output1.DuplicateOutput(&device) {
                Ok(d) => d,
                Err(e) => return Err(format!("DuplicateOutput failed: {e}")),
            };
            let ddesc = dupl.GetDesc();
            let (width, height) = (ddesc.ModeDesc.Width, ddesc.ModeDesc.Height);
            if width == 0 || height == 0 {
                continue;
            }
            return Ok(Session { device, context, dupl, staging: None, last: None, adapter: adapter_name, width, height });
        }
        Err("no desktop-attached DXGI output (GPU duplication unavailable in this session)".into())
    }
}

fn grab(s: &mut Session) -> Result<Capture, Grab> {
    let started = Instant::now();
    unsafe {
        // Acquire a frame that actually carries a desktop image. Pointer-only frames
        // (LastPresentTime == 0, AccumulatedFrames == 0) leave the surface undefined, so they are
        // released and skipped; after the first real frame we poll without blocking.
        let mut resource: Option<IDXGIResource> = None;
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let attempts = if s.last.is_some() { 1 } else { 4 };
        let mut got = false;
        for attempt in 0..attempts {
            let timeout = if s.last.is_some() { 0 } else { 100 };
            match s.dupl.AcquireNextFrame(timeout, &mut info, &mut resource) {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                    if attempt + 1 == attempts {
                        return Err(Grab::Timeout);
                    }
                    continue;
                }
                Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST || e.code() == DXGI_ERROR_DEVICE_REMOVED => {
                    return Err(Grab::Lost(format!("DXGI access lost: {e}")));
                }
                Err(e) => return Err(Grab::Lost(format!("AcquireNextFrame failed: {e}"))),
            }
            if info.LastPresentTime == 0 && info.AccumulatedFrames == 0 {
                let _ = s.dupl.ReleaseFrame();
                resource = None;
                if s.last.is_some() {
                    return Err(Grab::Timeout);
                }
                continue;
            }
            got = true;
            break;
        }
        if !got {
            return Err(Grab::Timeout);
        }
        let result = (|| -> Result<Capture, String> {
            let resource = resource.ok_or_else(|| "DXGI returned no desktop texture".to_string())?;
            let texture: ID3D11Texture2D = resource.cast().map_err(|e| format!("desktop texture cast failed: {e}"))?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            texture.GetDesc(&mut desc);
            let (w, h) = (desc.Width as usize, desc.Height as usize);
            if w == 0 || h == 0 {
                return Err("desktop texture has zero size".into());
            }
            let need_new = match &s.staging {
                Some(st) => {
                    let mut sd = D3D11_TEXTURE2D_DESC::default();
                    st.GetDesc(&mut sd);
                    sd.Width != desc.Width || sd.Height != desc.Height || sd.Format != desc.Format
                }
                None => true,
            };
            if need_new {
                let sd = D3D11_TEXTURE2D_DESC {
                    Width: desc.Width,
                    Height: desc.Height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: desc.Format,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut st: Option<ID3D11Texture2D> = None;
                s.device.CreateTexture2D(&sd, None, Some(&mut st)).map_err(|e| format!("CreateTexture2D (staging) failed: {e}"))?;
                s.staging = st;
            }
            let staging = s.staging.as_ref().ok_or_else(|| "no staging texture".to_string())?;
            let st_res: &ID3D11Resource = staging;
            let tx_res: &ID3D11Resource = &texture;
            s.context.CopyResource(st_res, tx_res);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            s.context.Map(st_res, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).map_err(|e| format!("Map failed: {e}"))?;
            let pitch = mapped.RowPitch as usize;
            let src = mapped.pData as *const u8;
            // BGRA -> RGB, downscaled to max 1280 px wide for the preview / encoder.
            let max_w = 1280usize;
            let scale = (max_w as f32 / w as f32).min(1.0);
            let out_w = ((w as f32 * scale).round() as usize).max(1);
            let out_h = ((h as f32 * scale).round() as usize).max(1);
            let mut rgb = vec![0u8; out_w * out_h * 3];
            let mut row_cache: Vec<u8> = Vec::new();
            let mut cached_row = usize::MAX;
            let mut bad = false;
            for y in 0..out_h {
                let sy = ((y as f32 / scale) as usize).min(h - 1);
                if src.is_null() || pitch < w * 4 {
                    bad = true;
                    break;
                }
                if sy != cached_row {
                    let row = std::slice::from_raw_parts(src.add(sy * pitch), w * 4);
                    row_cache.clear();
                    row_cache.extend_from_slice(row);
                    cached_row = sy;
                }
                for x in 0..out_w {
                    let sx = ((x as f32 / scale) as usize).min(w - 1);
                    let i = sx * 4;
                    let o = (y * out_w + x) * 3;
                    rgb[o] = row_cache[i + 2];
                    rgb[o + 1] = row_cache[i + 1];
                    rgb[o + 2] = row_cache[i];
                }
            }
            s.context.Unmap(st_res, 0);
            if bad {
                return Err("desktop surface was not readable".into());
            }
            Ok(Capture {
                width: out_w as u32,
                height: out_h as u32,
                rgb,
                full_width: w as u32,
                full_height: h as u32,
                took_ms: started.elapsed().as_millis(),
                monitors: GetSystemMetrics(SM_CMONITORS),
            })
        })();
        let _ = s.dupl.ReleaseFrame();
        result.map_err(Grab::Lost)
    }
}

/// Grab the primary desktop through DXGI Desktop Duplication.
/// Returns the last frame when the desktop has not changed since the previous call.
pub fn capture() -> Result<Capture, String> {
    let mut guard = SESSION.lock().map_err(|_| "DXGI session lock poisoned".to_string())?;
    if guard.is_none() {
        *guard = Some(SessionBox(open()?));
    }
    let s = &mut guard.as_mut().unwrap().0;
    match grab(s) {
        Ok(cap) => {
            BACKEND.store(1, Ordering::Relaxed);
            s.last = Some(cap.clone());
            Ok(cap)
        }
        Err(Grab::Timeout) => match &s.last {
            Some(cap) => {
                BACKEND.store(1, Ordering::Relaxed);
                let mut again = cap.clone();
                again.took_ms = 0;
                Ok(again)
            }
            None => {
                // First frame after a fresh duplication can take a moment; try once more.
                match grab(s) {
                    Ok(cap) => {
                        BACKEND.store(1, Ordering::Relaxed);
                        s.last = Some(cap.clone());
                        Ok(cap)
                    }
                    Err(Grab::Timeout) => Err("DXGI: desktop unchanged since duplication started".into()),
                    Err(Grab::Lost(msg)) => {
                        *guard = None;
                        Err(msg)
                    }
                }
            }
        },
        Err(Grab::Lost(msg)) => {
            *guard = None;
            Err(msg)
        }
    }
}

/// Drop the duplication session (e.g. when the screen share stops, so the GPU device is released).
pub fn release() {
    if let Ok(mut g) = SESSION.lock() {
        *g = None;
    }
}

/// Human-readable summary of the active DXGI session: adapter, resolution, frame size.
pub fn probe() -> Result<String, String> {
    let mut guard = SESSION.lock().map_err(|_| "DXGI session lock poisoned".to_string())?;
    if guard.is_none() {
        *guard = Some(SessionBox(open()?));
    }
    let s = &guard.as_ref().unwrap().0;
    Ok(format!("DXGI Desktop Duplication · {} · {}×{}", if s.adapter.is_empty() { "GPU" } else { &s.adapter }, s.width, s.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dxgi_capture_returns_a_frame_or_a_clear_error() {
        match capture() {
            Ok(cap) => {
                assert!(cap.full_width > 0 && cap.full_height > 0, "desktop size");
                assert!(cap.width as usize * cap.height as usize * 3 == cap.rgb.len(), "rgb buffer matches frame size");
                assert!(cap.width <= 1280, "preview is downscaled to at most 1280 px wide");
                assert_eq!(backend_name(), "DXGI");
                assert!(cap.rgb.iter().any(|&b| b != 0), "captured frame is not empty");
                // A second call must also succeed (cached frame when the desktop is unchanged).
                let t2 = Instant::now();
                let again = capture().expect("second DXGI capture");
                let poll_ms = t2.elapsed().as_millis();
                assert_eq!((again.width, again.height), (cap.width, cap.height));
                std::thread::sleep(std::time::Duration::from_millis(120));
                let t3 = Instant::now();
                let third = capture().expect("third DXGI capture");
                let next_ms = t3.elapsed().as_millis();
                println!("DXGI poll (unchanged) {poll_ms} ms · next frame {} ms (took_ms={})", next_ms, third.took_ms);
                let info = probe().expect("probe");
                assert!(info.starts_with("DXGI Desktop Duplication"));
                println!("DXGI OK: {info} · {}×{} in {} ms", cap.width, cap.height, cap.took_ms);
            }
            Err(e) => {
                // Headless / RDP / basic-display sessions have no duplicable output; the GDI
                // fallback covers them. The error must still be descriptive.
                assert!(e.contains("DuplicateOutput") || e.contains("DXGI") || e.contains("output") || e.contains("D3D11"), "unexpected DXGI error: {e}");
                println!("DXGI unavailable here (GDI fallback): {e}");
            }
        }
    }
}
