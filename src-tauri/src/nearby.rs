use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeShareResult {
    pub ok: bool,
    pub file_count: usize,
    pub message: String,
}

/// Triggers the native OS nearby sharing UI:
/// - **Windows 11**: WinRT `IDataTransferManagerInterop::ShowShareUIForWindow` (Windows Nearby Sharing)
/// - **macOS**: Native AirDrop / macOS Share Sheet (`NSSharingService`)
/// - **Linux**: LocalSend / rquickshare / Warpinator if available
#[cfg(windows)]
pub fn share_files_native(_app: &AppHandle, paths: &[PathBuf], is_en: bool) -> NativeShareResult {
    share_files_windows_impl(paths, false, is_en)
}

#[cfg(windows)]
fn share_files_windows_impl(
    paths: &[PathBuf],
    quick_probe: bool,
    is_en: bool,
) -> NativeShareResult {
    use std::sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    };
    use windows::core::{implement, w, AgileReference, Interface, HSTRING, PCWSTR};
    use windows::ApplicationModel::DataTransfer::{
        DataRequestedEventArgs, DataTransferManager,
    };
    use windows::Foundation::Collections::{
        IIterable, IIterable_Impl, IIterator, IIterator_Impl,
    };
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::{IStorageItem, StorageFile, StorageFolder};
    use windows::Win32::Foundation::{COLORREF, E_BOUNDS, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED,
    };
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::Shell::IDataTransferManagerInterop;
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetForegroundWindow, GetSystemMetrics, GetWindowThreadProcessId, PeekMessageW,
        RegisterClassW, SetForegroundWindow, SetLayeredWindowAttributes, ShowWindow,
        TranslateMessage, LWA_ALPHA, MSG, PM_REMOVE, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW,
        WNDCLASSW, WS_EX_LAYERED, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WS_VISIBLE,
    };

    #[implement(IIterator<IStorageItem>)]
    struct StorageItemIterator {
        items: Vec<IStorageItem>,
        index: AtomicUsize,
    }

    #[allow(non_snake_case)]
    impl IIterator_Impl<IStorageItem> for StorageItemIterator_Impl {
        fn Current(&self) -> windows::core::Result<IStorageItem> {
            let idx = self.index.load(Ordering::Relaxed);
            self.items
                .get(idx)
                .cloned()
                .ok_or_else(|| windows::core::Error::from(E_BOUNDS))
        }

        fn HasCurrent(&self) -> windows::core::Result<bool> {
            Ok(self.index.load(Ordering::Relaxed) < self.items.len())
        }

        fn MoveNext(&self) -> windows::core::Result<bool> {
            let cur = self.index.load(Ordering::Relaxed);
            if cur < self.items.len() {
                let next = cur + 1;
                self.index.store(next, Ordering::Relaxed);
                Ok(next < self.items.len())
            } else {
                Ok(false)
            }
        }

        fn GetMany(&self, items: &mut [Option<IStorageItem>]) -> windows::core::Result<u32> {
            let mut copied = 0usize;
            for slot in items.iter_mut() {
                let idx = self.index.load(Ordering::Relaxed);
                if idx >= self.items.len() {
                    break;
                }
                *slot = Some(self.items[idx].clone());
                self.index.store(idx + 1, Ordering::Relaxed);
                copied += 1;
            }
            Ok(copied as u32)
        }
    }

    #[implement(IIterable<IStorageItem>)]
    struct StorageItemIterable {
        items: Vec<IStorageItem>,
    }

    #[allow(non_snake_case)]
    impl IIterable_Impl<IStorageItem> for StorageItemIterable_Impl {
        fn First(&self) -> windows::core::Result<IIterator<IStorageItem>> {
            Ok(StorageItemIterator {
                items: self.items.clone(),
                index: AtomicUsize::new(0),
            }
            .into())
        }
    }

    unsafe extern "system" fn share_host_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    let valid_paths: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid_paths.is_empty() {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: if is_en {
                "No valid files found".into()
            } else {
                "Nessun file valido trovato".into()
            },
        };
    }

    // 1. Resolve paths to WinRT StorageFile / StorageFolder off-thread and wrap in AgileReference.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut agile_items: Vec<AgileReference<IStorageItem>> = Vec::with_capacity(valid_paths.len());
    for p in &valid_paths {
        let canonical = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        let path_str = canonical.to_string_lossy();
        let clean_path = path_str.strip_prefix(r"\\?\").unwrap_or(&path_str);
        let hpath = HSTRING::from(clean_path);

        let item_opt: Option<IStorageItem> = if p.is_dir() {
            StorageFolder::GetFolderFromPathAsync(&hpath)
                .ok()
                .and_then(|op| op.get().ok())
                .and_then(|folder| folder.cast::<IStorageItem>().ok())
        } else {
            StorageFile::GetFileFromPathAsync(&hpath)
                .ok()
                .and_then(|op| op.get().ok())
                .and_then(|file| file.cast::<IStorageItem>().ok())
        };

        if let Some(item) = item_opt {
            if let Ok(agile) = AgileReference::new(&item) {
                agile_items.push(agile);
            }
        }
    }

    if agile_items.is_empty() {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: if is_en {
                "Unable to prepare files for Windows Share".into()
            } else {
                "Impossibile preparare i file per Windows Share".into()
            },
        };
    }

    let count = agile_items.len();
    let share_title = if count == 1 {
        valid_paths[0]
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Cool Widgets".into())
    } else if is_en {
        format!("{} files — Cool Widgets", count)
    } else {
        format!("{} file — Cool Widgets", count)
    };

    // 2. Windows 11 ShowShareUIForWindow requires a real, visible, foreground, non-WS_EX_TOOLWINDOW
    //    STA window whose message loop stays alive while the Share UI / Nearby Sharing flyout is open.
    //    (Passing the WS_EX_TOOLWINDOW overlay HWND or dropping DataTransferManager early causes silent failure.)
    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);

    std::thread::Builder::new()
        .name("win-nearby-share-host".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }

            let class_name = w!("CoolWidgetsShareHostWnd");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(share_host_wndproc),
                hInstance: HINSTANCE::default(),
                lpszClassName: class_name,
                ..Default::default()
            };
            unsafe {
                let _ = RegisterClassW(&wc);
            }

            // Create a centered, virtually invisible (alpha=1) real top-level popup window (NO WS_EX_TOOLWINDOW!)
            let (win_w, win_h) = (480i32, 420i32);
            let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(800);
            let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(600);
            let x = (screen_w - win_w) / 2;
            let y = (screen_h - win_h) / 2;

            let host_hwnd = match unsafe {
                CreateWindowExW(
                    WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST,
                    class_name,
                    PCWSTR(HSTRING::from("Cool Widgets Share").as_ptr()),
                    WS_POPUP | WS_VISIBLE,
                    x,
                    y,
                    win_w,
                    win_h,
                    HWND::default(),
                    None,
                    HINSTANCE::default(),
                    None,
                )
            } {
                Ok(h) if !h.0.is_null() => h,
                Ok(_) => {
                    let _ = tx.send(Err(if is_en {
                        "CreateWindowExW returned a null HWND".into()
                    } else {
                        "CreateWindowExW ha restituito HWND nullo".into()
                    }));
                    unsafe { CoUninitialize() };
                    return;
                }
                Err(e) => {
                    let _ = tx.send(Err(format!("CreateWindowExW: {e}")));
                    unsafe { CoUninitialize() };
                    return;
                }
            };

            unsafe {
                // Alpha=1 keeps the window genuinely visible to Windows Shell/ShareHost while invisible to the user
                let _ = SetLayeredWindowAttributes(host_hwnd, COLORREF(0), 1, LWA_ALPHA);
                let _ = ShowWindow(host_hwnd, SW_SHOW);

                // Reliably acquire foreground focus even immediately after a drag-and-drop from Explorer/RustyFiles
                let fg_hwnd = GetForegroundWindow();
                let fg_tid = if !fg_hwnd.0.is_null() {
                    GetWindowThreadProcessId(fg_hwnd, None)
                } else {
                    0
                };
                let cur_tid = GetCurrentThreadId();
                let attached = fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, true).as_bool();
                let _ = BringWindowToTop(host_hwnd);
                let _ = SetForegroundWindow(host_hwnd);
                if attached {
                    let _ = AttachThreadInput(cur_tid, fg_tid, false);
                }
            }

            let data_requested_fired = Arc::new(AtomicBool::new(false));
            let fired_in_cb = Arc::clone(&data_requested_fired);

            let open_res = (|| -> Result<(DataTransferManager, windows::Foundation::EventRegistrationToken), String> {
                let interop =
                    windows::core::factory::<DataTransferManager, IDataTransferManagerInterop>()
                        .map_err(|e| format!("DataTransferManager factory: {e}"))?;

                let dtm: DataTransferManager = unsafe {
                    interop
                        .GetForWindow(host_hwnd)
                        .map_err(|e| format!("GetForWindow: {e}"))?
                };

                let items_cell = Mutex::new(Some(agile_items));
                let title_h = HSTRING::from(share_title);
                let desc_h = HSTRING::from(if is_en {
                    "File sharing from Cool Widgets"
                } else {
                    "Condivisione file da Cool Widgets"
                });

                let handler = TypedEventHandler::<DataTransferManager, DataRequestedEventArgs>::new(
                    move |_sender, args| {
                        fired_in_cb.store(true, Ordering::SeqCst);
                        if let Some(args) = args {
                            if let Ok(req) = args.Request() {
                                if let Ok(data) = req.Data() {
                                    if let Ok(props) = data.Properties() {
                                        let _ = props.SetTitle(&title_h);
                                        let _ = props.SetDescription(&desc_h);
                                    }
                                    if let Ok(mut guard) = items_cell.lock() {
                                        if let Some(agiles) = guard.take() {
                                            let items: Vec<IStorageItem> = agiles
                                                .into_iter()
                                                .filter_map(|a| a.resolve().ok())
                                                .collect();
                                            let iterable: IIterable<IStorageItem> =
                                                StorageItemIterable { items }.into();
                                            let _ = data.SetStorageItemsReadOnly(&iterable);
                                        }
                                    }
                                }
                            }
                        }
                        Ok(())
                    },
                );

                let tok = dtm
                    .DataRequested(&handler)
                    .map_err(|e| format!("DataRequested: {e}"))?;

                unsafe {
                    interop
                        .ShowShareUIForWindow(host_hwnd)
                        .map_err(|e| format!("ShowShareUIForWindow: {e}"))?;
                }

                Ok((dtm, tok))
            })();

            match open_res {
                Err(e) => {
                    let _ = tx.send(Err(e));
                    unsafe {
                        let _ = DestroyWindow(host_hwnd);
                        CoUninitialize();
                    }
                    return;
                }
                Ok((dtm, tok)) => {
                    // Pump messages briefly until DataRequested fires (up to 1.5s), then report result
                    let start = std::time::Instant::now();
                    let mut reported = false;
                    let mut msg = MSG::default();

                    // Keep host_hwnd + dtm alive while Share UI / Nearby Sharing is open (max 2 min).
                    // Close immediately once the Share flyout loses foreground (Esc, X, click outside, or transfer started).
                    let mut share_popup_hwnd: Option<HWND> = None;
                    let mut closed_since: Option<std::time::Instant> = None;

                    while start.elapsed() < std::time::Duration::from_secs(120) {
                        unsafe {
                            while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool()
                            {
                                let _ = TranslateMessage(&msg);
                                DispatchMessageW(&msg);
                            }
                        }

                        if !reported
                            && (data_requested_fired.load(Ordering::SeqCst)
                                || start.elapsed() >= std::time::Duration::from_millis(1200))
                        {
                            let fired = data_requested_fired.load(Ordering::SeqCst);
                            if fired {
                                let _ = tx.send(Ok(()));
                            } else {
                                let _ = tx.send(Err(if is_en {
                                    "Windows Share UI did not fire DataRequested".into()
                                } else {
                                    "Windows Share UI non ha attivato DataRequested".into()
                                }));
                            }
                            reported = true;
                            if quick_probe {
                                std::thread::sleep(std::time::Duration::from_millis(250));
                                break;
                            }
                        }

                        if data_requested_fired.load(Ordering::SeqCst) {
                            let fg = unsafe { GetForegroundWindow() };
                            match share_popup_hwnd {
                                None => {
                                    if fg != host_hwnd && !fg.0.is_null() {
                                        share_popup_hwnd = Some(fg);
                                    }
                                }
                                Some(popup) => {
                                    if fg != popup {
                                        let since =
                                            closed_since.get_or_insert_with(std::time::Instant::now);
                                        if since.elapsed() >= std::time::Duration::from_millis(500)
                                        {
                                            break;
                                        }
                                    } else {
                                        closed_since = None;
                                    }
                                }
                            }
                        }

                        // If DataRequested never fired within 6s, bail out cleanly so we never leak a window
                        if !data_requested_fired.load(Ordering::SeqCst)
                            && start.elapsed() >= std::time::Duration::from_secs(6)
                        {
                            break;
                        }

                        std::thread::sleep(std::time::Duration::from_millis(16));
                    }

                    let _ = dtm.RemoveDataRequested(tok);
                    drop(dtm);
                    unsafe {
                        let _ = DestroyWindow(host_hwnd);
                        CoUninitialize();
                    }
                }
            }
        })
        .ok();

    match rx.recv_timeout(std::time::Duration::from_secs(4)) {
        Ok(Ok(())) => NativeShareResult {
            ok: true,
            file_count: count,
            message: if count == 1 {
                if is_en {
                    "Windows Share opened".into()
                } else {
                    "Condivisione Windows aperta".into()
                }
            } else if is_en {
                format!("Windows Share opened ({} files)", count)
            } else {
                format!("Condivisione Windows aperta ({} file)", count)
            },
        },
        Ok(Err(e)) => NativeShareResult {
            ok: false,
            file_count: count,
            message: if is_en {
                format!("Windows Share error: {}", e)
            } else {
                format!("Errore Windows Share: {}", e)
            },
        },
        Err(_) => NativeShareResult {
            ok: false,
            file_count: count,
            message: if is_en {
                "Windows Share timed out".into()
            } else {
                "Timeout apertura Condivisione Windows".into()
            },
        },
    }
}

#[cfg(target_os = "macos")]
pub fn share_files_native(_app: &AppHandle, paths: &[PathBuf], is_en: bool) -> NativeShareResult {
    let valid: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid.is_empty() {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: if is_en {
                "No valid files found".into()
            } else {
                "Nessun file valido trovato".into()
            },
        };
    }

    // Trigger macOS native AirDrop via NSSharingService through swift (ships with macOS Command Line Tools)
    // or fallback to revealing files in Finder / opening AirDrop window
    let swift_script = r#"
import AppKit
let args = Array(CommandLine.arguments.dropFirst())
let urls = args.map { URL(fileURLWithPath: $0) }
if let svc = NSSharingService(named: .sendViaAirDrop), svc.canPerform(withItems: urls) {
    svc.perform(withItems: urls)
    RunLoop.main.run(until: Date(timeIntervalSinceNow: 1.5))
}
"#;

    let mut cmd = std::process::Command::new("swift");
    cmd.args(["-e", swift_script]);
    for p in &valid {
        cmd.arg(p);
    }

    if cmd.spawn().is_ok() {
        return NativeShareResult {
            ok: true,
            file_count: valid.len(),
            message: if is_en {
                "AirDrop opened".into()
            } else {
                "AirDrop aperto".into()
            },
        };
    }

    // Fallback: open AirDrop Finder window
    let _ = std::process::Command::new("open")
        .arg("/System/Library/CoreServices/Finder.app/Contents/Applications/AirDrop.app")
        .spawn();

    NativeShareResult {
        ok: true,
        file_count: valid.len(),
        message: if is_en {
            "AirDrop window opened".into()
        } else {
            "Finestra AirDrop aperta".into()
        },
    }
}

#[cfg(target_os = "linux")]
pub fn share_files_native(_app: &AppHandle, paths: &[PathBuf], is_en: bool) -> NativeShareResult {
    let valid: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid.is_empty() {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: if is_en {
                "No valid files found".into()
            } else {
                "Nessun file valido trovato".into()
            },
        };
    }

    // Try installed Linux P2P sharing clients (LocalSend / Warpinator / rquickshare)
    for bin in ["localsend_app", "localsend", "rquickshare", "warpinator"] {
        let mut cmd = std::process::Command::new(bin);
        for p in &valid {
            cmd.arg(p);
        }
        if cmd.spawn().is_ok() {
            return NativeShareResult {
                ok: true,
                file_count: valid.len(),
                message: if is_en {
                    format!("Opened {} ({} files)", bin, valid.len())
                } else {
                    format!("Aperto {} ({} file)", bin, valid.len())
                },
            };
        }
    }

    NativeShareResult {
        ok: false,
        file_count: valid.len(),
        message: if is_en {
            "Install LocalSend or rquickshare for nearby sharing on Linux".into()
        } else {
            "Installa LocalSend o rquickshare per condividere su Linux".into()
        },
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn probe_windows_share_sheet() {
        let p = std::env::current_exe().expect("current_exe");
        let res = share_files_windows_impl(&[p], true, true);
        println!("SHARE_PROBE_RESULT = {:?}", res);
        assert!(res.ok, "Windows Share probe failed: {}", res.message);
    }
}
