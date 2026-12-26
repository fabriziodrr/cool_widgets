#[cfg(windows)]
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::collections::HashMap;
#[cfg(windows)]
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
#[cfg(windows)]
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppNotification {
    pub id: i64,
    pub app_name: String,
    pub app_key: String,
    pub app_id: String,
    pub title: String,
    pub body: String,
    /// Real Windows application icon extracted via Shell (`shell:AppsFolder\<PrimaryId>`)
    pub app_icon_data_url: Option<String>,
    /// Optional contact/sender image embedded in the Toast XML payload
    pub contact_image_data_url: Option<String>,
    pub accent_color: [u8; 3],
    pub arrival_ms: u64,
}

static TEST_NOTIF_INDEX: AtomicUsize = AtomicUsize::new(0);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Emits a realistic test notification cycling through real installed apps on Windows
/// (extracting their genuine Windows application icon via Shell).
pub fn emit_test_notification(app: AppHandle, is_en: bool) {
    let idx = TEST_NOTIF_INDEX.fetch_add(1, Ordering::Relaxed) % 4;
    std::thread::spawn(move || {
        #[cfg(windows)]
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            );
        }

        let (primary_id, title, body) = match (idx, is_en) {
            (0, true) => (
                "electron.app.Antigravity",
                "Antigravity",
                "Settings and native app icons are ready!",
            ),
            (0, false) => (
                "electron.app.Antigravity",
                "Antigravity",
                "Impostazioni e icone reali delle app pronte!",
            ),
            (1, true) => (
                "com.squirrel.Discord.Discord",
                "#general · Alex",
                "Pushed the new build to main!",
            ),
            (1, false) => (
                "com.squirrel.Discord.Discord",
                "#generale · Alex",
                "Ho pushato il nuovo build su main!",
            ),
            (2, true) => (
                "Chrome",
                "Google Chrome",
                "Download finished without errors",
            ),
            (2, false) => (
                "Chrome",
                "Google Chrome",
                "Download completato senza errori",
            ),
            (_, true) => (
                "MSTeams_8wekyb3d8bbwe!MSTeams",
                "Microsoft Teams",
                "Sync meeting starting in 5 minutes",
            ),
            (_, false) => (
                "MSTeams_8wekyb3d8bbwe!MSTeams",
                "Microsoft Teams",
                "Riunione di sync tra 5 minuti",
            ),
        };

        let (app_name, app_key, accent_color) = resolve_app_identity(primary_id);
        let app_icon_data_url = extract_windows_app_icon(primary_id);

        let notif = AppNotification {
            id: now_ms() as i64,
            app_name,
            app_key,
            app_id: primary_id.into(),
            title: title.into(),
            body: body.into(),
            app_icon_data_url,
            contact_image_data_url: None,
            accent_color,
            arrival_ms: now_ms(),
        };
        let _ = app.emit("app-notification", &notif);

        #[cfg(windows)]
        unsafe {
            windows::Win32::System::Com::CoUninitialize();
        }
    });
}

#[cfg(windows)]
pub fn start_notification_listener(app: AppHandle, suppress_native_banners: Arc<AtomicBool>) {
    // Dedicated ultra-fast watcher that immediately hides Windows' bottom-right toast banner
    // whenever `suppress_native_banners` is enabled, so notifications never appear twice.
    let suppress_flag = Arc::clone(&suppress_native_banners);
    std::thread::Builder::new()
        .name("toast-banner-suppressor".into())
        .spawn(move || {
            loop {
                if suppress_flag.load(Ordering::Relaxed) {
                    hide_windows_native_toast_banners();
                    std::thread::sleep(Duration::from_millis(80));
                } else {
                    std::thread::sleep(Duration::from_millis(500));
                }
            }
        })
        .ok();

    std::thread::Builder::new()
        .name("wpn-notifications".into())
        .spawn(move || {
            use rusqlite::{Connection, OpenFlags};
            use windows::Win32::System::Com::{
                CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
            };

            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }

            let Ok(local_app_data) = std::env::var("LOCALAPPDATA") else {
                unsafe { CoUninitialize() };
                return;
            };
            let db_path = PathBuf::from(local_app_data)
                .join("Microsoft")
                .join("Windows")
                .join("Notifications")
                .join("wpndatabase.db");
            let wal_path = PathBuf::from(format!("{}-wal", db_path.display()));

            let open_ro = || -> Option<Connection> {
                let conn = Connection::open_with_flags(
                    &db_path,
                    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
                )
                .ok()?;
                let _ = conn.busy_timeout(Duration::from_millis(250));
                Some(conn)
            };

            // Cache extracted app icons per PrimaryId so each app icon is extracted only once
            let mut icon_cache: HashMap<String, Option<String>> = HashMap::new();

            let mut last_seen_id: i64 = 0;
            if let Some(conn) = open_ro() {
                if let Ok(max_id) = conn.query_row(
                    "SELECT COALESCE(MAX(Id), 0) FROM Notification WHERE Type = 'toast'",
                    [],
                    |row| row.get::<_, i64>(0),
                ) {
                    last_seen_id = max_id;
                }
            }

            let mut last_sig: Option<(u64, u64)> = None;
            let mut tick: u32 = 0;

            loop {
                std::thread::sleep(Duration::from_millis(450));
                tick = tick.wrapping_add(1);

                let sig = file_change_signature(&db_path, &wal_path);
                let changed = sig != last_sig;
                if !changed && tick % 4 != 0 {
                    continue;
                }
                last_sig = sig;

                let Some(conn) = open_ro() else {
                    continue;
                };

                let Ok(mut stmt) = conn.prepare(
                    "SELECT n.Id, COALESCE(h.PrimaryId, ''), n.Payload \
                     FROM Notification n \
                     LEFT JOIN NotificationHandler h ON n.HandlerId = h.RecordId \
                     WHERE n.Type = 'toast' AND n.Id > ?1 \
                     ORDER BY n.Id ASC LIMIT 8",
                ) else {
                    continue;
                };

                let rows = stmt.query_map([last_seen_id], |row| {
                    let id: i64 = row.get(0)?;
                    let primary_id: String = row.get(1)?;
                    let payload: rusqlite::types::Value = row.get(2)?;
                    Ok((id, primary_id, payload))
                });

                let Ok(iter) = rows else {
                    continue;
                };

                for item in iter.flatten() {
                    let (id, primary_id, payload_val) = item;
                    if id > last_seen_id {
                        last_seen_id = id;
                    }

                    let payload_str = match payload_val {
                        rusqlite::types::Value::Text(s) => s,
                        rusqlite::types::Value::Blob(b) => String::from_utf8_lossy(&b).into_owned(),
                        _ => continue,
                    };

                    let texts = extract_xml_text_nodes(&payload_str);
                    if texts.is_empty() {
                        continue;
                    }

                    let (app_name, app_key, accent_color) = resolve_app_identity(&primary_id);

                    let app_icon_data_url = icon_cache
                        .entry(primary_id.clone())
                        .or_insert_with(|| extract_windows_app_icon(&primary_id))
                        .clone();

                    let contact_image_data_url = extract_toast_image_data_url(&payload_str);

                    let (title, body) = if texts.len() >= 3
                        && texts[0].eq_ignore_ascii_case(&app_name)
                    {
                        (texts[1].clone(), texts[2..].join(" · "))
                    } else if texts.len() == 2 && texts[0].eq_ignore_ascii_case(&app_name) {
                        (texts[1].clone(), String::new())
                    } else if texts.len() >= 2 {
                        (texts[0].clone(), texts[1..].join(" · "))
                    } else {
                        (texts[0].clone(), String::new())
                    };

                    if title.trim().is_empty() && body.trim().is_empty() {
                        continue;
                    }

                    let notif = AppNotification {
                        id,
                        app_name,
                        app_key,
                        app_id: primary_id,
                        title,
                        body,
                        app_icon_data_url,
                        contact_image_data_url,
                        accent_color,
                        arrival_ms: now_ms(),
                    };

                    if suppress_native_banners.load(Ordering::Relaxed) {
                        hide_windows_native_toast_banners();
                    }
                    let _ = app.emit("app-notification", &notif);
                }
            }

            #[allow(unreachable_code)]
            unsafe {
                CoUninitialize();
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_notification_listener(_app: AppHandle, _suppress_native_banners: Arc<AtomicBool>) {}

/// Hides Windows 11's native bottom-right toast popup (`Windows.UI.Core.CoreWindow`
/// titled "New notification" / "Nuova notifica") without touching Action Center,
/// registry settings, or `wpndatabase.db`.
#[cfg(windows)]
fn hide_windows_native_toast_banners() {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsWindowVisible, ShowWindow, SW_HIDE,
    };

    const CLASS_WIDE: &[u16] = &[
        b'W' as u16, b'i' as u16, b'n' as u16, b'd' as u16, b'o' as u16, b'w' as u16, b's' as u16,
        b'.' as u16, b'U' as u16, b'I' as u16, b'.' as u16, b'C' as u16, b'o' as u16, b'r' as u16,
        b'e' as u16, b'.' as u16, b'C' as u16, b'o' as u16, b'r' as u16, b'e' as u16, b'W' as u16,
        b'i' as u16, b'n' as u16, b'd' as u16, b'o' as u16, b'w' as u16, 0,
    ];

    // Covers common localized Windows 11 native toast banner window titles
    const TITLES: &[&str] = &[
        "New notification",
        "Nuova notifica",
        "New Notification",
        "Nuova Notifica",
        "Neue Benachrichtigung",
        "Nouvelle notification",
        "Nueva notificación",
        "Nova notificação",
        "Nieuwe melding",
        "Nowe powiadomienie",
    ];

    unsafe {
        for title in TITLES {
            let title_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
            if let Ok(hwnd) = FindWindowW(
                PCWSTR(CLASS_WIDE.as_ptr()),
                PCWSTR(title_wide.as_ptr()),
            ) {
                if hwnd != HWND::default() && IsWindowVisible(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
        }
    }
}

/// Extracts the real Windows icon (64x64 RGBA PNG data URL) for any installed app AUMID
/// or executable path via `SHCreateItemFromParsingName` + `IShellItemImageFactory::GetImage`.
#[cfg(windows)]
fn extract_windows_app_icon(primary_id: &str) -> Option<String> {
    if primary_id.trim().is_empty() {
        return None;
    }

    // 1. Primary path: `shell:AppsFolder\<PrimaryId>` resolves BOTH UWP/MSIX apps and Win32/Electron AUMIDs!
    let apps_folder_uri = format!("shell:AppsFolder\\{}", primary_id);
    if let Some(png) = extract_shell_item_icon(&apps_folder_uri, 64) {
        return Some(png);
    }

    // 2. If PrimaryId is already a filesystem executable path (e.g. C:\...\App.exe)
    if PathBuf::from(primary_id).exists() {
        if let Some(png) = extract_shell_item_icon(primary_id, 64) {
            return Some(png);
        }
    }

    // 3. Fallback for Electron/local apps in `%LOCALAPPDATA%\Programs\<Name>\<Name>.exe`
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let short = primary_id
            .trim_start_matches("electron.app.")
            .rsplit('.')
            .next()
            .unwrap_or(primary_id);
        let candidate = PathBuf::from(local)
            .join("Programs")
            .join(short)
            .join(format!("{}.exe", short));
        if candidate.is_file() {
            if let Some(png) = extract_shell_item_icon(&candidate.to_string_lossy(), 64) {
                return Some(png);
            }
        }
    }

    None
}

#[cfg(windows)]
fn extract_shell_item_icon(parsing_name: &str, size: i32) -> Option<String> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP};
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
        SIIGBF_RESIZETOFIT,
    };

    unsafe {
        let wide = HSTRING::from(parsing_name);
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(&wide, None).ok()?;

        let desired = SIZE { cx: size, cy: size };
        let hbitmap: HBITMAP = factory
            .GetImage(desired, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
            .or_else(|_| factory.GetImage(desired, SIIGBF_RESIZETOFIT))
            .ok()?;

        if hbitmap.0.is_null() {
            return None;
        }

        let result = hbitmap_to_png_data_url(hbitmap);
        let _ = DeleteObject(hbitmap);
        result
    }
}

#[cfg(windows)]
unsafe fn hbitmap_to_png_data_url(
    hbitmap: windows::Win32::Graphics::Gdi::HBITMAP,
) -> Option<String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS,
    };

    let mut bmp = BITMAP::default();
    let got = GetObjectW(
        hbitmap,
        std::mem::size_of::<BITMAP>() as i32,
        Some(&mut bmp as *mut _ as *mut core::ffi::c_void),
    );
    if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
        return None;
    }

    let w = bmp.bmWidth as u32;
    let h = bmp.bmHeight as u32;

    let mut bi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // Top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut bgra = vec![0u8; (w * h * 4) as usize];
    let hdc = GetDC(HWND::default());
    let scanlines = GetDIBits(
        hdc,
        hbitmap,
        0,
        h,
        Some(bgra.as_mut_ptr() as *mut core::ffi::c_void),
        &mut bi,
        DIB_RGB_COLORS,
    );
    let _ = ReleaseDC(HWND::default(), hdc);

    if scanlines == 0 {
        return None;
    }

    // Check if alpha channel is completely zero (some legacy icons have 0 alpha)
    let has_alpha = bgra.chunks_exact(4).any(|px| px[3] != 0);

    // Convert BGRA -> RGBA (and un-premultiply if needed)
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for (src, dst) in bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4)) {
        let a = if has_alpha { src[3] } else { 255 };
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = a;
    }

    let img = image::RgbaImage::from_raw(w, h, rgba)?;
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut out, image::ImageFormat::Png)
        .ok()?;

    Some(format!(
        "data:image/png;base64,{}",
        BASE64.encode(out.into_inner())
    ))
}

#[cfg(not(windows))]
fn extract_windows_app_icon(_primary_id: &str) -> Option<String> {
    None
}

/// Brings an already-open window of the notification's app to the foreground,
/// or activates/launches it via `explorer.exe shell:AppsFolder\<app_id>`.
#[cfg(windows)]
pub fn open_notification_app(app_id: &str, app_name: &str) {
    let id = app_id.trim();
    let name = app_name.trim();
    if id.is_empty() && name.is_empty() {
        return;
    }

    // 1. Try focusing an existing visible top-level window matching the app
    if focus_running_app_window(id, name) {
        return;
    }

    // 2. Activate or launch via Windows Shell AppsFolder (works for UWP, MSIX & registered Win32 AUMIDs)
    if !id.is_empty() && !id.eq_ignore_ascii_case("timer") {
        let shell_target = format!("shell:AppsFolder\\{}", id);
        if std::process::Command::new("explorer.exe")
            .arg(&shell_target)
            .spawn()
            .is_ok()
        {
            return;
        }
    }

    // 3. Fallback: direct exe path if app_id is a file path
    if PathBuf::from(id).is_file() {
        let _ = std::process::Command::new(id).spawn();
    }
}

#[cfg(not(windows))]
pub fn open_notification_app(_app_id: &str, _app_name: &str) {}

#[cfg(windows)]
fn focus_running_app_window(app_id: &str, app_name: &str) -> bool {
    use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };

    // Build lowercase match needles (exe stem & app display name)
    let mut needles: Vec<String> = Vec::new();
    let add_needle = |list: &mut Vec<String>, s: &str| {
        let cleaned = s
            .trim()
            .to_lowercase()
            .replace("microsoft ", "")
            .replace("google ", "");
        if cleaned.len() >= 3 && !list.contains(&cleaned) {
            list.push(cleaned);
        }
    };

    add_needle(&mut needles, app_name);
    let lower_id = app_id.to_lowercase();
    if lower_id.contains("antigravity") {
        add_needle(&mut needles, "antigravity");
    } else if lower_id.contains("discord") {
        add_needle(&mut needles, "discord");
    } else if lower_id.contains("whatsapp") {
        add_needle(&mut needles, "whatsapp");
    } else if lower_id.contains("telegram") {
        add_needle(&mut needles, "telegram");
    } else if lower_id.contains("chrome") {
        add_needle(&mut needles, "chrome");
    } else if lower_id.contains("msedge") || lower_id.contains("edge") {
        add_needle(&mut needles, "msedge");
    } else if lower_id.contains("teams") {
        add_needle(&mut needles, "ms-teams");
        add_needle(&mut needles, "teams");
    } else if lower_id.contains("spotify") {
        add_needle(&mut needles, "spotify");
    } else if lower_id.contains("vscode") || lower_id.contains("visual studio code") {
        add_needle(&mut needles, "code");
    } else if lower_id.contains("slack") {
        add_needle(&mut needles, "slack");
    } else if lower_id.contains("outlook") {
        add_needle(&mut needles, "olk");
        add_needle(&mut needles, "outlook");
    } else if lower_id.contains("rustyfiles") {
        add_needle(&mut needles, "rustyfiles");
    }

    if needles.is_empty() {
        return false;
    }

    struct SearchCtx {
        needles: Vec<String>,
        found: Option<HWND>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut SearchCtx);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }

        let mut title_buf = [0u16; 256];
        let tlen = GetWindowTextW(hwnd, &mut title_buf);
        if tlen == 0 {
            return BOOL(1);
        }
        let title = String::from_utf16_lossy(&title_buf[..tlen as usize]).to_lowercase();
        if title == "cool widgets" {
            return BOOL(1);
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return BOOL(1);
        }

        let mut exe_stem = String::new();
        if let Ok(proc_handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut path_buf = [0u16; 520];
            let mut size = path_buf.len() as u32;
            if QueryFullProcessImageNameW(
                proc_handle,
                PROCESS_NAME_FORMAT(0),
                windows::core::PWSTR(path_buf.as_mut_ptr()),
                &mut size,
            )
            .is_ok()
                && size > 0
            {
                let full = String::from_utf16_lossy(&path_buf[..size as usize]);
                if let Some(stem) = PathBuf::from(&full)
                    .file_stem()
                    .and_then(|s| s.to_str())
                {
                    exe_stem = stem.to_lowercase();
                }
            }
            let _ = CloseHandle(proc_handle);
        }

        let matched = ctx.needles.iter().any(|n| {
            (!exe_stem.is_empty() && (exe_stem == *n || exe_stem.contains(n.as_str())))
                || title.contains(n.as_str())
        });

        if matched {
            ctx.found = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }

    let mut ctx = SearchCtx {
        needles,
        found: None,
    };

    unsafe {
        let _ = EnumWindows(
            Some(enum_proc),
            LPARAM(&mut ctx as *mut SearchCtx as isize),
        );

        if let Some(hwnd) = ctx.found {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            let _ = SetForegroundWindow(hwnd);
            return true;
        }
    }

    false
}

#[cfg(windows)]
fn file_change_signature(db: &PathBuf, wal: &PathBuf) -> Option<(u64, u64)> {
    let f = |p: &PathBuf| -> u64 {
        let Ok(m) = std::fs::metadata(p) else {
            return 0;
        };
        let t = m
            .modified()
            .ok()
            .and_then(|st| st.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        t ^ m.len().wrapping_mul(31)
    };
    Some((f(db), f(wal)))
}

#[cfg(windows)]
fn extract_toast_image_data_url(xml: &str) -> Option<String> {
    let mut rest = xml;
    let mut fallback_src: Option<String> = None;

    while let Some(idx) = rest.find("<image") {
        let after = &rest[idx + 6..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..end];
        rest = &after[end + 1..];

        if let Some(src) = extract_xml_attr(tag, "src") {
            let decoded = decode_xml_entities(&src);
            let is_logo = tag.to_lowercase().contains("applogooverride");
            if is_logo {
                if let Some(url) = load_local_icon_data_url(&decoded) {
                    return Some(url);
                }
            } else if fallback_src.is_none() {
                fallback_src = Some(decoded);
            }
        }
    }

    fallback_src.and_then(|s| load_local_icon_data_url(&s))
}

#[cfg(windows)]
fn extract_xml_attr(tag: &str, attr: &str) -> Option<String> {
    let pattern = format!("{}=\"", attr);
    let pos = tag.find(&pattern)?;
    let val_start = &tag[pos + pattern.len()..];
    let val_end = val_start.find('"')?;
    Some(val_start[..val_end].to_string())
}

#[cfg(windows)]
fn load_local_icon_data_url(raw_src: &str) -> Option<String> {
    let trimmed = raw_src.trim();
    let path_str = if let Some(stripped) = trimmed.strip_prefix("file:///") {
        stripped.replace("%20", " ").replace('/', "\\")
    } else if let Some(stripped) = trimmed.strip_prefix("file://") {
        stripped.replace("%20", " ").replace('/', "\\")
    } else if trimmed.len() > 2 && trimmed.as_bytes()[1] == b':' {
        trimmed.to_string()
    } else {
        return None;
    };

    let path = PathBuf::from(&path_str);
    let meta = std::fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > 4_000_000 {
        return None;
    }

    let bytes = std::fs::read(&path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    let thumb = img.thumbnail(72, 72);
    let mut out = std::io::Cursor::new(Vec::new());
    thumb.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        BASE64.encode(out.into_inner())
    ))
}

#[cfg(windows)]
fn extract_xml_text_nodes(xml: &str) -> Vec<String> {
    let mut results = Vec::new();
    let mut rest = xml;

    while let Some(start) = rest.find("<text") {
        let after_tag = &rest[start + 5..];
        let next_ch = after_tag.chars().next();
        if !matches!(
            next_ch,
            Some('>') | Some(' ') | Some('\t') | Some('\n') | Some('\r') | Some('/')
        ) {
            rest = after_tag;
            continue;
        }
        let Some(gt) = after_tag.find('>') else {
            break;
        };
        if gt > 0 && after_tag.as_bytes()[gt - 1] == b'/' {
            rest = &after_tag[gt + 1..];
            continue;
        }
        let content_start = &after_tag[gt + 1..];
        let Some(end) = content_start.find("</text>") else {
            break;
        };
        let raw = content_start[..end].trim();
        let decoded = decode_xml_entities(raw);
        let clean = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
        if !clean.is_empty() {
            results.push(clean);
        }
        rest = &content_start[end + 7..];
    }

    results
}

#[cfg(windows)]
fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#10;", " ")
        .replace("&#13;", " ")
}

fn resolve_app_identity(primary_id: &str) -> (String, String, [u8; 3]) {
    let lower = primary_id.to_lowercase();

    if lower.contains("whatsapp") {
        return ("WhatsApp".into(), "whatsapp".into(), [37, 211, 102]);
    }
    if lower.contains("discord") {
        return ("Discord".into(), "discord".into(), [88, 101, 242]);
    }
    if lower.contains("telegram") {
        return ("Telegram".into(), "telegram".into(), [42, 171, 238]);
    }
    if lower.contains("gmail") {
        return ("Gmail".into(), "gmail".into(), [234, 67, 53]);
    }
    if lower.contains("outlook") || lower.contains("windowscommunicationsapps") {
        return ("Mail".into(), "mail".into(), [14, 165, 233]);
    }
    if lower.contains("teams") {
        return ("Teams".into(), "teams".into(), [110, 114, 240]);
    }
    if lower.contains("slack") {
        return ("Slack".into(), "slack".into(), [236, 72, 153]);
    }
    if lower.contains("chrome") {
        return ("Chrome".into(), "chrome".into(), [66, 133, 244]);
    }
    if lower.contains("msedge") || lower.contains("edge") {
        return ("Edge".into(), "edge".into(), [56, 189, 248]);
    }
    if lower.contains("firefox") {
        return ("Firefox".into(), "firefox".into(), [251, 146, 60]);
    }
    if lower.contains("spotify") {
        return ("Spotify".into(), "spotify".into(), [30, 215, 96]);
    }
    if lower.contains("antigravity") {
        return ("Antigravity".into(), "antigravity".into(), [56, 189, 248]);
    }
    if lower.contains("vscode") || lower.contains("visual studio code") {
        return ("VS Code".into(), "vscode".into(), [59, 130, 246]);
    }
    if lower.contains("instagram") {
        return ("Instagram".into(), "instagram".into(), [244, 114, 182]);
    }
    if lower.contains("quickshare") || lower.contains("nearby") {
        return ("Quick Share".into(), "quickshare".into(), [66, 133, 244]);
    }
    if lower.contains("rustyfiles") {
        return ("RustyFiles".into(), "rustyfiles".into(), [249, 115, 22]);
    }
    if lower.contains("security")
        || lower.contains("windows.systemtoast")
        || lower.contains("explorer")
    {
        return ("Windows".into(), "windows".into(), [96, 165, 250]);
    }

    let cleaned = primary_id
        .rsplit('\\')
        .next()
        .unwrap_or(primary_id)
        .split('!')
        .next()
        .unwrap_or(primary_id)
        .split('_')
        .next()
        .unwrap_or(primary_id)
        .trim_start_matches("electron.app.")
        .trim_start_matches("com.squirrel.")
        .trim_start_matches("Microsoft.")
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE");

    let pretty = cleaned.rsplit('.').next().unwrap_or(cleaned).trim();
    let name = if pretty.is_empty() {
        "Notifica".to_string()
    } else {
        pretty.to_string()
    };

    (name, "generic".into(), [148, 197, 255])
}
