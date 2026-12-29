// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Windows platform glue: memory counters, local IP, monitor capture (GDI), uptime.
use std::net::UdpSocket;
use std::time::Instant;

#[cfg(windows)]
#[path = "platform_dxgi.rs"]
pub mod dxgi;

pub struct MemInfo {
    pub working_set: u64,
    pub private_bytes: u64,
}

#[cfg(windows)]
pub fn mem_info() -> MemInfo {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        let mut c: PROCESS_MEMORY_COUNTERS_EX = zeroed();
        c.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as *mut _, c.cb) != 0 {
            MemInfo { working_set: c.WorkingSetSize as u64, private_bytes: c.PrivateUsage as u64 }
        } else {
            MemInfo { working_set: 0, private_bytes: 0 }
        }
    }
}

#[cfg(not(windows))]
pub fn mem_info() -> MemInfo {
    MemInfo { working_set: 0, private_bytes: 0 }
}

pub fn local_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                if !addr.ip().is_loopback() {
                    return addr.ip().to_string();
                }
            }
        }
    }
    "127.0.0.1".into()
}

#[derive(Clone)]
pub struct Capture {
    pub width: u32,
    pub height: u32,
    /// RGB8, top-down
    pub rgb: Vec<u8>,
    pub full_width: u32,
    pub full_height: u32,
    pub took_ms: u128,
    pub monitors: i32,
}

/// Which capture backend produced the last frame ("DXGI" GPU duplication or "GDI" BitBlt).
pub fn capture_backend() -> &'static str {
    #[cfg(windows)]
    {
        dxgi::backend_name()
    }
    #[cfg(not(windows))]
    {
        "GDI"
    }
}

#[cfg(windows)]
pub fn capture_primary_monitor() -> Result<Capture, String> {
    match dxgi::capture() {
        Ok(c) => return Ok(c),
        Err(_) => {}
    }
    let r = capture_gdi();
    if r.is_ok() {
        dxgi::note_gdi();
    }
    r
}

#[cfg(windows)]
fn capture_gdi() -> Result<Capture, String> {
    use std::mem::{size_of, zeroed};
    use std::ptr::null_mut;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CMONITORS, SM_CXSCREEN, SM_CYSCREEN};
    let started = Instant::now();
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return Err("No primary monitor reported".into());
        }
        let monitors = GetSystemMetrics(SM_CMONITORS);
        let hdc = GetDC(null_mut());
        if hdc.is_null() {
            return Err("GetDC failed".into());
        }
        let memdc = CreateCompatibleDC(hdc);
        let bmp = CreateCompatibleBitmap(hdc, w, h);
        let old = SelectObject(memdc, bmp);
        let ok = BitBlt(memdc, 0, 0, w, h, hdc, 0, 0, SRCCOPY);
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = GetDIBits(memdc, bmp, 0, h as u32, bgra.as_mut_ptr() as *mut _, &mut bmi, DIB_RGB_COLORS);
        SelectObject(memdc, old);
        DeleteObject(bmp as _);
        DeleteDC(memdc);
        ReleaseDC(null_mut(), hdc);
        if ok == 0 || lines == 0 {
            return Err("BitBlt/GetDIBits failed (the desktop may be on a secure or GPU-only surface)".into());
        }
        // BGRA -> RGB and downscale to max 1280 px wide for the preview texture.
        let max_w = 1280usize;
        let scale = (max_w as f32 / w as f32).min(1.0);
        let out_w = ((w as f32 * scale).round() as usize).max(1);
        let out_h = ((h as f32 * scale).round() as usize).max(1);
        let mut rgb = vec![0u8; out_w * out_h * 3];
        for y in 0..out_h {
            let sy = ((y as f32 / scale) as usize).min(h as usize - 1);
            for x in 0..out_w {
                let sx = ((x as f32 / scale) as usize).min(w as usize - 1);
                let i = (sy * w as usize + sx) * 4;
                let o = (y * out_w + x) * 3;
                rgb[o] = bgra[i + 2];
                rgb[o + 1] = bgra[i + 1];
                rgb[o + 2] = bgra[i];
            }
        }
        Ok(Capture {
            width: out_w as u32,
            height: out_h as u32,
            rgb,
            full_width: w as u32,
            full_height: h as u32,
            took_ms: started.elapsed().as_millis(),
            monitors,
        })
    }
}

#[cfg(not(windows))]
pub fn capture_primary_monitor() -> Result<Capture, String> {
    Err("Screen capture is implemented for Windows (GDI) in v0.1".into())
}

/// File name (lowercase) of the process owning the foreground window, for clipboard exclusion rules.
#[cfg(windows)]
pub fn foreground_process_name() -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit(['\\', '/']).next().map(|s| s.to_lowercase())
    }
}

#[cfg(not(windows))]
pub fn foreground_process_name() -> Option<String> {
    None
}


/// Show a native OS notification (Windows toast via notify-rust). Runs on a background thread.
pub fn show_toast(title: &str, body: &str) {
    let title = title.to_string();
    let body = body.to_string();
    let _ = std::thread::Builder::new().name("td-toast".into()).spawn(move || {
        let _ = notify_rust::Notification::new()
            .summary(&title)
            .body(&body)
            .appname("TwinDesk Native")
            .timeout(notify_rust::Timeout::Milliseconds(5000))
            .show();
    });
}


/// Inject a remote mouse click, wheel or Unicode text at the local desktop.
/// Coordinates are normalised 0..1 over the primary screen. Only called when the user enabled remote control.
#[cfg(windows)]
pub fn inject_remote_input(kind: &str, nx: f32, ny: f32, value: &str) {
    use std::mem::size_of;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    unsafe {
        match kind {
            "click_left" | "click_right" => {
                let ax = (nx.clamp(0.0, 1.0) * 65535.0) as i32;
                let ay = (ny.clamp(0.0, 1.0) * 65535.0) as i32;
                let (down, up) = if kind == "click_left" {
                    (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
                } else {
                    (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
                };
                let mk = |flags: u32, dx: i32, dy: i32| INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
                };
                let inputs = [
                    mk(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, ax, ay),
                    mk(down, 0, 0),
                    mk(up, 0, 0),
                ];
                SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
            }
            "wheel" => {
                let delta: i32 = value.trim().parse().unwrap_or(0);
                let input = INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: delta as u32, dwFlags: MOUSEEVENTF_WHEEL, time: 0, dwExtraInfo: 0 } },
                };
                SendInput(1, &input, size_of::<INPUT>() as i32);
            }
            "text" => {
                let mut inputs: Vec<INPUT> = Vec::new();
                for unit in value.encode_utf16() {
                    for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
                        inputs.push(INPUT {
                            r#type: INPUT_KEYBOARD,
                            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: 0, wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
                        });
                    }
                }
                if !inputs.is_empty() {
                    SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
                }
            }
            "move" => {
                let ax = (nx.clamp(0.0, 1.0) * 65535.0) as i32;
                let ay = (ny.clamp(0.0, 1.0) * 65535.0) as i32;
                let input = INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: ax, dy: ay, mouseData: 0, dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, time: 0, dwExtraInfo: 0 } },
                };
                SendInput(1, &input, size_of::<INPUT>() as i32);
            }
            "drag" => {
                if let Some((x2, y2)) = crate::services::pointer::parse_drag_end(value) {
                    let mk = |flags: u32, dx: i32, dy: i32| INPUT {
                        r#type: INPUT_MOUSE,
                        Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
                    };
                    let sx = (nx.clamp(0.0, 1.0) * 65535.0) as i32;
                    let sy = (ny.clamp(0.0, 1.0) * 65535.0) as i32;
                    let ex = (x2 * 65535.0) as i32;
                    let ey = (y2 * 65535.0) as i32;
                    let mut inputs = vec![
                        mk(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, sx, sy),
                        mk(MOUSEEVENTF_LEFTDOWN, 0, 0),
                    ];
                    for i in 1..=6 {
                        let t = i as f32 / 6.0;
                        inputs.push(mk(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE, sx + ((ex - sx) as f32 * t) as i32, sy + ((ey - sy) as f32 * t) as i32));
                    }
                    inputs.push(mk(MOUSEEVENTF_LEFTUP, 0, 0));
                    SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
                }
            }
            "key" => {
                if let Some((mods, vk)) = crate::services::keys::parse_combo(value) {
                    let key = |code: u16, up: bool| -> INPUT {
                        let mut flags: u32 = 0;
                        if crate::services::keys::is_extended(code) { flags |= KEYEVENTF_EXTENDEDKEY; }
                        if up { flags |= KEYEVENTF_KEYUP; }
                        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: code, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
                    };
                    let mut inputs: Vec<INPUT> = Vec::new();
                    for m in &mods { inputs.push(key(*m, false)); }
                    inputs.push(key(vk, false));
                    inputs.push(key(vk, true));
                    for m in mods.iter().rev() { inputs.push(key(*m, true)); }
                    SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
                }
            }
            _ => {}
        }
    }
}

#[cfg(not(windows))]
pub fn inject_remote_input(_kind: &str, _nx: f32, _ny: f32, _value: &str) {}

/// Relaunch this executable elevated through a UAC prompt (Windows). The current process keeps running
/// until the user closes it; the elevated copy starts separately.
#[cfg(windows)]
pub fn relaunch_elevated() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_s = exe.display().to_string();
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &format!("Start-Process -Verb RunAs -FilePath '{}'", exe_s.replace('\'', "''"))])
        .status()
        .map_err(|e| format!("Could not start the elevation helper: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Elevation was cancelled or failed (UAC prompt declined?)".into())
    }
}

#[cfg(not(windows))]
pub fn relaunch_elevated() -> Result<(), String> {
    Err("Elevation is only supported on Windows".into())
}

/// Normalised cursor position (0..1) over the primary screen, or None when unavailable.
#[cfg(windows)]
pub fn cursor_pos_norm() -> Option<(f32, f32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) == 0 {
            return None;
        }
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return None;
        }
        Some(((pt.x as f32 / w as f32).clamp(0.0, 1.0), (pt.y as f32 / h as f32).clamp(0.0, 1.0)))
    }
}

#[cfg(not(windows))]
pub fn cursor_pos_norm() -> Option<(f32, f32)> {
    None
}

/// Move the local cursor to a normalised position (0..1) over the primary screen.
#[cfg(windows)]
pub fn set_cursor_norm(x: f32, y: f32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SetCursorPos, SM_CXSCREEN, SM_CYSCREEN};
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1);
        let h = GetSystemMetrics(SM_CYSCREEN).max(1);
        SetCursorPos((x.clamp(0.0, 1.0) * w as f32) as i32, (y.clamp(0.0, 1.0) * h as f32) as i32);
    }
}

#[cfg(not(windows))]
pub fn set_cursor_norm(_x: f32, _y: f32) {}


/// Title of the foreground window (for ReZume offers).
#[cfg(windows)]
pub fn foreground_window_title() -> Option<String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW};
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return None;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if n <= 0 {
            return None;
        }
        let title = String::from_utf16_lossy(&buf[..n as usize]).trim().to_string();
        if title.is_empty() { None } else { Some(title) }
    }
}

#[cfg(not(windows))]
pub fn foreground_window_title() -> Option<String> {
    None
}

/// Normalise address-bar text into an http(s) URL. Returns None for browser internals
/// (about:, chrome:, edge:, view-source:, javascript:, file: …), search text and anything with whitespace.
pub fn normalize_browser_url(text: &str) -> Option<String> {
    let t = text.trim();
    if t.is_empty() || t.len() > 2048 {
        return None;
    }
    if t.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        let rest = lower.split("://").nth(1).unwrap_or("");
        let host = rest.split('/').next().unwrap_or("");
        let hostname = host.split(':').next().unwrap_or("");
        if hostname.is_empty() || (hostname != "localhost" && !hostname.contains('.')) {
            return None;
        }
        return Some(t.to_string());
    }
    // Another scheme with :// (chrome://, edge://, file://, ftp://, ws:// …) is not a handoff link.
    if t.contains("://") {
        return None;
    }
    if let Some((prefix, rest)) = t.split_once(':') {
        // "localhost:3000" / "example.com:8080" look like host:port; "about:blank" or "javascript:…" do not.
        let port_like = !rest.is_empty() && rest.split('/').next().unwrap_or("").chars().all(|c| c.is_ascii_digit());
        if !port_like && !prefix.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    // Schemeless address-bar text ("github.com/user/repo"): require a dotted (or localhost) host.
    let host = t.split('/').next().unwrap_or("");
    let hostname = host.split(':').next().unwrap_or("");
    if hostname.is_empty() || (hostname != "localhost" && !hostname.contains('.')) || hostname.starts_with('.') || hostname.ends_with('.') || hostname.contains("..") {
        return None;
    }
    if !hostname.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_') {
        return None;
    }
    Some(format!("https://{t}"))
}

/// Known desktop browsers whose foreground window can be asked for its active tab URL.
pub fn is_browser_process(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    let n = n.strip_suffix(".exe").unwrap_or(&n);
    matches!(n, "chrome" | "msedge" | "brave" | "vivaldi" | "opera" | "chromium" | "firefox" | "librewolf" | "waterfox" | "zen")
}

/// Fast, side-effect-free path: older Chromium builds expose the address bar as a child window of
/// class *OmniboxView* whose text is the URL. Current Chrome/Edge draw it in-process, so this
/// usually returns None and the Ctrl+L clipboard method below is used instead.
#[cfg(windows)]
pub fn foreground_browser_url_from_children() -> Option<String> {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClassNameW, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible};
    struct Ctx {
        found: Option<String>,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut Ctx);
        if ctx.found.is_some() {
            return 1;
        }
        let mut cls = [0u16; 128];
        let n = GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32);
        if n <= 0 {
            return 1;
        }
        let class = String::from_utf16_lossy(&cls[..n as usize]);
        if !class.contains("OmniboxView") || IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return 1;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if got <= 0 {
            return 1;
        }
        let text = String::from_utf16_lossy(&buf[..got as usize]);
        if let Some(url) = normalize_browser_url(&text) {
            ctx.found = Some(url);
        }
        1
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut ctx = Ctx { found: None };
        EnumChildWindows(hwnd, Some(cb), &mut ctx as *mut Ctx as LPARAM);
        ctx.found
    }
}

#[cfg(not(windows))]
pub fn foreground_browser_url_from_children() -> Option<String> {
    None
}

/// URL of the active browser tab when a browser window is in the foreground.
/// 1. Tries the side-effect-free OmniboxView child-window path.
/// 2. Otherwise focuses the address bar with Ctrl+L, copies it with Ctrl+C, closes the bar with Esc,
///    restores the previous clipboard text and normalises the copied URL. Only runs when the
///    foreground process is a known browser, so ordinary apps are never touched.
#[cfg(windows)]
pub fn foreground_browser_url_via_clipboard() -> Option<String> {
    let proc_name = foreground_process_name().unwrap_or_default();
    if !is_browser_process(&proc_name) {
        return None;
    }
    if let Some(u) = foreground_browser_url_from_children() {
        return Some(u);
    }
    let mut cb = arboard::Clipboard::new().ok()?;
    let old = cb.get_text().ok();
    inject_remote_input("key", 0.0, 0.0, "ctrl+l");
    std::thread::sleep(std::time::Duration::from_millis(140));
    inject_remote_input("key", 0.0, 0.0, "ctrl+c");
    std::thread::sleep(std::time::Duration::from_millis(220));
    let copied = cb.get_text().ok();
    inject_remote_input("key", 0.0, 0.0, "esc");
    // Put the user's clipboard back the way it was.
    if let Some(t) = old {
        let _ = cb.set_text(t);
    }
    copied.as_deref().and_then(normalize_browser_url)
}

#[cfg(not(windows))]
pub fn foreground_browser_url_via_clipboard() -> Option<String> {
    None
}

/// Open an http/https URL or an existing local file/folder from a ReZume offer.
/// True for the power actions a mesh manager may request.
pub fn is_power_action(action: &str) -> bool {
    matches!(action.trim().to_lowercase().as_str(), "lock" | "sleep" | "restart" | "shutdown" | "elevate")
}

/// External command for restart/shutdown (lock and sleep use Windows APIs directly).
pub fn power_command(action: &str) -> Option<(&'static str, Vec<&'static str>)> {
    match action.trim().to_lowercase().as_str() {
        "restart" => Some(("shutdown", vec!["/r", "/t", "3"])),
        "shutdown" => Some(("shutdown", vec!["/s", "/t", "3"])),
        _ => None,
    }
}

/// Execute a power action requested by an accepted mesh manager. Only called when this computer allows it.
pub fn run_power_action(action: &str) -> Result<(), String> {
    let a = action.trim().to_lowercase();
    match a.as_str() {
        "lock" => {
            #[cfg(windows)]
            {
                let ok = unsafe { windows_sys::Win32::System::Shutdown::LockWorkStation() };
                if ok != 0 { return Ok(()); }
                return Err(format!("LockWorkStation failed (error {})", std::io::Error::last_os_error()));
            }
            #[cfg(not(windows))]
            return Err("Lock is only supported on Windows".into());
        }
        "sleep" => {
            #[cfg(windows)]
            {
                let ok = unsafe { windows_sys::Win32::System::Power::SetSuspendState(false, false, false) };
                if ok { return Ok(()); }
                return Err(format!("SetSuspendState failed (error {})", std::io::Error::last_os_error()));
            }
            #[cfg(not(windows))]
            return Err("Sleep is only supported on Windows".into());
        }
        "elevate" => relaunch_elevated(),
        "restart" | "shutdown" => {
            let (prog, args) = power_command(&a).ok_or_else(|| format!("Unknown power action: {action}"))?;
            let mut cmd = std::process::Command::new(prog);
            cmd.args(&args);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            let out = cmd.output().map_err(|e| format!("{prog} could not run: {e}"))?;
            if out.status.success() {
                Ok(())
            } else {
                let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)).trim().to_string();
                Err(if text.is_empty() { format!("{prog} failed") } else { text })
            }
        }
        _ => Err(format!("Unknown power action: {action}")),
    }
}

pub fn open_external(value: &str) -> Result<(), String> {
    let v = value.trim();
    if v.starts_with("http://") || v.starts_with("https://") {
        #[cfg(windows)]
        {
            std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", v]).spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
        #[cfg(not(windows))]
        {
            std::process::Command::new("xdg-open").arg(v).spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    if v.starts_with("\\\\") {
        // UNC share path (\\server\share): open it in Explorer.
        #[cfg(windows)]
        {
            std::process::Command::new("explorer").arg(v).spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    let path = std::path::Path::new(v);
    if path.exists() {
        #[cfg(windows)]
        {
            std::process::Command::new("explorer").arg(path).spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
        #[cfg(not(windows))]
        {
            std::process::Command::new("xdg-open").arg(path).spawn().map_err(|e| e.to_string())?;
            return Ok(());
        }
    }
    Err("ReZume only opens http/https links or paths that exist on this computer".into())
}


/// Reveal a file in Windows Explorer (selects it in its folder).
pub fn show_in_folder(path: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(format!("/select,{}", path)).spawn();
    }
    #[cfg(not(windows))]
    {
        if let Some(parent) = std::path::Path::new(path).parent() {
            crate::store::open_folder(parent);
        }
    }
}

pub fn uptime_text(started: Instant) -> String {
    let s = started.elapsed().as_secs();
    if s < 60 {
        format!("{s}s")
    } else if s < 3600 {
        format!("{}m {:02}s", s / 60, s % 60)
    } else {
        format!("{}h {:02}m", s / 3600, (s % 3600) / 60)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_browser_url_accepts_web_urls_and_rejects_internals() {
        assert_eq!(normalize_browser_url("https://github.com/Astra123489/twindesk-native").as_deref(), Some("https://github.com/Astra123489/twindesk-native"));
        assert_eq!(normalize_browser_url("  http://192.168.1.20:8080/admin  ").as_deref(), Some("http://192.168.1.20:8080/admin"));
        assert_eq!(normalize_browser_url("github.com/user/repo?tab=readme").as_deref(), Some("https://github.com/user/repo?tab=readme"));
        assert_eq!(normalize_browser_url("localhost:3000/app").as_deref(), Some("https://localhost:3000/app"));
        assert_eq!(normalize_browser_url("example.com:8443").as_deref(), Some("https://example.com:8443"));
        // Browser internals, searches and scripts are never handed off.
        assert_eq!(normalize_browser_url("about:blank"), None);
        assert_eq!(normalize_browser_url("chrome://settings"), None);
        assert_eq!(normalize_browser_url("edge://flags"), None);
        assert_eq!(normalize_browser_url("view-source:https://example.com"), None);
        assert_eq!(normalize_browser_url("javascript:alert(1)"), None);
        assert_eq!(normalize_browser_url("file:///C:/Users"), None);
        assert_eq!(normalize_browser_url("how to make pancakes"), None);
        assert_eq!(normalize_browser_url("search term: with colon"), None);
        assert_eq!(normalize_browser_url(""), None);
        assert_eq!(normalize_browser_url("   "), None);
        assert_eq!(normalize_browser_url("https://"), None);
        assert_eq!(normalize_browser_url("http://no-dot-host/path"), None);
        assert_eq!(normalize_browser_url(".example.com"), None);
        assert_eq!(normalize_browser_url("example..com"), None);
        assert_eq!(normalize_browser_url(&format!("https://example.com/{}", "a".repeat(2100))), None);
    }

    #[test]
    fn browser_process_allowlist() {
        for b in ["chrome.exe", "msedge.exe", "brave.exe", "vivaldi.exe", "opera.exe", "chromium.exe", "firefox.exe", "CHROME.EXE", "firefox"] {
            assert!(is_browser_process(b), "{b} should be a browser");
        }
        for n in ["notepad.exe", "explorer.exe", "code.exe", "twindesk-native.exe", "chrome_helper.exe", ""] {
            assert!(!is_browser_process(n), "{n} should not be a browser");
        }
    }

    #[test]
    fn power_actions_map_to_expected_commands() {
        assert!(is_power_action("lock") && is_power_action("sleep") && is_power_action("RESTART") && is_power_action(" shutdown "));
        assert!(is_power_action("elevate") && is_power_action(" Elevate "));
        assert!(!is_power_action("format") && !is_power_action(""));
        assert!(power_command("elevate").is_none());
        assert_eq!(power_command("restart"), Some(("shutdown", vec!["/r", "/t", "3"])));
        assert_eq!(power_command("shutdown"), Some(("shutdown", vec!["/s", "/t", "3"])));
        assert!(power_command("lock").is_none() && power_command("sleep").is_none());
        assert!(run_power_action("format").is_err());
    }
}
