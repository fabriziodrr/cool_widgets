#[cfg(windows)]
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
#[cfg(windows)]
use std::time::Duration;
use tauri::AppHandle;
#[cfg(windows)]
use tauri::{Emitter, Manager};

pub struct BackdropState {
    pub active: Arc<AtomicBool>,
    pub live_desktop: Arc<AtomicBool>,
    pub force_refresh: Arc<AtomicBool>,
}

impl BackdropState {
    pub fn new() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(true)),
            live_desktop: Arc::new(AtomicBool::new(true)),
            force_refresh: Arc::new(AtomicBool::new(true)),
        }
    }

    pub fn set_mode(&self, app: &AppHandle, active: bool, live_desktop: bool) {
        self.active.store(active, Ordering::Relaxed);
        self.live_desktop.store(live_desktop, Ordering::Relaxed);
        self.force_refresh.store(true, Ordering::Relaxed);
        apply_capture_affinity(app, active && live_desktop);
    }

    pub fn request_refresh(&self) {
        self.force_refresh.store(true, Ordering::Relaxed);
    }
}

#[cfg(windows)]
pub fn apply_capture_affinity(app: &AppHandle, exclude_from_capture: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
    };

    let Some(win) = app.get_webview_window("island") else {
        return;
    };
    let Ok(raw) = win.hwnd() else {
        return;
    };
    let hwnd = HWND(raw.0 as isize as *mut core::ffi::c_void);
    let affinity = if exclude_from_capture {
        WDA_EXCLUDEFROMCAPTURE
    } else {
        WDA_NONE
    };
    unsafe {
        let _ = SetWindowDisplayAffinity(hwnd, affinity);
    }
}

#[cfg(not(windows))]
pub fn apply_capture_affinity(_app: &AppHandle, _exclude_from_capture: bool) {}

#[cfg(windows)]
pub fn start_backdrop_service(app: AppHandle) -> Arc<BackdropState> {
    let state = Arc::new(BackdropState::new());
    let thread_state = Arc::clone(&state);

    apply_capture_affinity(&app, true);

    std::thread::Builder::new()
        .name("desktop-backdrop".into())
        .spawn(move || {
            let mut last_hash: u64 = 0;
            let mut last_rect: (i32, i32, u32, u32) = (0, 0, 0, 0);
            let mut cached_wallpaper: Option<(PathBuf, u32, u32, image::RgbImage)> = None;

            // Brief startup delay so WebView2 is ready to receive events
            std::thread::sleep(Duration::from_millis(350));

            loop {
                let active = thread_state.active.load(Ordering::Relaxed);
                let live = thread_state.live_desktop.load(Ordering::Relaxed);

                if !active {
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }

                let Some(win) = app.get_webview_window("island") else {
                    break;
                };

                let Ok(pos) = win.outer_position() else {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                };
                let Ok(size) = win.outer_size() else {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                };

                if size.width < 16 || size.height < 16 {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }

                let rect = (pos.x, pos.y, size.width, size.height);
                let forced = thread_state.force_refresh.swap(false, Ordering::Relaxed);

                if live {
                    if let Some((rgb, w, h, hash)) = capture_desktop_region(pos.x, pos.y, size.width, size.height) {
                        if forced || hash != last_hash || rect != last_rect {
                            last_hash = hash;
                            last_rect = rect;
                            if let Some(data_url) = encode_rgb_jpeg_data_url(&rgb, w, h, 82) {
                                let _ = app.emit("desktop-backdrop", data_url);
                            }
                        }
                    }
                    std::thread::sleep(Duration::from_millis(130));
                } else {
                    if forced || rect != last_rect {
                        last_rect = rect;
                        last_hash = 0;
                        if let Some((mon_x, mon_y, mon_w, mon_h)) = monitor_bounds(&win) {
                            if let Some(data_url) = capture_wallpaper_region(
                                &mut cached_wallpaper,
                                mon_x,
                                mon_y,
                                mon_w,
                                mon_h,
                                pos.x,
                                pos.y,
                                size.width,
                                size.height,
                            ) {
                                let _ = app.emit("desktop-backdrop", data_url);
                            }
                        }
                    }
                    std::thread::sleep(Duration::from_millis(260));
                }
            }
        })
        .ok();

    state
}

#[cfg(not(windows))]
pub fn start_backdrop_service(_app: AppHandle) -> Arc<BackdropState> {
    Arc::new(BackdropState::new())
}

#[cfg(windows)]
fn monitor_bounds(win: &tauri::WebviewWindow) -> Option<(i32, i32, u32, u32)> {
    let mon = win
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| win.primary_monitor().ok().flatten())?;
    let p = mon.position();
    let s = mon.size();
    Some((p.x, p.y, s.width, s.height))
}

#[cfg(windows)]
fn capture_desktop_region(x: i32, y: i32, w: u32, h: u32) -> Option<(Vec<u8>, u32, u32, u64)> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, SetBrushOrgEx, SetStretchBltMode, StretchBlt, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, DIB_RGB_COLORS, HALFTONE, SRCCOPY,
    };

    // Downscale ~2x (capped at 260px on longest side) — fast (<1ms) and sharp enough for refracting glass
    let max_dim = 260.0f64;
    let scale = (0.5f64).min(max_dim / (w.max(h) as f64));
    let dst_w = ((w as f64 * scale).round() as u32).clamp(32, 260);
    let dst_h = ((h as f64 * scale).round() as u32).clamp(32, 260);

    unsafe {
        let screen_dc = GetDC(HWND::default());
        if screen_dc.is_invalid() {
            return None;
        }

        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_invalid() {
            let _ = ReleaseDC(HWND::default(), screen_dc);
            return None;
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dst_w as i32,
                biHeight: -(dst_h as i32), // Top-down DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let Ok(hbm) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
        else {
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(HWND::default(), screen_dc);
            return None;
        };

        if bits_ptr.is_null() {
            let _ = DeleteObject(hbm);
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(HWND::default(), screen_dc);
            return None;
        }

        let old_obj = SelectObject(mem_dc, hbm);
        let _ = SetStretchBltMode(mem_dc, HALFTONE);
        let _ = SetBrushOrgEx(mem_dc, 0, 0, None);

        let ok = StretchBlt(
            mem_dc,
            0,
            0,
            dst_w as i32,
            dst_h as i32,
            screen_dc,
            x,
            y,
            w as i32,
            h as i32,
            SRCCOPY,
        )
        .as_bool();

        let result = if ok {
            let pixel_count = (dst_w as usize) * (dst_h as usize);
            let bgra = std::slice::from_raw_parts(bits_ptr as *const u8, pixel_count * 4);

            // Fast FNV-1a hash sampling every 11th pixel for near-zero idle overhead
            let mut hash: u64 = 0xcbf29ce484222325;
            let mut i = 0usize;
            while i < pixel_count {
                let off = i * 4;
                let sample = u32::from_le_bytes([bgra[off], bgra[off + 1], bgra[off + 2], 0]) as u64;
                hash ^= sample;
                hash = hash.wrapping_mul(0x100000001b3);
                i += 11;
            }

            let mut rgb = Vec::with_capacity(pixel_count * 3);
            for chunk in bgra.chunks_exact(4) {
                rgb.push(chunk[2]); // R
                rgb.push(chunk[1]); // G
                rgb.push(chunk[0]); // B
            }
            Some((rgb, dst_w, dst_h, hash))
        } else {
            None
        };

        let _ = SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(hbm);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(HWND::default(), screen_dc);
        result
    }
}

#[cfg(windows)]
fn get_windows_wallpaper_path() -> Option<PathBuf> {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };

    let mut buf = [0u16; 520];
    unsafe {
        if SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_err()
        {
            return None;
        }
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..end]));
    path.is_file().then_some(path)
}

#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn capture_wallpaper_region(
    cache: &mut Option<(PathBuf, u32, u32, image::RgbImage)>,
    mon_x: i32,
    mon_y: i32,
    mon_w: u32,
    mon_h: u32,
    win_x: i32,
    win_y: i32,
    win_w: u32,
    win_h: u32,
) -> Option<String> {
    use image::imageops::FilterType;

    let path = get_windows_wallpaper_path()?;
    let target_mon_w = (mon_w / 2).clamp(320, 1280);
    let target_mon_h = (mon_h / 2).clamp(200, 800);

    let needs_reload = match cache {
        Some((p, cw, ch, _)) => p != &path || *cw != target_mon_w || *ch != target_mon_h,
        None => true,
    };

    if needs_reload {
        let img = image::open(&path).ok()?;
        let resized = img
            .resize_to_fill(target_mon_w, target_mon_h, FilterType::Triangle)
            .to_rgb8();
        *cache = Some((path, target_mon_w, target_mon_h, resized));
    }

    let (_, cw, ch, full) = cache.as_ref()?;
    let sx = (*cw as f64) / (mon_w.max(1) as f64);
    let sy = (*ch as f64) / (mon_h.max(1) as f64);

    let crop_x = (((win_x - mon_x) as f64 * sx).round() as i64).clamp(0, (*cw as i64) - 1) as u32;
    let crop_y = (((win_y - mon_y) as f64 * sy).round() as i64).clamp(0, (*ch as i64) - 1) as u32;
    let crop_w = (((win_w as f64) * sx).round() as u32)
        .max(16)
        .min(cw.saturating_sub(crop_x).max(1));
    let crop_h = (((win_h as f64) * sy).round() as u32)
        .max(16)
        .min(ch.saturating_sub(crop_y).max(1));

    let cropped = image::imageops::crop_imm(full, crop_x, crop_y, crop_w, crop_h).to_image();
    encode_rgb_jpeg_data_url(cropped.as_raw(), cropped.width(), cropped.height(), 85)
}

#[cfg(windows)]
fn encode_rgb_jpeg_data_url(rgb: &[u8], w: u32, h: u32, quality: u8) -> Option<String> {
    use base64::Engine as _;
    use image::codecs::jpeg::JpegEncoder;
    use image::ColorType;

    let mut out = Vec::with_capacity(12 * 1024);
    let mut enc = JpegEncoder::new_with_quality(&mut out, quality);
    enc.encode(rgb, w, h, ColorType::Rgb8.into()).ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&out);
    Some(format!("data:image/jpeg;base64,{}", b64))
}
