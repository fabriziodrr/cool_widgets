use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IslandPosition {
    Left,
    Center,
    Right,
}

impl IslandPosition {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "left" => Self::Left,
            "right" => Self::Right,
            _ => Self::Center,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HitBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Default for HitBox {
    fn default() -> Self {
        Self {
            x: 160.0,
            y: 8.0,
            width: 140.0,
            height: 34.0,
        }
    }
}

pub struct WindowOverlayState {
    pub hit_box: Arc<Mutex<HitBox>>,
    pub position: Arc<Mutex<IslandPosition>>,
    pub auto_hide_fullscreen: Arc<AtomicBool>,
    pub user_hidden: Arc<AtomicBool>,
    pub is_dragging_files: Arc<AtomicBool>,
    pub is_dragging_out: Arc<AtomicBool>,
    pub is_dragging_pill: Arc<AtomicBool>,
}

impl WindowOverlayState {
    pub fn new() -> Self {
        Self {
            hit_box: Arc::new(Mutex::new(HitBox::default())),
            position: Arc::new(Mutex::new(IslandPosition::Center)),
            auto_hide_fullscreen: Arc::new(AtomicBool::new(true)),
            user_hidden: Arc::new(AtomicBool::new(false)),
            is_dragging_files: Arc::new(AtomicBool::new(false)),
            is_dragging_out: Arc::new(AtomicBool::new(false)),
            is_dragging_pill: Arc::new(AtomicBool::new(false)),
        }
    }
}

fn target_window_xy(window: &WebviewWindow, pos: IslandPosition) -> Option<(i32, i32)> {
    let monitor = window
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten())?;

    let mon_pos = monitor.position();
    let mon_size = monitor.size();
    let scale = monitor.scale_factor();
    let win_size = window.outer_size().ok()?;
    let margin = (8.0 * scale).round() as i32;

    let x = match pos {
        IslandPosition::Left => mon_pos.x + margin,
        IslandPosition::Center => mon_pos.x + ((mon_size.width as i32 - win_size.width as i32) / 2),
        IslandPosition::Right => mon_pos.x + mon_size.width as i32 - win_size.width as i32 - margin,
    };
    let y = mon_pos.y + (6.0 * scale).round() as i32;
    Some((x, y))
}

pub fn position_island(window: &WebviewWindow, pos: IslandPosition, animate: bool) {
    let Some((target_x, target_y)) = target_window_xy(window, pos) else {
        return;
    };

    if !animate {
        let _ = window.set_position(PhysicalPosition::new(target_x, target_y));
        return;
    }

    let start_pos = window
        .outer_position()
        .unwrap_or(PhysicalPosition::new(target_x, target_y));

    if (start_pos.x - target_x).abs() <= 2 && (start_pos.y - target_y).abs() <= 2 {
        let _ = window.set_position(PhysicalPosition::new(target_x, target_y));
        return;
    }

    let win = window.clone();
    std::thread::spawn(move || {
        let steps = 20;
        for i in 1..=steps {
            let t = i as f64 / steps as f64;
            // Smooth ease-out cubic
            let ease = 1.0 - (1.0 - t).powi(3);
            let nx = start_pos.x as f64 + (target_x - start_pos.x) as f64 * ease;
            let ny = start_pos.y as f64 + (target_y - start_pos.y) as f64 * ease;
            let _ = win.set_position(PhysicalPosition::new(nx.round() as i32, ny.round() as i32));
            std::thread::sleep(Duration::from_millis(8));
        }
    });
}

/// Interactive horizontal drag of the pill along the top edge with automatic
/// snap to Left / Center / Right on mouse button release.
#[cfg(windows)]
pub fn begin_interactive_pill_drag(
    app: AppHandle,
    state: Arc<WindowOverlayState>,
    on_snap: impl FnOnce(IslandPosition) + Send + 'static,
) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    if state.is_dragging_pill.swap(true, Ordering::SeqCst) {
        return;
    }

    std::thread::Builder::new()
        .name("pill-drag-snap".into())
        .spawn(move || {
            let Some(win) = app.get_webview_window("island") else {
                state.is_dragging_pill.store(false, Ordering::SeqCst);
                return;
            };
            let Some(monitor) = win
                .primary_monitor()
                .ok()
                .flatten()
                .or_else(|| win.current_monitor().ok().flatten())
            else {
                state.is_dragging_pill.store(false, Ordering::SeqCst);
                return;
            };

            let mon_pos = monitor.position();
            let mon_w = monitor.size().width as i32;
            let scale = monitor.scale_factor();
            let win_w = win.outer_size().map(|s| s.width as i32).unwrap_or(460);
            let top_y = mon_pos.y + (6.0 * scale).round() as i32;
            let margin = (8.0 * scale).round() as i32;

            // Compute cursor offset relative to current window X so grabbing feels natural
            let mut start_pt = POINT::default();
            let _ = unsafe { GetCursorPos(&mut start_pt) };
            let start_win_x = win.outer_position().map(|p| p.x).unwrap_or(mon_pos.x);
            let grab_offset_x = start_pt.x - start_win_x;

            let mut current_zone = *state.position.lock().unwrap();
            let mut last_emitted_zone: Option<IslandPosition> = None;

            loop {
                let left_down =
                    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 };
                if !left_down {
                    break;
                }

                let mut pt = POINT::default();
                if unsafe { GetCursorPos(&mut pt).is_ok() } {
                    let min_x = mon_pos.x + margin;
                    let max_x = mon_pos.x + mon_w - win_w - margin;
                    let desired_x = (pt.x - grab_offset_x).clamp(min_x, max_x.max(min_x));
                    let _ = win.set_position(PhysicalPosition::new(desired_x, top_y));

                    let rel = ((pt.x - mon_pos.x) as f64 / (mon_w.max(1) as f64)).clamp(0.0, 1.0);
                    current_zone = if rel < 0.33 {
                        IslandPosition::Left
                    } else if rel > 0.67 {
                        IslandPosition::Right
                    } else {
                        IslandPosition::Center
                    };

                    if last_emitted_zone != Some(current_zone) {
                        last_emitted_zone = Some(current_zone);
                        let _ = app.emit("pill-drag-preview", current_zone.as_str());
                    }
                }

                std::thread::sleep(Duration::from_millis(8));
            }

            if let Ok(mut guard) = state.position.lock() {
                *guard = current_zone;
            }
            state.is_dragging_pill.store(false, Ordering::SeqCst);

            let _ = app.emit("pill-drag-preview", Option::<&str>::None);
            let _ = app.emit("position-changed", current_zone.as_str());
            on_snap(current_zone);
            position_island(&win, current_zone, true);
        })
        .ok();
}

#[cfg(not(windows))]
pub fn begin_interactive_pill_drag(
    _app: AppHandle,
    _state: Arc<WindowOverlayState>,
    _on_snap: impl FnOnce(IslandPosition) + Send + 'static,
) {
}

#[cfg(windows)]
fn remove_from_windows_taskbar(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{ITaskbarList, TaskbarList};

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if let Ok(tb) = CoCreateInstance::<_, ITaskbarList>(&TaskbarList, None, CLSCTX_INPROC_SERVER)
        {
            if tb.HrInit().is_ok() {
                let _ = tb.DeleteTab(hwnd);
            }
        }
    }
}

#[cfg(windows)]
pub fn apply_windows_overlay_styles(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE, HWND_TOPMOST,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE,
        WS_EX_APPWINDOW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };

    let _ = window.set_skip_taskbar(true);

    if let Ok(raw_hwnd) = window.hwnd() {
        let hwnd = HWND(raw_hwnd.0 as isize as *mut core::ffi::c_void);
        let hwnd_raw = raw_hwnd.0 as isize;
        unsafe {
            // Hide before changing GWL_EXSTYLE so Windows Explorer Shell drops any taskbar button
            let _ = ShowWindow(hwnd, SW_HIDE);

            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_style = (ex_style & !(WS_EX_APPWINDOW.0 as isize))
                | (WS_EX_TOOLWINDOW.0 as isize)
                | (WS_EX_TOPMOST.0 as isize);
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);

            remove_from_windows_taskbar(hwnd);

            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }

        // Re-assert taskbar removal once WebView2 finishes mounting (prevents late taskbar re-registration)
        let win_clone = window.clone();
        std::thread::spawn(move || {
            for delay_ms in [350u64, 1200] {
                std::thread::sleep(Duration::from_millis(delay_ms));
                let _ = win_clone.set_skip_taskbar(true);
                let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
                unsafe {
                    let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                    let wanted = (ex & !(WS_EX_APPWINDOW.0 as isize))
                        | (WS_EX_TOOLWINDOW.0 as isize)
                        | (WS_EX_TOPMOST.0 as isize);
                    if ex != wanted {
                        let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
                        let _ = SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                        );
                    }
                }
                remove_from_windows_taskbar(hwnd);
            }
        });
    }
}

#[cfg(not(windows))]
pub fn apply_windows_overlay_styles(window: &WebviewWindow) {
    let _ = window.set_always_on_top(true);
    let _ = window.set_visible_on_all_workspaces(true);
    let _ = window.set_skip_taskbar(true);
    let _ = window.show();
}

#[cfg(windows)]
fn is_fullscreen_active(own_hwnd_raw: isize) -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
    };
    use windows::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetPropW, GetShellWindow, GetWindowRect,
        IsWindowVisible,
    };

    unsafe {
        if let Ok(state) = SHQueryUserNotificationState() {
            if state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE {
                return true;
            }
        }

        let fg = GetForegroundWindow();
        if fg.0.is_null() || (fg.0 as isize) == own_hwnd_raw || !IsWindowVisible(fg).as_bool() {
            return false;
        }

        // Never treat the Windows desktop shell or RustyFiles's DesktopCover window as fullscreen
        if fg == GetShellWindow() || !GetPropW(fg, w!("rustyfiles.DesktopCover")).is_invalid() {
            return false;
        }

        let mut class_buf = [0u16; 64];
        let len = GetClassNameW(fg, &mut class_buf);
        if len > 0 {
            let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
            if matches!(
                class_name.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
            ) {
                return false;
            }
        }

        let mut fg_rect = RECT::default();
        if GetWindowRect(fg, &mut fg_rect).is_err() {
            return false;
        }

        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTOPRIMARY);
        let mut mon_info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(mon, &mut mon_info).as_bool() {
            return false;
        }

        let m = mon_info.rcMonitor;
        fg_rect.left <= m.left
            && fg_rect.top <= m.top
            && fg_rect.right >= m.right
            && fg_rect.bottom >= m.bottom
    }
}

#[cfg(windows)]
pub fn start_overlay_watcher(app: AppHandle, state: Arc<WindowOverlayState>) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    std::thread::Builder::new()
        .name("overlay-watcher".into())
        .spawn(move || {
            let mut ignoring_cursor = false;
            let mut last_fullscreen = false;
            let mut tick: u32 = 0;

            if let Some(win) = app.get_webview_window("island") {
                let _ = win.set_ignore_cursor_events(true);
                ignoring_cursor = true;
            }

            loop {
                std::thread::sleep(Duration::from_millis(20));
                tick = tick.wrapping_add(1);

                let Some(win) = app.get_webview_window("island") else {
                    break;
                };

                let own_hwnd = win.hwnd().map(|h| h.0 as isize).unwrap_or(0);

                // Every ~400ms check fullscreen status
                if tick % 20 == 0 {
                    let auto_hide = state.auto_hide_fullscreen.load(Ordering::Relaxed);
                    let fs = auto_hide && is_fullscreen_active(own_hwnd);
                    if fs != last_fullscreen {
                        last_fullscreen = fs;
                        let _ = app.emit("fullscreen-changed", fs);
                    }
                }

                // If hidden by user or fullscreen, always pass clicks through
                if last_fullscreen || state.user_hidden.load(Ordering::Relaxed) {
                    if !ignoring_cursor {
                        let _ = win.set_ignore_cursor_events(true);
                        ignoring_cursor = true;
                    }
                    continue;
                }

                // While dragging a file OUT of File Shelf via OLE SHDoDragDrop, let cursor pass
                // straight through our overlay so RustyFiles / Desktop / apps behind receive the drop.
                if state.is_dragging_out.load(Ordering::Relaxed) {
                    if !ignoring_cursor {
                        let _ = win.set_ignore_cursor_events(true);
                        ignoring_cursor = true;
                    }
                    continue;
                }

                // While OS file drag-drop or pill repositioning drag is active, keep cursor enabled
                if state.is_dragging_files.load(Ordering::Relaxed)
                    || state.is_dragging_pill.load(Ordering::Relaxed)
                {
                    if ignoring_cursor {
                        let _ = win.set_ignore_cursor_events(false);
                        ignoring_cursor = false;
                    }
                    continue;
                }

                let mut pt = POINT::default();
                let ok = unsafe { GetCursorPos(&mut pt).is_ok() };
                if !ok {
                    continue;
                }

                let Ok(win_pos) = win.outer_position() else {
                    continue;
                };
                let scale = win.scale_factor().unwrap_or(1.0);

                let local_x = (pt.x - win_pos.x) as f64 / scale;
                let local_y = (pt.y - win_pos.y) as f64 / scale;

                // Support both left-button and right-button file drags (e.g. RustyFiles right-drag / swapped buttons)
                let mouse_button_down = unsafe {
                    ((GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0)
                        || ((GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0)
                };

                let inside = if mouse_button_down {
                    // Generous drop-catch zone aligned to current Left / Center / Right pill position
                    let pos = *state.position.lock().unwrap();
                    let x_ok = match pos {
                        IslandPosition::Left => (0.0..=360.0).contains(&local_x),
                        IslandPosition::Center => (40.0..=420.0).contains(&local_x),
                        IslandPosition::Right => (100.0..=460.0).contains(&local_x),
                    };
                    x_ok && (-12.0..=150.0).contains(&local_y)
                } else {
                    let hb = *state.hit_box.lock().unwrap();
                    let pad = 8.0;
                    local_x >= (hb.x - pad)
                        && local_x <= (hb.x + hb.width + pad)
                        && local_y >= (hb.y - pad)
                        && local_y <= (hb.y + hb.height + pad)
                };

                let should_ignore = !inside;
                if should_ignore != ignoring_cursor {
                    let _ = win.set_ignore_cursor_events(should_ignore);
                    ignoring_cursor = should_ignore;
                    if should_ignore {
                        let _ = app.emit("cursor-left-pill", ());
                    }
                }
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_overlay_watcher(app: AppHandle, state: Arc<WindowOverlayState>) {
    std::thread::Builder::new()
        .name("overlay-watcher".into())
        .spawn(move || {
            let mut ignoring_cursor = false;
            loop {
                std::thread::sleep(Duration::from_millis(30));
                let Some(win) = app.get_webview_window("island") else {
                    break;
                };
                if state.user_hidden.load(Ordering::Relaxed)
                    || state.is_dragging_out.load(Ordering::Relaxed)
                {
                    if !ignoring_cursor {
                        let _ = win.set_ignore_cursor_events(true);
                        ignoring_cursor = true;
                    }
                    continue;
                }
                if state.is_dragging_files.load(Ordering::Relaxed)
                    || state.is_dragging_pill.load(Ordering::Relaxed)
                {
                    if ignoring_cursor {
                        let _ = win.set_ignore_cursor_events(false);
                        ignoring_cursor = false;
                    }
                    continue;
                }
                let Ok(pt) = win.cursor_position() else {
                    continue;
                };
                let Ok(win_pos) = win.outer_position() else {
                    continue;
                };
                let scale = win.scale_factor().unwrap_or(1.0);
                let local_x = (pt.x - win_pos.x as f64) / scale;
                let local_y = (pt.y - win_pos.y as f64) / scale;
                let hb = *state.hit_box.lock().unwrap();
                let pad = 10.0;
                let inside = local_x >= (hb.x - pad)
                    && local_x <= (hb.x + hb.width + pad)
                    && local_y >= (hb.y - pad)
                    && local_y <= (hb.y + hb.height + pad);
                let should_ignore = !inside;
                if should_ignore != ignoring_cursor {
                    let _ = win.set_ignore_cursor_events(should_ignore);
                    ignoring_cursor = should_ignore;
                    if should_ignore {
                        let _ = app.emit("cursor-left-pill", ());
                    }
                }
            }
        })
        .ok();
}
