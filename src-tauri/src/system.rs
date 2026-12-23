use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tauri::{AppHandle, Emitter};

const RUN_REG_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_VALUE_NAME: &str = "CoolWidgets";

/// Registers global hotkey `Alt + V` via Win32 `RegisterHotKey` so the user can
/// toggle Clipboard History from any app without moving the mouse.
#[cfg(windows)]
pub fn start_global_hotkeys(app: AppHandle, user_hidden: Arc<AtomicBool>) {
    std::thread::Builder::new()
        .name("global-hotkeys".into())
        .spawn(move || {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_NOREPEAT,
            };
            use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

            const HOTKEY_CLIPBOARD_ID: i32 = 1;
            const VK_V: u32 = 0x56;

            unsafe {
                if RegisterHotKey(
                    HWND::default(),
                    HOTKEY_CLIPBOARD_ID,
                    MOD_ALT | MOD_NOREPEAT,
                    VK_V,
                )
                .is_err()
                {
                    return;
                }

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
                    if msg.message == WM_HOTKEY && msg.wParam.0 as i32 == HOTKEY_CLIPBOARD_ID {
                        user_hidden.store(false, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", false);
                        let _ = app.emit("toggle-clipboard", ());
                    }
                }

                let _ = UnregisterHotKey(HWND::default(), HOTKEY_CLIPBOARD_ID);
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_global_hotkeys(_app: AppHandle, _user_hidden: Arc<AtomicBool>) {}

/// Checks if Cool Widgets is configured to start automatically on Windows login.
#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    let path_w: Vec<u16> = RUN_REG_PATH.encode_utf16().chain(std::iter::once(0)).collect();
    let name_w: Vec<u16> = AUTOSTART_VALUE_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path_w.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }
        let exists = RegQueryValueExW(
            hkey,
            PCWSTR(name_w.as_ptr()),
            None,
            None,
            None,
            None,
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}

/// Enables or disables Windows login autostart under `HKCU\...\CurrentVersion\Run`.
#[cfg(windows)]
pub fn set_autostart_enabled(enabled: bool) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let path_w: Vec<u16> = RUN_REG_PATH.encode_utf16().chain(std::iter::once(0)).collect();
    let name_w: Vec<u16> = AUTOSTART_VALUE_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path_w.as_ptr()),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }

        let ok = if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\"", exe.display());
                let cmd_w: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
                let bytes = std::slice::from_raw_parts(
                    cmd_w.as_ptr() as *const u8,
                    cmd_w.len() * std::mem::size_of::<u16>(),
                );
                RegSetValueExW(hkey, PCWSTR(name_w.as_ptr()), 0, REG_SZ, Some(bytes)).is_ok()
            } else {
                false
            }
        } else {
            let _ = RegDeleteValueW(hkey, PCWSTR(name_w.as_ptr()));
            true
        };

        let _ = RegCloseKey(hkey);
        ok
    }
}

#[cfg(target_os = "macos")]
fn macos_plist_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        std::path::PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join("com.coolwidgets.island.plist"),
    )
}

#[cfg(target_os = "macos")]
pub fn is_autostart_enabled() -> bool {
    macos_plist_path().is_some_and(|p| p.is_file())
}

#[cfg(target_os = "macos")]
pub fn set_autostart_enabled(enabled: bool) -> bool {
    let Some(plist) = macos_plist_path() else {
        return false;
    };
    if !enabled {
        let _ = std::fs::remove_file(plist);
        return true;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    if let Some(parent) = plist.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.coolwidgets.island</string>
  <key>ProgramArguments</key>
  <array>
    <string>{}</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#,
        exe.display()
    );
    std::fs::write(plist, content).is_ok()
}

#[cfg(target_os = "linux")]
fn linux_autostart_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart").join("cool-widgets.desktop"))
}

#[cfg(target_os = "linux")]
pub fn is_autostart_enabled() -> bool {
    linux_autostart_path().is_some_and(|p| p.is_file())
}

#[cfg(target_os = "linux")]
pub fn set_autostart_enabled(enabled: bool) -> bool {
    let Some(desktop) = linux_autostart_path() else {
        return false;
    };
    if !enabled {
        let _ = std::fs::remove_file(desktop);
        return true;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    if let Some(parent) = desktop.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=Cool Widgets\nExec=\"{}\"\nX-GNOME-Autostart-enabled=true\n",
        exe.display()
    );
    std::fs::write(desktop, content).is_ok()
}
