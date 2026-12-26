use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
#[cfg(windows)]
use tauri::Manager;
use tauri::{AppHandle, Emitter};

const MAX_HISTORY_ITEMS: usize = 25;
const MAX_TEXT_BYTES: usize = 64 * 1024;
#[cfg(windows)]
const CF_UNICODETEXT: u32 = 13;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardEntry {
    pub id: u64,
    pub text: String,
    pub preview: String,
    pub char_count: usize,
    pub copied_at_ms: u64,
}

pub struct ClipboardHistoryState {
    pub items: Arc<Mutex<Vec<ClipboardEntry>>>,
}

impl ClipboardHistoryState {
    pub fn get_items(&self) -> Vec<ClipboardEntry> {
        self.items.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn copy_item(&self, app: &AppHandle, id: u64) -> bool {
        let maybe_text = self
            .items
            .lock()
            .ok()
            .and_then(|g| g.iter().find(|item| item.id == id).map(|i| i.text.clone()));

        let Some(text) = maybe_text else {
            return false;
        };

        let owner_hwnd = island_hwnd_raw(app);

        if !write_clipboard_text(owner_hwnd, &text) {
            return false;
        }

        // Move selected item to the top with updated timestamp
        if let Ok(mut guard) = self.items.lock() {
            if let Some(pos) = guard.iter().position(|i| i.id == id) {
                let mut item = guard.remove(pos);
                item.copied_at_ms = now_ms();
                guard.insert(0, item);
            }
            let _ = app.emit("clipboard-history", guard.clone());
        }

        true
    }

    pub fn delete_item(&self, app: &AppHandle, id: u64) {
        if let Ok(mut guard) = self.items.lock() {
            guard.retain(|i| i.id != id);
            let _ = app.emit("clipboard-history", guard.clone());
        }
    }

    pub fn clear(&self, app: &AppHandle) {
        if let Ok(mut guard) = self.items.lock() {
            guard.clear();
            let _ = app.emit("clipboard-history", guard.clone());
        }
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

fn make_preview(text: &str) -> String {
    let single = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ↵ ");
    let mut out = String::new();
    for (i, ch) in single.chars().enumerate() {
        if i >= 140 {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

fn record_text(
    items: &Arc<Mutex<Vec<ClipboardEntry>>>,
    next_id: &Arc<AtomicU64>,
    app: &AppHandle,
    raw: String,
) {
    let trimmed = raw.trim();
    if trimmed.is_empty() || raw.len() > MAX_TEXT_BYTES {
        return;
    }

    let Ok(mut guard) = items.lock() else {
        return;
    };

    // If identical to the most recent entry, skip redundant emit
    if guard.first().map(|e| e.text.as_str()) == Some(raw.as_str()) {
        return;
    }

    // Deduplicate existing entry and move to top
    if let Some(existing_idx) = guard.iter().position(|e| e.text == raw) {
        let mut entry = guard.remove(existing_idx);
        entry.copied_at_ms = now_ms();
        guard.insert(0, entry);
    } else {
        let id = next_id.fetch_add(1, Ordering::Relaxed);
        let entry = ClipboardEntry {
            id,
            preview: make_preview(&raw),
            char_count: raw.chars().count(),
            text: raw,
            copied_at_ms: now_ms(),
        };
        guard.insert(0, entry);
        if guard.len() > MAX_HISTORY_ITEMS {
            guard.truncate(MAX_HISTORY_ITEMS);
        }
    }

    let _ = app.emit("clipboard-history", guard.clone());
}

#[cfg(windows)]
pub fn start_clipboard_watcher(app: AppHandle) -> ClipboardHistoryState {
    use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;

    let items = Arc::new(Mutex::new(Vec::new()));
    let next_id = Arc::new(AtomicU64::new(1));

    let items_clone = Arc::clone(&items);
    let next_id_clone = Arc::clone(&next_id);

    std::thread::Builder::new()
        .name("clipboard-watcher".into())
        .spawn(move || {
            let mut last_seq = unsafe { GetClipboardSequenceNumber() };

            // Capture current clipboard text on startup if available
            if let Some(initial) = read_clipboard_text() {
                record_text(&items_clone, &next_id_clone, &app, initial);
            }

            loop {
                std::thread::sleep(Duration::from_millis(260));
                let seq = unsafe { GetClipboardSequenceNumber() };
                if seq == last_seq {
                    continue;
                }
                last_seq = seq;

                // Small retry loop in case another app still holds the clipboard open briefly
                for _ in 0..4 {
                    if let Some(text) = read_clipboard_text() {
                        record_text(&items_clone, &next_id_clone, &app, text);
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(35));
                }
            }
        })
        .ok();

    ClipboardHistoryState { items }
}

#[cfg(not(windows))]
pub fn start_clipboard_watcher(app: AppHandle) -> ClipboardHistoryState {
    let items = Arc::new(Mutex::new(Vec::new()));
    let next_id = Arc::new(AtomicU64::new(1));

    let items_clone = Arc::clone(&items);
    let next_id_clone = Arc::clone(&next_id);

    std::thread::Builder::new()
        .name("clipboard-watcher".into())
        .spawn(move || {
            let mut last_text = String::new();
            loop {
                if let Some(text) = read_unix_clipboard_text() {
                    if !text.is_empty() && text != last_text {
                        last_text = text.clone();
                        record_text(&items_clone, &next_id_clone, &app, text);
                    }
                }
                std::thread::sleep(Duration::from_millis(550));
            }
        })
        .ok();

    ClipboardHistoryState { items }
}

#[cfg(target_os = "macos")]
fn read_unix_clipboard_text() -> Option<String> {
    let out = std::process::Command::new("pbpaste").output().ok()?;
    if !out.status.success() || out.stdout.len() > MAX_TEXT_BYTES {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

#[cfg(target_os = "linux")]
fn read_unix_clipboard_text() -> Option<String> {
    for (bin, args) in [
        ("wl-paste", vec!["--no-newline"]),
        ("xclip", vec!["-o", "-selection", "clipboard"]),
        ("xsel", vec!["--clipboard", "--output"]),
    ] {
        if let Ok(out) = std::process::Command::new(bin).args(&args).output() {
            if out.status.success() && out.stdout.len() <= MAX_TEXT_BYTES {
                return String::from_utf8(out.stdout).ok();
            }
        }
    }
    None
}

/// Returns `true` when the current Windows clipboard carries privacy/sensitive marker formats
/// set by password managers (Bitwarden, 1Password, KeePass, Windows Passwords, etc.).
#[cfg(windows)]
unsafe fn is_sensitive_clipboard_content() -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{
        GetClipboardData, IsClipboardFormatAvailable, RegisterClipboardFormatW,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    // Standard format set by modern password managers to block clipboard monitors
    let exclude_fmt = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
    if exclude_fmt != 0 && IsClipboardFormatAvailable(exclude_fmt).is_ok() {
        return true;
    }

    // Legacy format set by KeePass / password managers
    let ignore_fmt = RegisterClipboardFormatW(w!("Clipboard Viewer Ignore"));
    if ignore_fmt != 0 && IsClipboardFormatAvailable(ignore_fmt).is_ok() {
        return true;
    }

    // Windows 10/11 Clipboard History opt-out flag (DWORD == 0 means do not record)
    let history_fmt = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
    if history_fmt != 0 && IsClipboardFormatAvailable(history_fmt).is_ok() {
        if let Ok(handle) = GetClipboardData(history_fmt) {
            let hglobal = HGLOBAL(handle.0);
            if GlobalSize(hglobal) >= 4 {
                let ptr = GlobalLock(hglobal) as *const u32;
                if !ptr.is_null() {
                    let allow = *ptr;
                    let _ = GlobalUnlock(hglobal);
                    if allow == 0 {
                        return true;
                    }
                }
            }
        }
    }

    false
}

#[cfg(windows)]
fn read_clipboard_text() -> Option<String> {
    use windows::Win32::Foundation::{HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT).is_err() {
            return None;
        }
        if OpenClipboard(HWND::default()).is_err() {
            return None;
        }

        let result = (|| -> Option<String> {
            // Respect password manager opt-out markers before reading clipboard text
            if is_sensitive_clipboard_content() {
                return None;
            }
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let byte_size = GlobalSize(hglobal);
            if byte_size < 2 || byte_size > MAX_TEXT_BYTES * 2 {
                return None;
            }
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }

            let max_units = byte_size / 2;
            let slice = std::slice::from_raw_parts(ptr, max_units);
            let len = slice.iter().position(|&c| c == 0).unwrap_or(max_units);
            let text = String::from_utf16_lossy(&slice[..len]);
            let _ = GlobalUnlock(hglobal);
            Some(text)
        })();

        let _ = CloseClipboard();
        result
    }
}

#[cfg(windows)]
fn write_clipboard_text(owner_hwnd_raw: isize, text: &str) -> bool {
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = utf16.len() * std::mem::size_of::<u16>();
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
            let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) else {
                return false;
            };
            let ptr = GlobalLock(hmem) as *mut u16;
            if ptr.is_null() {
                let _ = GlobalFree(hmem);
                return false;
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
            let _ = GlobalUnlock(hmem);

            if SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0)).is_err() {
                let _ = GlobalFree(hmem);
                return false;
            }
            // Ownership transferred to Windows clipboard on success
            true
        })();

        let _ = CloseClipboard();
        ok
    }
}

#[cfg(target_os = "macos")]
fn write_clipboard_text(_owner_hwnd_raw: isize, text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(mut child) = Command::new("pbcopy").stdin(Stdio::piped()).spawn() else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn write_clipboard_text(_owner_hwnd_raw: isize, text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};
    for (bin, args) in [
        ("wl-copy", vec![]),
        ("xclip", vec!["-i", "-selection", "clipboard"]),
        ("xsel", vec!["--clipboard", "--input"]),
    ] {
        if let Ok(mut child) = Command::new(bin)
            .args(&args)
            .stdin(Stdio::piped())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return true;
            }
        }
    }
    false
}
