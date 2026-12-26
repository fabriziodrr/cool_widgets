use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickShareResult {
    pub ok: bool,
    pub installed: bool,
    pub file_count: usize,
    pub message: String,
}

/// Locates Google Quick Share for Windows (installed under Google\NearbyShare).
#[cfg(windows)]
pub fn find_quick_share_exe() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Program Files\Google\NearbyShare\nearby_share.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Google\NearbyShare\nearby_share.exe"),
        PathBuf::from(r"C:\Program Files\Google\Nearby\nearby_share.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Google\Nearby\nearby_share.exe"),
        PathBuf::from(r"C:\Program Files\Google\QuickShare\nearby_share.exe"),
        PathBuf::from(r"C:\Program Files\Google\QuickShare\quick_share.exe"),
    ];

    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(&local);
        candidates.push(base.join("Google").join("NearbyShare").join("nearby_share.exe"));
        candidates.push(base.join("Google").join("Nearby").join("nearby_share.exe"));
        candidates.push(base.join("Google").join("QuickShare").join("nearby_share.exe"));
    }

    for path in &candidates {
        if path.is_file() {
            return Some(path.clone());
        }
    }

    None
}

#[cfg(not(windows))]
pub fn find_quick_share_exe() -> Option<PathBuf> {
    None
}

/// Launches Google Quick Share directly onto the Android Send screen with the dropped file(s),
/// matching the exact invocation used by `nearby_share_context_menu.dll`.
#[cfg(windows)]
pub fn send_files(paths: &[PathBuf], is_en: bool) -> QuickShareResult {
    let valid_paths: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid_paths.is_empty() {
        return QuickShareResult {
            ok: false,
            installed: find_quick_share_exe().is_some(),
            file_count: 0,
            message: if is_en {
                "No valid files found".into()
            } else {
                "Nessun file valido trovato".into()
            },
        };
    }

    let Some(exe) = find_quick_share_exe() else {
        return QuickShareResult {
            ok: false,
            installed: false,
            file_count: valid_paths.len(),
            message: if is_en {
                "Quick Share not found: install Google Quick Share for Windows".into()
            } else {
                "Quick Share non trovato: completa l'installazione di Google Quick Share".into()
            },
        };
    };

    let mut cmd = Command::new(&exe);
    cmd.arg("--files-from=context-menu");
    for p in &valid_paths {
        cmd.arg(p);
    }

    match cmd.spawn() {
        Ok(_) => QuickShareResult {
            ok: true,
            installed: true,
            file_count: valid_paths.len(),
            message: if valid_paths.len() == 1 {
                if is_en {
                    "Quick Share opened on Send".into()
                } else {
                    "Quick Share aperto sull'invio".into()
                }
            } else if is_en {
                format!("Quick Share opened ({} files)", valid_paths.len())
            } else {
                format!("Quick Share aperto ({} file)", valid_paths.len())
            },
        },
        Err(err) => QuickShareResult {
            ok: false,
            installed: true,
            file_count: valid_paths.len(),
            message: if is_en {
                format!("Quick Share launch error: {}", err)
            } else {
                format!("Errore avvio Quick Share: {}", err)
            },
        },
    }
}

#[cfg(not(windows))]
pub fn send_files(paths: &[PathBuf], is_en: bool) -> QuickShareResult {
    let valid: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid.is_empty() {
        return QuickShareResult {
            ok: false,
            installed: false,
            file_count: 0,
            message: if is_en {
                "No valid files found".into()
            } else {
                "Nessun file valido trovato".into()
            },
        };
    }

    #[cfg(target_os = "linux")]
    {
        for bin in ["rquickshare", "localsend_app", "localsend"] {
            let mut cmd = Command::new(bin);
            for p in &valid {
                cmd.arg(p);
            }
            if cmd.spawn().is_ok() {
                return QuickShareResult {
                    ok: true,
                    installed: true,
                    file_count: valid.len(),
                    message: if is_en {
                        format!("Opened {} ({} files)", bin, valid.len())
                    } else {
                        format!("Aperto {} ({} file)", bin, valid.len())
                    },
                };
            }
        }
    }

    QuickShareResult {
        ok: false,
        installed: false,
        file_count: valid.len(),
        message: if is_en {
            "Use Nearby Share (AirDrop / LocalSend) on macOS & Linux".into()
        } else {
            "Usa Nearby Share (AirDrop / LocalSend) su macOS e Linux".into()
        },
    }
}

#[cfg(windows)]
pub fn open_download_page() {
    let _ = Command::new("cmd")
        .args([
            "/C",
            "start",
            "",
            "https://www.android.com/better-together/quick-share-app/",
        ])
        .spawn();
}

#[cfg(target_os = "macos")]
pub fn open_download_page() {
    let _ = Command::new("open")
        .arg("https://localsend.org/download")
        .spawn();
}

#[cfg(target_os = "linux")]
pub fn open_download_page() {
    let _ = Command::new("xdg-open")
        .arg("https://localsend.org/download")
        .spawn();
}
