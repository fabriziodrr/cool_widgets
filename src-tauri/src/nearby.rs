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
pub fn share_files_native(app: &AppHandle, paths: &[PathBuf]) -> NativeShareResult {
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    };
    use tauri::Manager;
    use windows::core::{implement, AgileReference, Interface, HSTRING};
    use windows::ApplicationModel::DataTransfer::{
        DataRequestedEventArgs, DataTransferManager,
    };
    use windows::Foundation::Collections::{
        IIterable, IIterable_Impl, IIterator, IIterator_Impl,
    };
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::{IStorageItem, StorageFile, StorageFolder};
    use windows::Win32::Foundation::{E_BOUNDS, HWND};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
    use windows::Win32::UI::Shell::IDataTransferManagerInterop;
    use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;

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

    let valid_paths: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid_paths.is_empty() {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: "Nessun file valido trovato".into(),
        };
    }

    let Some(win) = app.get_webview_window("island") else {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: "Finestra overlay non disponibile".into(),
        };
    };
    let Ok(raw_hwnd) = win.hwnd() else {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: "Handle finestra non disponibile".into(),
        };
    };
    let hwnd_raw = raw_hwnd.0 as isize;

    // 1. Resolve paths to WinRT StorageFile / StorageFolder off the UI thread (no deferral race)
    // and wrap in AgileReference<IStorageItem> so they cross safely into the UI thread's STA.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut agile_items: Vec<AgileReference<IStorageItem>> = Vec::with_capacity(valid_paths.len());
    for p in &valid_paths {
        let canonical = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        // Strip extended-length \\?\ prefix if present (WinRT StorageFile prefers standard Win32 paths)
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
            message: "Impossibile preparare i file per Windows Share".into(),
        };
    }

    let count = agile_items.len();
    let share_title = if count == 1 {
        valid_paths[0]
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Cool Widgets".into())
    } else {
        format!("{} file — Cool Widgets", count)
    };

    // 2. Open the Windows Share Sheet (Nearby Sharing) on the UI thread owning `island` HWND
    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
    let _ = app.run_on_main_thread(move || {
        let res = (|| -> Result<(), String> {
            let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
            let interop =
                windows::core::factory::<DataTransferManager, IDataTransferManagerInterop>()
                    .map_err(|e| format!("DataTransferManager factory: {e}"))?;

            let dtm: DataTransferManager = unsafe {
                interop
                    .GetForWindow(hwnd)
                    .map_err(|e| format!("GetForWindow: {e}"))?
            };

            let items_cell = Mutex::new(Some(agile_items));
            let title_h = HSTRING::from(share_title);
            let token_slot = std::sync::Arc::new(Mutex::new(None::<windows::Foundation::EventRegistrationToken>));
            let token_in_cb = std::sync::Arc::clone(&token_slot);

            let handler = TypedEventHandler::<DataTransferManager, DataRequestedEventArgs>::new(
                move |sender, args| {
                    if let Some(args) = args {
                        if let Ok(req) = args.Request() {
                            if let Ok(data) = req.Data() {
                                if let Ok(props) = data.Properties() {
                                    let _ = props.SetTitle(&title_h);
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
                    // Unregister this one-shot handler after fulfilling the share request
                    if let Some(dtm_ref) = sender {
                        if let Ok(mut tok) = token_in_cb.lock() {
                            if let Some(t) = tok.take() {
                                let _ = dtm_ref.RemoveDataRequested(t);
                            }
                        }
                    }
                    Ok(())
                },
            );

            let tok = dtm
                .DataRequested(&handler)
                .map_err(|e| format!("DataRequested: {e}"))?;
            if let Ok(mut slot) = token_slot.lock() {
                *slot = Some(tok);
            }

            unsafe {
                let _ = SetForegroundWindow(hwnd);
                interop
                    .ShowShareUIForWindow(hwnd)
                    .map_err(|e| format!("ShowShareUIForWindow: {e}"))?;
            }
            Ok(())
        })();
        let _ = tx.send(res);
    });

    match rx.recv_timeout(std::time::Duration::from_secs(4)) {
        Ok(Ok(())) => NativeShareResult {
            ok: true,
            file_count: count,
            message: if count == 1 {
                "Condivisione Windows aperta".into()
            } else {
                format!("Condivisione Windows aperta ({} file)", count)
            },
        },
        Ok(Err(e)) => NativeShareResult {
            ok: false,
            file_count: count,
            message: format!("Errore Windows Share: {}", e),
        },
        Err(_) => NativeShareResult {
            ok: false,
            file_count: count,
            message: "Timeout apertura Condivisione Windows".into(),
        },
    }
}

#[cfg(target_os = "macos")]
pub fn share_files_native(_app: &AppHandle, paths: &[PathBuf]) -> NativeShareResult {
    let valid: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid.is_empty() {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: "No valid files found".into(),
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
            message: "AirDrop opened".into(),
        };
    }

    // Fallback: open AirDrop Finder window
    let _ = std::process::Command::new("open")
        .arg("/System/Library/CoreServices/Finder.app/Contents/Applications/AirDrop.app")
        .spawn();

    NativeShareResult {
        ok: true,
        file_count: valid.len(),
        message: "AirDrop window opened".into(),
    }
}

#[cfg(target_os = "linux")]
pub fn share_files_native(_app: &AppHandle, paths: &[PathBuf]) -> NativeShareResult {
    let valid: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid.is_empty() {
        return NativeShareResult {
            ok: false,
            file_count: 0,
            message: "No valid files found".into(),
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
                message: format!("Opened {} ({} files)", bin, valid.len()),
            };
        }
    }

    NativeShareResult {
        ok: false,
        file_count: valid.len(),
        message: "Install LocalSend or rquickshare for nearby sharing on Linux".into(),
    }
}
