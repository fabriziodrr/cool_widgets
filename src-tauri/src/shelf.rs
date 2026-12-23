use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex,
};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

const MAX_SHELF_ITEMS: usize = 20;
const CF_HDROP: u32 = 15;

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
        self.items.lock().map(|g| g.clone()).unwrap_or_default()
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
        let owner_hwnd = app
            .get_webview_window("island")
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as isize)
            .unwrap_or(0);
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
        let owner_hwnd = app
            .get_webview_window("island")
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as isize)
            .unwrap_or(0);
        write_files_hdrop_clipboard(owner_hwnd, &paths)
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(windows)]
pub fn open_path_in_os(path: &PathBuf) {
    if path.exists() {
        let _ = std::process::Command::new("explorer.exe")
            .arg(path)
            .spawn();
    }
}

#[cfg(not(windows))]
pub fn open_path_in_os(_path: &PathBuf) {}

#[cfg(windows)]
pub fn reveal_in_explorer(path: &PathBuf) {
    if path.exists() {
        let _ = std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .spawn();
    }
}

#[cfg(not(windows))]
pub fn reveal_in_explorer(_path: &PathBuf) {}

/// Writes one or more real file paths to the Windows clipboard as `CF_HDROP`
/// (`DROPFILES` header + double-null-terminated UTF-16 path list) so `Ctrl+V`
/// pastes the actual file(s) in Explorer, Discord, WhatsApp, Gmail, Outlook, etc.
#[cfg(windows)]
fn write_files_hdrop_clipboard(owner_hwnd_raw: isize, paths: &[PathBuf]) -> bool {
    use std::time::Duration;
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND, POINT};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::UI::Shell::DROPFILES;

    let mut wide_paths: Vec<u16> = Vec::new();
    for p in paths {
        wide_paths.extend(p.to_string_lossy().encode_utf16());
        wide_paths.push(0);
    }
    wide_paths.push(0); // Double null terminator

    let header_size = std::mem::size_of::<DROPFILES>();
    let total_bytes = header_size + wide_paths.len() * std::mem::size_of::<u16>();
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
            let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, total_bytes) else {
                return false;
            };
            let ptr = GlobalLock(hmem) as *mut u8;
            if ptr.is_null() {
                let _ = GlobalFree(hmem);
                return false;
            }

            let df = DROPFILES {
                pFiles: header_size as u32,
                pt: POINT { x: 0, y: 0 },
                fNC: false.into(),
                fWide: true.into(),
            };
            std::ptr::write(ptr as *mut DROPFILES, df);
            std::ptr::copy_nonoverlapping(
                wide_paths.as_ptr() as *const u8,
                ptr.add(header_size),
                wide_paths.len() * std::mem::size_of::<u16>(),
            );

            let _ = GlobalUnlock(hmem);

            if SetClipboardData(CF_HDROP, HANDLE(hmem.0)).is_err() {
                let _ = GlobalFree(hmem);
                return false;
            }
            true
        })();

        let _ = CloseClipboard();
        ok
    }
}

#[cfg(not(windows))]
fn write_files_hdrop_clipboard(_owner_hwnd_raw: isize, _paths: &[PathBuf]) -> bool {
    false
}
