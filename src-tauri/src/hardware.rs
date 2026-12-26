use serde::{Deserialize, Serialize};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VolumeState {
    pub level: f32, // 0.0 ..= 1.0
    pub muted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PrivacyStatus {
    pub mic_active: bool,
    pub cam_active: bool,
    pub mic_app: Option<String>,
    pub cam_app: Option<String>,
}

/// Starts two ultra-lightweight native Windows monitors:
/// 1. WASAPI Endpoint Volume watcher (emits `volume-changed` ONLY when volume/mute changes)
/// 2. Privacy indicator watcher (checks Windows CapabilityAccessManager for active Mic/Camera)
#[cfg(windows)]
pub fn start_hardware_monitors(app: AppHandle) {
    // 1. Volume watcher thread
    let vol_app = app.clone();
    std::thread::Builder::new()
        .name("volume-osd-watcher".into())
        .spawn(move || {
            use windows::Win32::System::Com::{
                CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED,
            };

            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }

            let mut last_state: Option<VolumeState> = read_system_volume();

            loop {
                std::thread::sleep(Duration::from_millis(90));
                if let Some(curr) = read_system_volume() {
                    let changed = match &last_state {
                        None => false, // Seed silently without popping OSD on app launch
                        Some(prev) => {
                            (prev.level - curr.level).abs() > 0.005 || prev.muted != curr.muted
                        }
                    };
                    if changed {
                        let _ = vol_app.emit("volume-changed", &curr);
                    }
                    last_state = Some(curr);
                }
            }

            #[allow(unreachable_code)]
            unsafe {
                CoUninitialize();
            }
        })
        .ok();

    // 2. Mic & Camera privacy monitor thread
    std::thread::Builder::new()
        .name("privacy-mic-cam-watcher".into())
        .spawn(move || {
            let mut last_status = PrivacyStatus::default();
            loop {
                let curr = read_privacy_status();
                if curr != last_status {
                    let _ = app.emit("privacy-status", &curr);
                    last_status = curr;
                }
                std::thread::sleep(Duration::from_millis(1200));
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_hardware_monitors(app: AppHandle) {
    std::thread::Builder::new()
        .name("volume-osd-watcher".into())
        .spawn(move || {
            let mut last_state: Option<VolumeState> = read_system_volume();
            loop {
                std::thread::sleep(Duration::from_millis(220));
                if let Some(curr) = read_system_volume() {
                    let changed = match &last_state {
                        None => false,
                        Some(prev) => {
                            (prev.level - curr.level).abs() > 0.01 || prev.muted != curr.muted
                        }
                    };
                    if changed {
                        let _ = app.emit("volume-changed", &curr);
                    }
                    last_state = Some(curr);
                }
            }
        })
        .ok();
}

#[cfg(windows)]
pub fn read_system_volume() -> Option<VolumeState> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
        let level = endpoint.GetMasterVolumeLevelScalar().ok()?.clamp(0.0, 1.0);
        let muted = endpoint.GetMute().ok()?.as_bool();
        Some(VolumeState { level, muted })
    }
}


#[cfg(windows)]
pub fn set_system_volume(level: f32) -> Option<VolumeState> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    unsafe {
        let com_inited = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let res = (|| -> Option<VolumeState> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
            let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
            let clamped = level.clamp(0.0, 1.0);
            let _ = endpoint.SetMasterVolumeLevelScalar(clamped, std::ptr::null());
            if clamped > 0.0 {
                let _ = endpoint.SetMute(false, std::ptr::null());
            }
            let muted = endpoint.GetMute().ok().map(|b| b.as_bool()).unwrap_or(false);
            Some(VolumeState {
                level: clamped,
                muted,
            })
        })();
        if com_inited {
            CoUninitialize();
        }
        res
    }
}


#[cfg(windows)]
pub fn toggle_system_mute() -> Option<VolumeState> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    unsafe {
        let com_inited = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let res = (|| -> Option<VolumeState> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
            let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
            let prev_muted = endpoint.GetMute().ok()?.as_bool();
            let next_muted = !prev_muted;
            let _ = endpoint.SetMute(next_muted, std::ptr::null());
            let level = endpoint.GetMasterVolumeLevelScalar().ok()?.clamp(0.0, 1.0);
            Some(VolumeState {
                level,
                muted: next_muted,
            })
        })();
        if com_inited {
            CoUninitialize();
        }
        res
    }
}

#[cfg(target_os = "macos")]
pub fn read_system_volume() -> Option<VolumeState> {
    let out = std::process::Command::new("osascript")
        .args(["-e", "get volume settings"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut level = 0.5f32;
    let mut muted = false;
    for part in text.split(',') {
        let trimmed = part.trim();
        if let Some(v) = trimmed.strip_prefix("output volume:") {
            if let Ok(n) = v.trim().parse::<f32>() {
                level = (n / 100.0).clamp(0.0, 1.0);
            }
        } else if let Some(m) = trimmed.strip_prefix("output muted:") {
            muted = m.trim().eq_ignore_ascii_case("true");
        }
    }
    Some(VolumeState { level, muted })
}

#[cfg(target_os = "linux")]
pub fn read_system_volume() -> Option<VolumeState> {
    // PipeWire wpctl: "Volume: 0.65 [MUTED]"
    if let Ok(out) = std::process::Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let muted = text.contains("MUTED");
            if let Some(val_str) = text.split_whitespace().nth(1) {
                if let Ok(v) = val_str.parse::<f32>() {
                    return Some(VolumeState {
                        level: v.clamp(0.0, 1.0),
                        muted,
                    });
                }
            }
        }
    }
    // PulseAudio pactl fallback
    let vol_out = std::process::Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
        .ok()?;
    if !vol_out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&vol_out.stdout);
    let pct = text
        .split('%')
        .next()?
        .split_whitespace()
        .last()?
        .parse::<f32>()
        .ok()?;
    let muted = std::process::Command::new("pactl")
        .args(["get-sink-mute", "@DEFAULT_SINK@"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("yes"))
        .unwrap_or(false);
    Some(VolumeState {
        level: (pct / 100.0).clamp(0.0, 1.0),
        muted,
    })
}

#[cfg(target_os = "macos")]
pub fn set_system_volume(level: f32) -> Option<VolumeState> {
    let pct = (level.clamp(0.0, 1.0) * 100.0).round() as u32;
    let _ = std::process::Command::new("osascript")
        .args(["-e", &format!("set volume output volume {}", pct)])
        .status();
    read_system_volume()
}

#[cfg(target_os = "linux")]
pub fn set_system_volume(level: f32) -> Option<VolumeState> {
    let clamped = level.clamp(0.0, 1.0);
    let ok = std::process::Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{:.2}", clamped)])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        let pct = (clamped * 100.0).round() as u32;
        let _ = std::process::Command::new("pactl")
            .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{}%", pct)])
            .status();
    }
    read_system_volume()
}

#[cfg(target_os = "macos")]
pub fn toggle_system_mute() -> Option<VolumeState> {
    let cur = read_system_volume()?;
    let next = if cur.muted { "false" } else { "true" };
    let _ = std::process::Command::new("osascript")
        .args(["-e", &format!("set volume output muted {}", next)])
        .status();
    read_system_volume()
}

#[cfg(target_os = "linux")]
pub fn toggle_system_mute() -> Option<VolumeState> {
    let ok = std::process::Command::new("wpctl")
        .args(["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        let _ = std::process::Command::new("pactl")
            .args(["set-sink-mute", "@DEFAULT_SINK@", "toggle"])
            .status();
    }
    read_system_volume()
}

/// Reads Windows 11 CapabilityAccessManager registry keys to detect if any app
/// is currently using the Microphone or Webcam (`LastUsedTimeStop == 0`).
#[cfg(windows)]
pub fn read_privacy_status() -> PrivacyStatus {
    let mic_app = find_active_capability_app("microphone");
    let cam_app = find_active_capability_app("webcam");
    PrivacyStatus {
        mic_active: mic_app.is_some(),
        cam_active: cam_app.is_some(),
        mic_app,
        cam_app,
    }
}

#[cfg(not(windows))]
pub fn read_privacy_status() -> PrivacyStatus {
    PrivacyStatus::default()
}

#[cfg(windows)]
fn find_active_capability_app(capability: &str) -> Option<String> {
    let base = format!(
        "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\{}",
        capability
    );
    // Check Win32 desktop apps first (NonPackaged), then packaged Store/UWP apps
    if let Some(app) = scan_consent_subkeys(&format!("{}\\NonPackaged", base)) {
        return Some(app);
    }
    scan_consent_subkeys(&base)
}

#[cfg(windows)]
fn scan_consent_subkeys(subkey_path: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_READ, REG_QWORD, REG_VALUE_TYPE,
    };

    let wide_path: Vec<u16> = subkey_path
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut root = HKEY::default();

    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(wide_path.as_ptr()),
            0,
            KEY_READ,
            &mut root,
        )
        .is_err()
        {
            return None;
        }

        let mut found: Option<String> = None;
        let mut idx = 0u32;
        let stop_val_name: Vec<u16> = "LastUsedTimeStop"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let start_val_name: Vec<u16> = "LastUsedTimeStart"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        loop {
            let mut name_buf = [0u16; 260];
            let mut name_len = name_buf.len() as u32;
            let enum_res = RegEnumKeyExW(
                root,
                idx,
                windows::core::PWSTR(name_buf.as_mut_ptr()),
                &mut name_len,
                None,
                windows::core::PWSTR::null(),
                None,
                None,
            );
            if enum_res.is_err() {
                break;
            }
            idx += 1;

            let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            if name.eq_ignore_ascii_case("NonPackaged") {
                continue;
            }

            let child_wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut child = HKEY::default();
            if RegOpenKeyExW(root, PCWSTR(child_wide.as_ptr()), 0, KEY_READ, &mut child).is_ok() {
                let mut stop_val = 1u64;
                let mut stop_size = std::mem::size_of::<u64>() as u32;
                let mut val_type = REG_VALUE_TYPE::default();
                let got_stop = RegQueryValueExW(
                    child,
                    PCWSTR(stop_val_name.as_ptr()),
                    None,
                    Some(&mut val_type),
                    Some(&mut stop_val as *mut u64 as *mut u8),
                    Some(&mut stop_size),
                )
                .is_ok()
                    && val_type == REG_QWORD;

                let mut start_val = 0u64;
                let mut start_size = std::mem::size_of::<u64>() as u32;
                let got_start = RegQueryValueExW(
                    child,
                    PCWSTR(start_val_name.as_ptr()),
                    None,
                    Some(&mut val_type),
                    Some(&mut start_val as *mut u64 as *mut u8),
                    Some(&mut start_size),
                )
                .is_ok()
                    && val_type == REG_QWORD;

                let _ = RegCloseKey(child);

                // In Windows CapabilityAccessManager, LastUsedTimeStart > 0 && LastUsedTimeStop == 0
                // means the app is actively capturing audio or video right now.
                if got_start && got_stop && start_val > 0 && stop_val == 0 {
                    found = Some(prettify_capability_name(&name));
                    break;
                }
            }
        }

        let _ = RegCloseKey(root);
        found
    }
}

#[cfg(windows)]
fn prettify_capability_name(raw: &str) -> String {
    // NonPackaged keys use `#` instead of `\` (e.g. C:#Program Files#...#Discord.exe)
    let normalized = raw.replace('#', "\\");
    let tail = normalized
        .rsplit('\\')
        .next()
        .unwrap_or(&normalized)
        .split('_')
        .next()
        .unwrap_or(&normalized)
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE");

    let lower = tail.to_lowercase();
    if lower.contains("discord") {
        return "Discord".into();
    }
    if lower.contains("chrome") {
        return "Chrome".into();
    }
    if lower.contains("msedge") {
        return "Edge".into();
    }
    if lower.contains("teams") {
        return "Teams".into();
    }
    if lower.contains("zoom") {
        return "Zoom".into();
    }
    if lower.contains("obs") {
        return "OBS Studio".into();
    }
    if lower.contains("whatsapp") {
        return "WhatsApp".into();
    }
    if lower.contains("telegram") {
        return "Telegram".into();
    }

    let clean = tail.rsplit('.').next().unwrap_or(tail).trim();
    if clean.is_empty() {
        "App".into()
    } else {
        clean.to_string()
    }
}
