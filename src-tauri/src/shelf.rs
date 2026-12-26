use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(windows)]
use tauri::Manager;
use tauri::{AppHandle, Emitter};

const MAX_SHELF_ITEMS: usize = 20;
#[cfg(windows)]
const CF_HDROP: u32 = 15;
#[cfg(windows)]
const DROPEFFECT_COPY_VAL: u32 = 1;
#[cfg(windows)]
const DROPEFFECT_LINK_VAL: u32 = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShelfItem {
    pub id: u64,
    pub path: String,
    pub name: String,
    pub ext: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub added_at_ms: u64,
}

pub struct FileShelfState {
    items: Arc<Mutex<Vec<ShelfItem>>>,
    next_id: AtomicU64,
}

impl FileShelfState {
    pub fn new() -> Self {
        Self {
            items: Arc::new(Mutex::new(Vec::new())),
            next_id: AtomicU64::new(1),
        }
    }

    pub fn get_items(&self) -> Vec<ShelfItem> {
        let Ok(mut guard) = self.items.lock() else {
            return Vec::new();
        };
        // Prune files/folders that no longer exist on disk
        guard.retain(|i| PathBuf::from(&i.path).exists());
        guard.clone()
    }

    pub fn get_valid_paths(&self) -> Vec<PathBuf> {
        self.items
            .lock()
            .ok()
            .map(|g| {
                g.iter()
                    .map(|i| PathBuf::from(&i.path))
                    .filter(|p| p.exists())
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn add_paths(&self, app: &AppHandle, paths: &[PathBuf]) -> usize {
        let Ok(mut guard) = self.items.lock() else {
            return 0;
        };

        let mut added = 0usize;
        for p in paths {
            if !p.exists() {
                continue;
            }
            let path_str = p.to_string_lossy().into_owned();
            // Deduplicate by exact path (move to top if already parked)
            if let Some(pos) = guard
                .iter()
                .position(|i| i.path.eq_ignore_ascii_case(&path_str))
            {
                let mut existing = guard.remove(pos);
                existing.added_at_ms = now_ms();
                guard.insert(0, existing);
                added += 1;
                continue;
            }

            let meta = std::fs::metadata(p).ok();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size_bytes = if is_dir {
                0
            } else {
                meta.as_ref().map(|m| m.len()).unwrap_or(0)
            };
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path_str.clone());
            let ext = if is_dir {
                "dir".into()
            } else {
                p.extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default()
            };

            let id = self.next_id.fetch_add(1, Ordering::Relaxed);
            guard.insert(
                0,
                ShelfItem {
                    id,
                    path: path_str,
                    name,
                    ext,
                    is_dir,
                    size_bytes,
                    added_at_ms: now_ms(),
                },
            );
            added += 1;
        }

        if guard.len() > MAX_SHELF_ITEMS {
            guard.truncate(MAX_SHELF_ITEMS);
        }

        let _ = app.emit("shelf-items", guard.clone());
        added
    }

    pub fn remove_item(&self, app: &AppHandle, id: u64) {
        if let Ok(mut guard) = self.items.lock() {
            guard.retain(|i| i.id != id);
            let _ = app.emit("shelf-items", guard.clone());
        }
    }

    pub fn clear(&self, app: &AppHandle) {
        if let Ok(mut guard) = self.items.lock() {
            guard.clear();
            let _ = app.emit("shelf-items", guard.clone());
        }
    }

    pub fn get_path(&self, id: u64) -> Option<PathBuf> {
        self.items
            .lock()
            .ok()
            .and_then(|g| g.iter().find(|i| i.id == id).map(|i| PathBuf::from(&i.path)))
    }

    pub fn copy_file_to_clipboard(&self, app: &AppHandle, id: u64) -> bool {
        let Some(path) = self.get_path(id) else {
            return false;
        };
        if !path.exists() {
            return false;
        }
        let owner_hwnd = island_hwnd_raw(app);
        write_files_hdrop_clipboard(owner_hwnd, &[path])
    }

    pub fn copy_all_to_clipboard(&self, app: &AppHandle) -> bool {
        let paths: Vec<PathBuf> = self
            .items
            .lock()
            .ok()
            .map(|g| {
                g.iter()
                    .map(|i| PathBuf::from(&i.path))
                    .filter(|p| p.exists())
                    .collect()
            })
            .unwrap_or_default();
        if paths.is_empty() {
            return false;
        }
        let owner_hwnd = island_hwnd_raw(app);
        write_files_hdrop_clipboard(owner_hwnd, &paths)
    }
}

#[cfg(windows)]
fn island_hwnd_raw(app: &AppHandle) -> isize {
    app.get_webview_window("island")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0)
}

#[cfg(not(windows))]
fn island_hwnd_raw(_app: &AppHandle) -> isize {
    0
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(windows)]
fn parse_exe_from_command(cmd: &str) -> Option<PathBuf> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    let exe_str = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next()?
    } else {
        trimmed.split_whitespace().next()?
    };
    let path = PathBuf::from(exe_str);
    path.is_file().then_some(path)
}

#[cfg(windows)]
fn read_hkcu_default_string(subkey: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
        REG_VALUE_TYPE,
    };

    let subkey_w: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey_w.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return None;
        }
        let mut val_type = REG_VALUE_TYPE(0);
        let mut byte_len: u32 = 0;
        let query_ok = RegQueryValueExW(
            hkey,
            PCWSTR::null(),
            None,
            Some(&mut val_type),
            None,
            Some(&mut byte_len),
        )
        .is_ok();
        if !query_ok || byte_len < 2 || val_type != REG_SZ {
            let _ = RegCloseKey(hkey);
            return None;
        }
        let mut buf = vec![0u16; (byte_len as usize).div_ceil(2)];
        let read_ok = RegQueryValueExW(
            hkey,
            PCWSTR::null(),
            None,
            Some(&mut val_type),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut byte_len),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if !read_ok {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }
}

/// Finds `rustyfiles.exe` — first checking the Windows default file manager registration
/// (`HKCU\Software\Classes\Directory\shell\open\command` & `Folder\shell\open\command`),
/// then falling back to standard RustyFiles install locations (Velopack / Scoop / Program Files).
#[cfg(windows)]
pub fn find_rustyfiles_exe() -> Option<PathBuf> {
    for key in [
        r"Software\Classes\Directory\shell\open\command",
        r"Software\Classes\Folder\shell\open\command",
    ] {
        if let Some(cmd) = read_hkcu_default_string(key) {
            if let Some(exe) = parse_exe_from_command(&cmd) {
                if exe.to_string_lossy().to_lowercase().contains("rustyfiles") {
                    return Some(exe);
                }
            }
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(&local).join("rustyfiles");
        candidates.push(base.join("current").join("rustyfiles.exe"));
        candidates.push(base.join("rustyfiles.exe"));
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        candidates.push(
            PathBuf::from(profile)
                .join("scoop")
                .join("apps")
                .join("rustyfiles")
                .join("current")
                .join("rustyfiles.exe"),
        );
    }
    candidates.push(PathBuf::from(r"C:\Program Files\rustyfiles\rustyfiles.exe"));

    candidates.into_iter().find(|p| p.is_file())
}

#[cfg(windows)]
pub fn open_path_in_os(path: &PathBuf) {
    if !path.exists() {
        return;
    }

    if path.is_dir() {
        if let Some(rf) = find_rustyfiles_exe() {
            if std::process::Command::new(rf).arg(path).spawn().is_ok() {
                return;
            }
        }
    } else {
        use windows::core::{w, PCWSTR};
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let path_w: Vec<u16> = path
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let res = unsafe {
            ShellExecuteW(
                HWND::default(),
                w!("open"),
                PCWSTR(path_w.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res.0 as isize) > 32 {
            return;
        }
    }

    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
}

#[cfg(target_os = "macos")]
pub fn open_path_in_os(path: &PathBuf) {
    if path.exists() {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
}

#[cfg(target_os = "linux")]
pub fn open_path_in_os(path: &PathBuf) {
    if path.exists() {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

/// Reveals `path` selected inside its parent folder — opening in RustyFiles (`/select,<path>`)
/// whenever RustyFiles is registered or installed, falling back to `explorer.exe`.
#[cfg(windows)]
pub fn reveal_in_explorer(path: &PathBuf) {
    if !path.exists() {
        return;
    }

    let select_arg = format!("/select,{}", path.display());
    if let Some(rf) = find_rustyfiles_exe() {
        if std::process::Command::new(rf).arg(&select_arg).spawn().is_ok() {
            return;
        }
    }

    let _ = std::process::Command::new("explorer.exe")
        .arg(&select_arg)
        .spawn();
}

#[cfg(target_os = "macos")]
pub fn reveal_in_explorer(path: &PathBuf) {
    if path.exists() {
        let _ = std::process::Command::new("open")
            .args(["-R", &path.to_string_lossy()])
            .spawn();
    }
}

#[cfg(target_os = "linux")]
pub fn reveal_in_explorer(path: &PathBuf) {
    if !path.exists() {
        return;
    }
    let uri = format!("file://{}", path.to_string_lossy());
    let dbus_ok = std::process::Command::new("dbus-send")
        .args([
            "--session",
            "--dest=org.freedesktop.FileManager1",
            "--type=method_call",
            "/org/freedesktop/FileManager1",
            "org.freedesktop.FileManager1.ShowItems",
            &format!("array:string:{}", uri),
            "string:",
        ])
        .spawn()
        .is_ok();
    if !dbus_ok {
        let dir = if path.is_dir() {
            path.as_path()
        } else {
            path.parent().unwrap_or(path.as_path())
        };
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
}

#[cfg(windows)]
unsafe fn alloc_clipboard_bytes(
    bytes: &[u8],
) -> Option<windows::Win32::Foundation::HGLOBAL> {
    use windows::Win32::Foundation::GlobalFree;
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).ok()?;
    let ptr = GlobalLock(hmem) as *mut u8;
    if ptr.is_null() {
        let _ = GlobalFree(hmem);
        return None;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
    let _ = GlobalUnlock(hmem);
    Some(hmem)
}

/// Writes one or more real file paths to the Windows clipboard as `CF_HDROP`
/// + `"Preferred DropEffect"` (`DROPEFFECT_COPY | DROPEFFECT_LINK`) + `"FileNameW"`
/// so `Ctrl+V` pastes cleanly into RustyFiles, File Explorer, Discord, Mail, etc.
#[cfg(windows)]
fn write_files_hdrop_clipboard(owner_hwnd_raw: isize, paths: &[PathBuf]) -> bool {
    use std::time::Duration;
    use windows::core::w;
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND, POINT};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::UI::Shell::DROPFILES;

    let mut wide_paths: Vec<u16> = Vec::new();
    for p in paths {
        wide_paths.extend(p.to_string_lossy().encode_utf16());
        wide_paths.push(0);
    }
    wide_paths.push(0); // Double null terminator

    let header_size = std::mem::size_of::<DROPFILES>();
    let df = DROPFILES {
        pFiles: header_size as u32,
        pt: POINT { x: 0, y: 0 },
        fNC: false.into(),
        fWide: true.into(),
    };
    let mut hdrop_bytes = Vec::with_capacity(header_size + wide_paths.len() * 2);
    hdrop_bytes.extend_from_slice(unsafe {
        std::slice::from_raw_parts(&df as *const _ as *const u8, header_size)
    });
    for c in &wide_paths {
        hdrop_bytes.extend_from_slice(&c.to_le_bytes());
    }

    let owner_hwnd = HWND(owner_hwnd_raw as *mut core::ffi::c_void);

    unsafe {
        let mut opened = false;
        for _ in 0..6 {
            if OpenClipboard(owner_hwnd).is_ok() {
                opened = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        if !opened {
            return false;
        }

        let ok = (|| -> bool {
            if EmptyClipboard().is_err() {
                return false;
            }
            let Some(hmem) = alloc_clipboard_bytes(&hdrop_bytes) else {
                return false;
            };
            if SetClipboardData(CF_HDROP, HANDLE(hmem.0)).is_err() {
                let _ = GlobalFree(hmem);
                return false;
            }

            // Standard Explorer / RustyFiles copy effect (copy + paste-shortcut allowed)
            let drop_effect = (DROPEFFECT_COPY_VAL | DROPEFFECT_LINK_VAL).to_le_bytes();
            let pref_fmt = RegisterClipboardFormatW(w!("Preferred DropEffect"));
            if pref_fmt != 0 {
                if let Some(heff) = alloc_clipboard_bytes(&drop_effect) {
                    if SetClipboardData(pref_fmt, HANDLE(heff.0)).is_err() {
                        let _ = GlobalFree(heff);
                    }
                }
            }

            // Single-file FileNameW for native Windows apps that inspect it
            if paths.len() == 1 {
                let fn_fmt = RegisterClipboardFormatW(w!("FileNameW"));
                if fn_fmt != 0 {
                    let filename_bytes = &hdrop_bytes[header_size..hdrop_bytes.len() - 2];
                    if let Some(hfn) = alloc_clipboard_bytes(filename_bytes) {
                        if SetClipboardData(fn_fmt, HANDLE(hfn.0)).is_err() {
                            let _ = GlobalFree(hfn);
                        }
                    }
                }
            }

            true
        })();

        let _ = CloseClipboard();
        ok
    }
}

#[cfg(target_os = "macos")]
fn write_files_hdrop_clipboard(_owner_hwnd_raw: isize, paths: &[PathBuf]) -> bool {
    if paths.is_empty() {
        return false;
    }

    // Use JXA (JavaScript for Automation) + NSPasteboard to copy ALL file URLs (not just the first)
    let jxa = r#"
ObjC.import('AppKit');
function run(argv) {
  var pb = $.NSPasteboard.generalPasteboard;
  pb.clearContents();
  var urls = $.NSMutableArray.alloc.init;
  for (var i = 0; i < argv.length; i++) {
    urls.addObject($.NSURL.fileURLWithPath(argv[i]));
  }
  return pb.writeObjects(urls) ? "1" : "0";
}
"#;
    let mut cmd = std::process::Command::new("osascript");
    cmd.args(["-l", "JavaScript", "-e", jxa]);
    for p in paths {
        cmd.arg(p);
    }
    if let Ok(out) = cmd.output() {
        if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "1" {
            return true;
        }
    }

    // Fallback for single file via classic AppleScript
    let Some(first) = paths.first() else {
        return false;
    };
    let escaped = first.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!("set the clipboard to (POSIX file \"{}\")", escaped);
    std::process::Command::new("osascript")
        .args(["-e", &script])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn write_files_hdrop_clipboard(_owner_hwnd_raw: isize, paths: &[PathBuf]) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let uris: String = paths
        .iter()
        .map(|p| format!("file://{}\r\n", p.to_string_lossy()))
        .collect();

    // Try Wayland wl-copy first, then X11 xclip
    for (bin, args) in [
        ("wl-copy", vec!["--type", "text/uri-list"]),
        ("xclip", vec!["-selection", "clipboard", "-t", "text/uri-list"]),
    ] {
        if let Ok(mut child) = Command::new(bin)
            .args(&args)
            .stdin(Stdio::piped())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(uris.as_bytes());
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return true;
            }
        }
    }
    false
}

/// Starts a native Windows Shell OLE drag (`SHDoDragDrop`) from the File Shelf so users
/// can drag parked files directly into RustyFiles, File Explorer, Desktop, Discord, or browsers.
/// Uses `DROPEFFECT_COPY | DROPEFFECT_LINK` so originals are never unexpectedly moved.
#[cfg(windows)]
pub fn start_drag_out(app: AppHandle, paths: Vec<PathBuf>, is_dragging_out: Arc<AtomicBool>) {
    let valid: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists()).collect();
    if valid.is_empty() {
        return;
    }

    if is_dragging_out.swap(true, Ordering::SeqCst) {
        return;
    }

    let owner_hwnd_raw = app
        .get_webview_window("island")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);

    std::thread::Builder::new()
        .name("shelf-ole-drag".into())
        .spawn(move || {
            let _ = run_ole_drag_sta(owner_hwnd_raw, &valid);
            // Brief grace period before re-enabling drop-in so the release event cannot bounce back
            std::thread::sleep(std::time::Duration::from_millis(120));
            is_dragging_out.store(false, Ordering::SeqCst);
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_drag_out(_app: AppHandle, _paths: Vec<PathBuf>, _is_dragging_out: Arc<AtomicBool>) {}

#[cfg(windows)]
fn run_ole_drag_sta(owner_hwnd_raw: isize, paths: &[PathBuf]) -> Result<(), ()> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoTaskMemFree, IDataObject};
    use windows::Win32::System::Ole::{
        OleInitialize, OleUninitialize, DROPEFFECT_COPY, DROPEFFECT_LINK,
    };
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, GetKeyboardState, SetKeyboardState, VK_CONTROL, VK_LBUTTON, VK_MENU,
        VK_RBUTTON, VK_SHIFT,
    };
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        BHID_DataObject, ILFindLastID, IShellItemArray, SHCreateDataObject,
        SHCreateShellItemArrayFromIDLists, SHDoDragDrop, SHParseDisplayName,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, GetWindowThreadProcessId, SM_SWAPBUTTON,
    };

    struct Pidl(*mut ITEMIDLIST);
    impl Drop for Pidl {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CoTaskMemFree(Some(self.0 as *const _)) };
            }
        }
    }

    fn parse_pidl(p: &Path) -> Option<Pidl> {
        let w: Vec<u16> = p
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut pidl: *mut ITEMIDLIST = std::ptr::null_mut();
        unsafe { SHParseDisplayName(PCWSTR(w.as_ptr()), None, &mut pidl, 0, None).ok()? };
        (!pidl.is_null()).then_some(Pidl(pidl))
    }

    unsafe {
        if OleInitialize(None).is_err() {
            return Err(());
        }

        let result = (|| -> Result<(), ()> {
            // Confirm a mouse button is still physically held before entering modal drag loop
            let ldown = (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0;
            let rdown = (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0;
            if !ldown && !rdown {
                return Ok(());
            }

            // Build standard Shell IDataObject (handles CF_HDROP, Shell IDList Array, drag image)
            let parent = paths[0].parent();
            let same_parent = parent.is_some() && paths.iter().all(|p| p.parent() == parent);

            let data_obj: IDataObject = if same_parent {
                let parent_pidl = parse_pidl(parent.unwrap()).ok_or(())?;
                let mut full_pidls: Vec<Pidl> = Vec::with_capacity(paths.len());
                for p in paths {
                    if let Some(pidl) = parse_pidl(p) {
                        full_pidls.push(pidl);
                    }
                }
                if full_pidls.is_empty() {
                    return Err(());
                }
                let children: Vec<*const ITEMIDLIST> = full_pidls
                    .iter()
                    .map(|p| ILFindLastID(p.0) as *const _)
                    .collect();
                SHCreateDataObject(Some(parent_pidl.0), Some(&children), None).map_err(|_| ())?
            } else {
                let mut full_pidls: Vec<Pidl> = Vec::with_capacity(paths.len());
                for p in paths {
                    if let Some(pidl) = parse_pidl(p) {
                        full_pidls.push(pidl);
                    }
                }
                if full_pidls.is_empty() {
                    return Err(());
                }
                let raw: Vec<*const ITEMIDLIST> =
                    full_pidls.iter().map(|p| p.0 as *const _).collect();
                let array: IShellItemArray =
                    SHCreateShellItemArrayFromIDLists(&raw).map_err(|_| ())?;
                array.BindToHandler(None, &BHID_DataObject).map_err(|_| ())?
            };

            let owner = HWND(owner_hwnd_raw as *mut core::ffi::c_void);
            let ui_thread = if owner_hwnd_raw != 0 {
                GetWindowThreadProcessId(owner, None)
            } else {
                0
            };
            let me = GetCurrentThreadId();
            let attached =
                ui_thread != 0 && ui_thread != me && AttachThreadInput(me, ui_thread, true).as_bool();

            // Sync physical button state into this thread's key state after AttachThreadInput
            let mut key_state = [0u8; 256];
            if GetKeyboardState(&mut key_state).is_ok() {
                let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
                for vk in [
                    VK_LBUTTON.0,
                    VK_RBUTTON.0,
                    VK_CONTROL.0,
                    VK_SHIFT.0,
                    VK_MENU.0,
                ] {
                    let phys = if !swapped {
                        vk
                    } else if vk == VK_LBUTTON.0 {
                        VK_RBUTTON.0
                    } else if vk == VK_RBUTTON.0 {
                        VK_LBUTTON.0
                    } else {
                        vk
                    };
                    let held = (GetAsyncKeyState(phys as i32) as u16 & 0x8000) != 0;
                    key_state[vk as usize] =
                        (key_state[vk as usize] & !0x80) | if held { 0x80 } else { 0 };
                }
                let _ = SetKeyboardState(&key_state);
            }

            let _ = SHDoDragDrop(
                owner,
                &data_obj,
                None,
                DROPEFFECT_COPY | DROPEFFECT_LINK,
            );

            if attached {
                let _ = AttachThreadInput(me, ui_thread, false);
            }
            Ok(())
        })();

        OleUninitialize();
        result
    }
}
