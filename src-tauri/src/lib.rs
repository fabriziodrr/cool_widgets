mod audio;
mod backdrop;
mod clipboard;
mod devports;
mod hardware;
mod media;
mod mta;
mod nearby;
mod notifications;
mod quickshare;
mod shelf;
mod system;
mod window;

use backdrop::BackdropState;
use clipboard::{ClipboardEntry, ClipboardHistoryState};
use devports::DevPortEntry;
use hardware::{PrivacyStatus, VolumeState};
use media::{MediaCommand, MediaManagerState, MediaState};
use mta::{MtaCapabilities, MtaDevice, MtaState, MtaTransferState};
use serde::Serialize;
use shelf::{FileShelfState, ShelfItem};
use std::sync::{atomic::Ordering, Arc, Mutex};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent,
};
use window::{HitBox, IslandPosition, WindowOverlayState};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct MtaDropFilesPayload {
    paths: Vec<String>,
    names: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileDropPayload {
    state: String,
    target: String, // "quickshare" | "mta" | "nearby" | "shelf"
    count: usize,
    names: Vec<String>,
    message: Option<String>,
    installed: bool,
}

struct NotificationSettingsState {
    suppress_native_banners: Arc<std::sync::atomic::AtomicBool>,
}

struct LocaleState {
    is_en: Arc<std::sync::atomic::AtomicBool>,
}

impl LocaleState {
    fn is_en(&self) -> bool {
        self.is_en.load(Ordering::Relaxed)
    }
}

struct TrayMenuState {
    shelf_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    mta_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    ports_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    timer_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    clipboard_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    settings_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    toggle_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    glass_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    solid_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    pos_left_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    pos_center_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    pos_right_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    autohide_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    test_notif_item: Mutex<Option<MenuItem<tauri::Wry>>>,
    quit_item: Mutex<Option<MenuItem<tauri::Wry>>>,
}

impl TrayMenuState {
    fn set_menu_text(slot: &Mutex<Option<MenuItem<tauri::Wry>>>, text: &str) {
        if let Ok(g) = slot.lock() {
            if let Some(ref item) = *g {
                let _ = item.set_text(text);
            }
        }
    }

    fn set_check_text(slot: &Mutex<Option<CheckMenuItem<tauri::Wry>>>, text: &str) {
        if let Ok(g) = slot.lock() {
            if let Some(ref item) = *g {
                let _ = item.set_text(text);
            }
        }
    }

    fn apply_locale(&self, is_en: bool) {
        if is_en {
            Self::set_menu_text(&self.shelf_item, "File Shelf");
            Self::set_menu_text(&self.mta_item, "Mi / OPPO / vivo Share (MTA)");
            Self::set_menu_text(&self.ports_item, "Dev Ports");
            Self::set_menu_text(&self.timer_item, "Timer / Pomodoro");
            Self::set_menu_text(&self.clipboard_item, "Clipboard History (Alt+V)");
            Self::set_menu_text(&self.settings_item, "Settings");
            Self::set_menu_text(&self.toggle_item, "Show / Hide Island");
            Self::set_check_text(&self.glass_item, "Theme: Glass");
            Self::set_check_text(&self.solid_item, "Theme: Solid (Black)");
            Self::set_check_text(&self.pos_left_item, "Position: Left");
            Self::set_check_text(&self.pos_center_item, "Position: Center");
            Self::set_check_text(&self.pos_right_item, "Position: Right");
            Self::set_check_text(&self.autohide_item, "Hide in Fullscreen");
            Self::set_menu_text(&self.test_notif_item, "Test notification");
            Self::set_menu_text(&self.quit_item, "Quit");
        } else {
            Self::set_menu_text(&self.shelf_item, "Scaffale file");
            Self::set_menu_text(&self.mta_item, "Mi / OPPO / vivo Share (MTA)");
            Self::set_menu_text(&self.ports_item, "Dev Ports");
            Self::set_menu_text(&self.timer_item, "Timer / Pomodoro");
            Self::set_menu_text(&self.clipboard_item, "Cronologia appunti (Alt+V)");
            Self::set_menu_text(&self.settings_item, "Impostazioni");
            Self::set_menu_text(&self.toggle_item, "Mostra / Nascondi Island");
            Self::set_check_text(&self.glass_item, "Tema: Glass (Vetro)");
            Self::set_check_text(&self.solid_item, "Tema: Solido (Nero)");
            Self::set_check_text(&self.pos_left_item, "Posizione: Sinistra");
            Self::set_check_text(&self.pos_center_item, "Posizione: Centro");
            Self::set_check_text(&self.pos_right_item, "Posizione: Destra");
            Self::set_check_text(&self.autohide_item, "Nascondi in Fullscreen");
            Self::set_menu_text(&self.test_notif_item, "Test notifica");
            Self::set_menu_text(&self.quit_item, "Esci");
        }
    }

    fn sync_position_checks(&self, pos: IslandPosition) {
        if let Ok(g) = self.pos_left_item.lock() {
            if let Some(ref item) = *g {
                let _ = item.set_checked(pos == IslandPosition::Left);
            }
        }
        if let Ok(g) = self.pos_center_item.lock() {
            if let Some(ref item) = *g {
                let _ = item.set_checked(pos == IslandPosition::Center);
            }
        }
        if let Ok(g) = self.pos_right_item.lock() {
            if let Some(ref item) = *g {
                let _ = item.set_checked(pos == IslandPosition::Right);
            }
        }
    }

    fn sync_autohide_check(&self, enabled: bool) {
        if let Ok(g) = self.autohide_item.lock() {
            if let Some(ref item) = *g {
                let _ = item.set_checked(enabled);
            }
        }
    }
}

#[tauri::command]
fn get_media_state(state: State<'_, MediaManagerState>) -> MediaState {
    state.current.lock().map(|g| g.clone()).unwrap_or_default()
}

#[tauri::command]
fn media_play_pause(state: State<'_, MediaManagerState>) {
    let _ = state.tx.send(MediaCommand::PlayPause);
}

#[tauri::command]
fn media_next(state: State<'_, MediaManagerState>) {
    let _ = state.tx.send(MediaCommand::Next);
}

#[tauri::command]
fn media_previous(state: State<'_, MediaManagerState>) {
    let _ = state.tx.send(MediaCommand::Previous);
}

#[tauri::command]
fn media_seek(state: State<'_, MediaManagerState>, position_secs: f64) {
    let _ = state.tx.send(MediaCommand::Seek(position_secs));
}

#[tauri::command]
fn update_hit_box(
    state: State<'_, Arc<WindowOverlayState>>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    if let Ok(mut hb) = state.hit_box.lock() {
        *hb = HitBox {
            x,
            y,
            width,
            height,
        };
    }
}

#[tauri::command]
fn set_backdrop_mode(
    app: AppHandle,
    state: State<'_, Arc<BackdropState>>,
    active: bool,
    live_desktop: bool,
) {
    state.set_mode(&app, active, live_desktop);
}

#[tauri::command]
fn sync_theme_menu(state: State<'_, Arc<TrayMenuState>>, theme: String) {
    let is_glass = theme != "solid";
    if let Ok(g) = state.glass_item.lock() {
        if let Some(ref item) = *g {
            let _ = item.set_checked(is_glass);
        }
    }
    if let Ok(s) = state.solid_item.lock() {
        if let Some(ref item) = *s {
            let _ = item.set_checked(!is_glass);
        }
    }
}

#[tauri::command]
fn set_island_position(
    app: AppHandle,
    overlay: State<'_, Arc<WindowOverlayState>>,
    tray: State<'_, Arc<TrayMenuState>>,
    backdrop: State<'_, Arc<BackdropState>>,
    position: String,
    animate: Option<bool>,
) {
    let pos = IslandPosition::from_str(&position);
    if let Ok(mut guard) = overlay.position.lock() {
        *guard = pos;
    }
    tray.sync_position_checks(pos);
    if let Some(win) = app.get_webview_window("island") {
        window::position_island(&win, pos, animate.unwrap_or(true));
    }
    backdrop.request_refresh();
}

#[tauri::command]
fn set_auto_hide_fullscreen(
    overlay: State<'_, Arc<WindowOverlayState>>,
    tray: State<'_, Arc<TrayMenuState>>,
    enabled: bool,
) {
    overlay.auto_hide_fullscreen.store(enabled, Ordering::Relaxed);
    tray.sync_autohide_check(enabled);
}

#[tauri::command]
fn set_suppress_windows_banners(state: State<'_, NotificationSettingsState>, enabled: bool) {
    state
        .suppress_native_banners
        .store(enabled, Ordering::Relaxed);
}

#[tauri::command]
fn set_app_locale(
    locale_state: State<'_, LocaleState>,
    tray: State<'_, Arc<TrayMenuState>>,
    locale: String,
) {
    let is_en = locale.eq_ignore_ascii_case("en");
    locale_state.is_en.store(is_en, Ordering::Relaxed);
    tray.apply_locale(is_en);
}

#[tauri::command]
fn trigger_test_notification(app: AppHandle, locale: State<'_, LocaleState>) {
    notifications::emit_test_notification(app, locale.is_en());
}

#[tauri::command]
fn open_notification_app(app_id: String, app_name: String) {
    std::thread::spawn(move || {
        notifications::open_notification_app(&app_id, &app_name);
    });
}

#[tauri::command]
fn begin_pill_drag(
    app: AppHandle,
    overlay: State<'_, Arc<WindowOverlayState>>,
    tray: State<'_, Arc<TrayMenuState>>,
) {
    let tray_ref = Arc::clone(&tray);
    window::begin_interactive_pill_drag(app, Arc::clone(&overlay), move |snapped| {
        tray_ref.sync_position_checks(snapped);
    });
}

#[tauri::command]
fn open_quick_share_download() {
    quickshare::open_download_page();
}

// --- Clipboard History commands ---
#[tauri::command]
fn get_clipboard_history(state: State<'_, ClipboardHistoryState>) -> Vec<ClipboardEntry> {
    state.get_items()
}

#[tauri::command]
fn clipboard_copy_item(
    app: AppHandle,
    state: State<'_, ClipboardHistoryState>,
    id: u64,
) -> bool {
    state.copy_item(&app, id)
}

#[tauri::command]
fn clipboard_delete_item(app: AppHandle, state: State<'_, ClipboardHistoryState>, id: u64) {
    state.delete_item(&app, id);
}

#[tauri::command]
fn clipboard_clear_history(app: AppHandle, state: State<'_, ClipboardHistoryState>) {
    state.clear(&app);
}

// --- File Shelf commands ---
#[tauri::command]
fn get_shelf_items(state: State<'_, Arc<FileShelfState>>) -> Vec<ShelfItem> {
    state.get_items()
}

#[tauri::command]
fn shelf_copy_file(app: AppHandle, state: State<'_, Arc<FileShelfState>>, id: u64) -> bool {
    state.copy_file_to_clipboard(&app, id)
}

#[tauri::command]
fn shelf_copy_all(app: AppHandle, state: State<'_, Arc<FileShelfState>>) -> bool {
    state.copy_all_to_clipboard(&app)
}

#[tauri::command]
fn shelf_open_file(state: State<'_, Arc<FileShelfState>>, id: u64) {
    if let Some(p) = state.get_path(id) {
        shelf::open_path_in_os(&p);
    }
}

#[tauri::command]
fn shelf_reveal_file(state: State<'_, Arc<FileShelfState>>, id: u64) {
    if let Some(p) = state.get_path(id) {
        shelf::reveal_in_explorer(&p);
    }
}

#[tauri::command]
fn shelf_send_quickshare(
    app: AppHandle,
    state: State<'_, Arc<FileShelfState>>,
    locale: State<'_, LocaleState>,
    id: u64,
) -> bool {
    let Some(p) = state.get_path(id) else {
        return false;
    };
    if !p.exists() {
        return false;
    }
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let is_en = locale.is_en();
    let handle = app.clone();
    std::thread::spawn(move || {
        let _ = handle.emit(
            "quickshare-drag",
            FileDropPayload {
                state: "sending".into(),
                target: "quickshare".into(),
                count: 1,
                names: vec![name.clone()],
                message: Some(if is_en {
                    "Opening Quick Share...".into()
                } else {
                    "Apertura Quick Share...".into()
                }),
                installed: true,
            },
        );
        let res = quickshare::send_files(&[p], is_en);
        let _ = handle.emit(
            "quickshare-drag",
            FileDropPayload {
                state: if res.ok {
                    "sent".into()
                } else {
                    "error".into()
                },
                target: "quickshare".into(),
                count: res.file_count,
                names: vec![name],
                message: Some(res.message),
                installed: res.installed,
            },
        );
    });
    true
}

#[tauri::command]
fn shelf_send_all_quickshare(
    app: AppHandle,
    state: State<'_, Arc<FileShelfState>>,
    locale: State<'_, LocaleState>,
) -> bool {
    let paths = state.get_valid_paths();
    if paths.is_empty() {
        return false;
    }
    let count = paths.len();
    let names: Vec<String> = paths
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .take(3)
        .collect();
    let is_en = locale.is_en();
    let handle = app.clone();
    std::thread::spawn(move || {
        let _ = handle.emit(
            "quickshare-drag",
            FileDropPayload {
                state: "sending".into(),
                target: "quickshare".into(),
                count,
                names: names.clone(),
                message: Some(if is_en {
                    "Opening Quick Share...".into()
                } else {
                    "Apertura Quick Share...".into()
                }),
                installed: true,
            },
        );
        let res = quickshare::send_files(&paths, is_en);
        let _ = handle.emit(
            "quickshare-drag",
            FileDropPayload {
                state: if res.ok {
                    "sent".into()
                } else {
                    "error".into()
                },
                target: "quickshare".into(),
                count: res.file_count,
                names,
                message: Some(res.message),
                installed: res.installed,
            },
        );
    });
    true
}

#[tauri::command]
fn shelf_share_nearby(
    app: AppHandle,
    state: State<'_, Arc<FileShelfState>>,
    locale: State<'_, LocaleState>,
    id: u64,
) -> bool {
    if let Some(p) = state.get_path(id) {
        if !p.exists() {
            return false;
        }
        let handle = app.clone();
        let is_en = locale.is_en();
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        std::thread::spawn(move || {
            let res = nearby::share_files_native(&handle, &[p], is_en);
            if !res.ok {
                let _ = handle.emit(
                    "quickshare-drag",
                    FileDropPayload {
                        state: "error".into(),
                        target: "nearby".into(),
                        count: 1,
                        names: vec![name],
                        message: Some(res.message),
                        installed: true,
                    },
                );
            }
        });
        return true;
    }
    false
}

#[tauri::command]
fn shelf_share_all_nearby(
    app: AppHandle,
    state: State<'_, Arc<FileShelfState>>,
    locale: State<'_, LocaleState>,
) -> bool {
    let paths = state.get_valid_paths();
    if paths.is_empty() {
        return false;
    }
    let count = paths.len();
    let is_en = locale.is_en();
    let handle = app.clone();
    std::thread::spawn(move || {
        let res = nearby::share_files_native(&handle, &paths, is_en);
        if !res.ok {
            let _ = handle.emit(
                "quickshare-drag",
                FileDropPayload {
                    state: "error".into(),
                    target: "nearby".into(),
                    count,
                    names: vec![],
                    message: Some(res.message),
                    installed: true,
                },
            );
        }
    });
    true
}

#[tauri::command]
fn shelf_remove_item(app: AppHandle, state: State<'_, Arc<FileShelfState>>, id: u64) {
    state.remove_item(&app, id);
}

#[tauri::command]
fn shelf_clear(app: AppHandle, state: State<'_, Arc<FileShelfState>>) {
    state.clear(&app);
}

#[tauri::command]
fn shelf_start_drag(
    app: AppHandle,
    state: State<'_, Arc<FileShelfState>>,
    overlay: State<'_, Arc<WindowOverlayState>>,
    id: u64,
) {
    if let Some(p) = state.get_path(id) {
        shelf::start_drag_out(app, vec![p], Arc::clone(&overlay.is_dragging_out));
    }
}

// --- Dev Ports Monitor commands ---
#[tauri::command]
fn get_dev_ports() -> Vec<DevPortEntry> {
    devports::scan_dev_ports()
}

#[tauri::command]
fn open_dev_port(port: u16) {
    devports::open_localhost_port(port);
}

#[tauri::command]
fn kill_dev_port(app: AppHandle, pid: u32) -> bool {
    let ok = devports::kill_process_by_pid(pid);
    if ok {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(250));
            let ports = devports::scan_dev_ports();
            let _ = app.emit("dev-ports", &ports);
        });
    }
    ok
}

// --- Hardware & System commands ---
#[tauri::command]
fn get_privacy_status() -> PrivacyStatus {
    hardware::read_privacy_status()
}

#[tauri::command]
fn set_system_volume(level: f32) -> Option<VolumeState> {
    hardware::set_system_volume(level)
}

#[tauri::command]
fn toggle_system_mute() -> Option<VolumeState> {
    hardware::toggle_system_mute()
}

#[tauri::command]
fn get_autostart_enabled() -> bool {
    system::is_autostart_enabled()
}

#[tauri::command]
fn set_autostart_enabled(enabled: bool) -> bool {
    system::set_autostart_enabled(enabled)
}

// --- Mutual Transmission Alliance (Chinese ROM Share: Xiaomi / OPPO / vivo / OnePlus / Realme) ---
#[tauri::command]
fn mta_get_capabilities(
    state: State<'_, Arc<MtaState>>,
    locale: State<'_, LocaleState>,
) -> MtaCapabilities {
    state.capabilities(locale.is_en())
}

#[tauri::command]
fn mta_start_scan(app: AppHandle, state: State<'_, Arc<MtaState>>) -> bool {
    mta::start_scan(app, Arc::clone(&state))
}

#[tauri::command]
fn mta_restart_scan(app: AppHandle, state: State<'_, Arc<MtaState>>) -> bool {
    mta::restart_scan(app, Arc::clone(&state))
}

#[tauri::command]
fn mta_stop_scan(state: State<'_, Arc<MtaState>>) {
    mta::stop_scan(&state);
}

#[tauri::command]
fn mta_get_devices(state: State<'_, Arc<MtaState>>) -> Vec<MtaDevice> {
    state.get_devices()
}

#[tauri::command]
fn mta_get_transfer_state(state: State<'_, Arc<MtaState>>) -> MtaTransferState {
    state.get_transfer()
}

#[tauri::command]
fn mta_send_shelf(
    app: AppHandle,
    mta_state: State<'_, Arc<MtaState>>,
    shelf_state: State<'_, Arc<FileShelfState>>,
    locale: State<'_, LocaleState>,
    ble_address: u64,
    shelf_id: Option<u64>,
) -> bool {
    let paths: Vec<std::path::PathBuf> = if let Some(id) = shelf_id {
        shelf_state
            .get_path(id)
            .into_iter()
            .filter(|p| p.exists())
            .collect()
    } else {
        shelf_state.get_valid_paths()
    };
    if paths.is_empty() {
        return false;
    }
    mta::send_files_to_device(app, Arc::clone(&mta_state), ble_address, paths, locale.is_en())
}

#[tauri::command]
fn mta_send_paths(
    app: AppHandle,
    mta_state: State<'_, Arc<MtaState>>,
    locale: State<'_, LocaleState>,
    ble_address: u64,
    paths: Vec<String>,
) -> bool {
    let valid: Vec<std::path::PathBuf> = paths
        .into_iter()
        .map(std::path::PathBuf::from)
        .filter(|p| p.exists())
        .collect();
    if valid.is_empty() {
        return false;
    }
    mta::send_files_to_device(app, Arc::clone(&mta_state), ble_address, valid, locale.is_en())
}

#[tauri::command]
fn mta_cancel_transfer(
    app: AppHandle,
    state: State<'_, Arc<MtaState>>,
    locale: State<'_, LocaleState>,
) {
    state.cancel_transfer(&app, locale.is_en());
}

#[tauri::command]
fn mta_reset_transfer(app: AppHandle, state: State<'_, Arc<MtaState>>) -> bool {
    state.reset_transfer(&app)
}

fn resolve_drop_target(
    win: &tauri::WebviewWindow,
    pos: IslandPosition,
    phys_x: f64,
) -> &'static str {
    let scale = win.scale_factor().unwrap_or(1.0);
    let local_x = phys_x / scale;
    let origin = match pos {
        IslandPosition::Left => 8.0,
        IslandPosition::Center => 8.0,
        IslandPosition::Right => 8.0,
    };
    let rel = (local_x - origin).max(0.0);
    if rel < 111.0 {
        "quickshare"
    } else if rel < 222.0 {
        "mta"
    } else if rel < 333.0 {
        "nearby"
    } else {
        "shelf"
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    system::enforce_single_instance();

    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();

            let is_en_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
            app.manage(LocaleState {
                is_en: Arc::clone(&is_en_flag),
            });

            // 1. Setup overlay window position, styles & 4-Zone Drop Bar
            let overlay_state = Arc::new(WindowOverlayState::new());
            app.manage(Arc::clone(&overlay_state));

            let shelf_state = Arc::new(FileShelfState::new());
            app.manage(Arc::clone(&shelf_state));

            let mta_state = Arc::new(MtaState::new());
            app.manage(Arc::clone(&mta_state));

            if let Some(island) = app.get_webview_window("island") {
                window::position_island(&island, IslandPosition::Center, false);
                window::apply_windows_overlay_styles(&island);

                let drag_handle = handle.clone();
                let drag_overlay = Arc::clone(&overlay_state);
                let drag_shelf = Arc::clone(&shelf_state);
                let drag_locale = Arc::clone(&is_en_flag);
                let drag_win = island.clone();
                // (count, names, target, quickshare_installed_cached)
                let drag_meta: Arc<Mutex<(usize, Vec<String>, String, bool)>> =
                    Arc::new(Mutex::new((0, Vec::new(), "quickshare".into(), true)));

                island.on_window_event(move |event| {
                    if let WindowEvent::DragDrop(dd) = event {
                        if drag_overlay.is_dragging_out.load(Ordering::Relaxed) {
                            return;
                        }
                        match dd {
                            DragDropEvent::Enter { paths, position } => {
                                drag_overlay.is_dragging_files.store(true, Ordering::Relaxed);
                                let names: Vec<String> = paths
                                    .iter()
                                    .filter_map(|p| {
                                        p.file_name().map(|n| n.to_string_lossy().into_owned())
                                    })
                                    .take(3)
                                    .collect();
                                let cur_pos = *drag_overlay.position.lock().unwrap();
                                let target = resolve_drop_target(&drag_win, cur_pos, position.x);
                                let qs_installed = quickshare::find_quick_share_exe().is_some();
                                if let Ok(mut m) = drag_meta.lock() {
                                    *m = (paths.len(), names.clone(), target.into(), qs_installed);
                                }
                                let _ = drag_handle.emit(
                                    "quickshare-drag",
                                    FileDropPayload {
                                        state: "enter".into(),
                                        target: target.into(),
                                        count: paths.len(),
                                        names,
                                        message: None,
                                        installed: qs_installed,
                                    },
                                );
                            }
                            DragDropEvent::Over { position } => {
                                let cur_pos = *drag_overlay.position.lock().unwrap();
                                let target = resolve_drop_target(&drag_win, cur_pos, position.x);
                                let mut changed = false;
                                let mut snapshot = (0usize, Vec::new(), true);
                                if let Ok(mut m) = drag_meta.lock() {
                                    if m.2 != target {
                                        m.2 = target.into();
                                        changed = true;
                                        snapshot = (m.0, m.1.clone(), m.3);
                                    }
                                }
                                if changed {
                                    let _ = drag_handle.emit(
                                        "quickshare-drag",
                                        FileDropPayload {
                                            state: "enter".into(),
                                            target: target.into(),
                                            count: snapshot.0,
                                            names: snapshot.1,
                                            message: None,
                                            installed: snapshot.2,
                                        },
                                    );
                                }
                            }
                            DragDropEvent::Leave => {
                                drag_overlay.is_dragging_files.store(false, Ordering::Relaxed);
                                let _ = drag_handle.emit(
                                    "quickshare-drag",
                                    FileDropPayload {
                                        state: "leave".into(),
                                        target: "quickshare".into(),
                                        count: 0,
                                        names: vec![],
                                        message: None,
                                        installed: true,
                                    },
                                );
                            }
                            DragDropEvent::Drop { paths, position } => {
                                drag_overlay.is_dragging_files.store(false, Ordering::Relaxed);
                                let cur_pos = *drag_overlay.position.lock().unwrap();
                                let target = resolve_drop_target(&drag_win, cur_pos, position.x);
                                let dropped = paths.clone();
                                let names: Vec<String> = dropped
                                    .iter()
                                    .filter_map(|p| {
                                        p.file_name().map(|n| n.to_string_lossy().into_owned())
                                    })
                                    .take(3)
                                    .collect();
                                let count = dropped.len();
                                let emit_handle = drag_handle.clone();
                                let is_en = drag_locale.load(Ordering::Relaxed);

                                if target == "shelf" {
                                    let added = drag_shelf.add_paths(&emit_handle, &dropped);
                                    let _ = emit_handle.emit(
                                        "quickshare-drag",
                                        FileDropPayload {
                                            state: "parked".into(),
                                            target: "shelf".into(),
                                            count: added,
                                            names,
                                            message: None,
                                            installed: true,
                                        },
                                    );
                                } else if target == "mta" {
                                    let path_strings: Vec<String> = dropped
                                        .iter()
                                        .filter(|p| p.exists())
                                        .map(|p| p.to_string_lossy().into_owned())
                                        .collect();
                                    let all_names: Vec<String> = dropped
                                        .iter()
                                        .filter(|p| p.exists())
                                        .filter_map(|p| {
                                            p.file_name().map(|n| n.to_string_lossy().into_owned())
                                        })
                                        .collect();
                                    let _ = emit_handle.emit(
                                        "quickshare-drag",
                                        FileDropPayload {
                                            state: "leave".into(),
                                            target: "mta".into(),
                                            count: 0,
                                            names: vec![],
                                            message: None,
                                            installed: true,
                                        },
                                    );
                                    if !path_strings.is_empty() {
                                        let _ = emit_handle.emit(
                                            "mta-drop-files",
                                            MtaDropFilesPayload {
                                                paths: path_strings,
                                                names: all_names,
                                            },
                                        );
                                    }
                                } else if target == "nearby" {
                                    let _ = emit_handle.emit(
                                        "quickshare-drag",
                                        FileDropPayload {
                                            state: "sending".into(),
                                            target: "nearby".into(),
                                            count,
                                            names: names.clone(),
                                            message: Some(if is_en {
                                                "Opening Share...".into()
                                            } else {
                                                "Apertura Condivisione...".into()
                                            }),
                                            installed: true,
                                        },
                                    );

                                    std::thread::spawn(move || {
                                        let res = nearby::share_files_native(
                                            &emit_handle,
                                            &dropped,
                                            is_en,
                                        );
                                        let _ = emit_handle.emit(
                                            "quickshare-drag",
                                            FileDropPayload {
                                                state: if res.ok {
                                                    "sent".into()
                                                } else {
                                                    "error".into()
                                                },
                                                target: "nearby".into(),
                                                count: res.file_count,
                                                names,
                                                message: Some(res.message),
                                                installed: true,
                                            },
                                        );
                                    });
                                } else {
                                    let _ = emit_handle.emit(
                                        "quickshare-drag",
                                        FileDropPayload {
                                            state: "sending".into(),
                                            target: "quickshare".into(),
                                            count,
                                            names: names.clone(),
                                            message: Some(if is_en {
                                                "Opening Quick Share...".into()
                                            } else {
                                                "Apertura Quick Share...".into()
                                            }),
                                            installed: true,
                                        },
                                    );

                                    std::thread::spawn(move || {
                                        let res = quickshare::send_files(&dropped, is_en);
                                        let _ = emit_handle.emit(
                                            "quickshare-drag",
                                            FileDropPayload {
                                                state: if res.ok {
                                                    "sent".into()
                                                } else {
                                                    "error".into()
                                                },
                                                target: "quickshare".into(),
                                                count: res.file_count,
                                                names,
                                                message: Some(res.message),
                                                installed: res.installed,
                                            },
                                        );
                                    });
                                }
                            }
                            _ => {}
                        }
                    }
                });
            }
            window::start_overlay_watcher(handle.clone(), Arc::clone(&overlay_state));

            // 2. Start Windows GSMTC media engine & WASAPI live audio visualizer
            let media_state = media::start_media_service(handle.clone());
            audio::start_audio_visualizer(handle.clone(), Arc::clone(&media_state.is_playing_flag));
            app.manage(media_state);

            // 3. Start Windows App Notifications listener
            let suppress_native = Arc::new(std::sync::atomic::AtomicBool::new(true));
            app.manage(NotificationSettingsState {
                suppress_native_banners: Arc::clone(&suppress_native),
            });
            notifications::start_notification_listener(handle.clone(), suppress_native);

            // 4. Start Windows Clipboard History watcher
            let clipboard_state = clipboard::start_clipboard_watcher(handle.clone());
            app.manage(clipboard_state);

            // 5. Start Hardware monitors, Dev Ports monitor, Backdrop capture & Global Hotkeys (Alt+V)
            let backdrop_state = backdrop::start_backdrop_service(handle.clone());
            app.manage(Arc::clone(&backdrop_state));
            hardware::start_hardware_monitors(handle.clone());
            devports::start_dev_ports_monitor(handle.clone());
            system::start_global_hotkeys(handle.clone(), Arc::clone(&overlay_state.user_hidden));

            // 6. Build System Tray menu
            let shelf_item = MenuItem::with_id(
                app,
                "open_shelf",
                "Scaffale file",
                true,
                None::<&str>,
            )?;
            let mta_item = MenuItem::with_id(
                app,
                "open_mta",
                "Mi / OPPO / vivo Share (MTA)",
                true,
                None::<&str>,
            )?;
            let ports_item = MenuItem::with_id(
                app,
                "open_ports",
                "Dev Ports",
                true,
                None::<&str>,
            )?;
            let timer_item = MenuItem::with_id(
                app,
                "open_timer",
                "Timer / Pomodoro",
                true,
                None::<&str>,
            )?;
            let clipboard_item = MenuItem::with_id(
                app,
                "open_clipboard",
                "Cronologia appunti (Alt+V)",
                true,
                None::<&str>,
            )?;
            let settings_item =
                MenuItem::with_id(app, "open_settings", "Impostazioni", true, None::<&str>)?;
            let toggle_item =
                MenuItem::with_id(app, "toggle", "Mostra / Nascondi Island", true, None::<&str>)?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let theme_glass_item = CheckMenuItem::with_id(
                app,
                "theme_glass",
                "Tema: Glass (Vetro)",
                true,
                true,
                None::<&str>,
            )?;
            let theme_solid_item = CheckMenuItem::with_id(
                app,
                "theme_solid",
                "Tema: Solido (Nero)",
                true,
                false,
                None::<&str>,
            )?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let pos_left_item = CheckMenuItem::with_id(
                app,
                "pos_left",
                "Posizione: Sinistra",
                true,
                false,
                None::<&str>,
            )?;
            let pos_center_item = CheckMenuItem::with_id(
                app,
                "pos_center",
                "Posizione: Centro",
                true,
                true,
                None::<&str>,
            )?;
            let pos_right_item = CheckMenuItem::with_id(
                app,
                "pos_right",
                "Posizione: Destra",
                true,
                false,
                None::<&str>,
            )?;
            let sep3 = PredefinedMenuItem::separator(app)?;
            let autohide_item = CheckMenuItem::with_id(
                app,
                "autohide",
                "Nascondi in Fullscreen",
                true,
                true,
                None::<&str>,
            )?;
            let test_notif_item =
                MenuItem::with_id(app, "test_notif", "Test notifica", true, None::<&str>)?;
            let sep4 = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "Esci", true, None::<&str>)?;

            let tray_state = Arc::new(TrayMenuState {
                shelf_item: Mutex::new(Some(shelf_item.clone())),
                mta_item: Mutex::new(Some(mta_item.clone())),
                ports_item: Mutex::new(Some(ports_item.clone())),
                timer_item: Mutex::new(Some(timer_item.clone())),
                clipboard_item: Mutex::new(Some(clipboard_item.clone())),
                settings_item: Mutex::new(Some(settings_item.clone())),
                toggle_item: Mutex::new(Some(toggle_item.clone())),
                glass_item: Mutex::new(Some(theme_glass_item.clone())),
                solid_item: Mutex::new(Some(theme_solid_item.clone())),
                pos_left_item: Mutex::new(Some(pos_left_item.clone())),
                pos_center_item: Mutex::new(Some(pos_center_item.clone())),
                pos_right_item: Mutex::new(Some(pos_right_item.clone())),
                autohide_item: Mutex::new(Some(autohide_item.clone())),
                test_notif_item: Mutex::new(Some(test_notif_item.clone())),
                quit_item: Mutex::new(Some(quit_item.clone())),
            });
            app.manage(Arc::clone(&tray_state));

            let menu = Menu::with_items(
                app,
                &[
                    &shelf_item,
                    &mta_item,
                    &ports_item,
                    &timer_item,
                    &clipboard_item,
                    &settings_item,
                    &toggle_item,
                    &sep1,
                    &theme_glass_item,
                    &theme_solid_item,
                    &sep2,
                    &pos_left_item,
                    &pos_center_item,
                    &pos_right_item,
                    &sep3,
                    &autohide_item,
                    &test_notif_item,
                    &sep4,
                    &quit_item,
                ],
            )?;

            let tray_overlay = Arc::clone(&overlay_state);
            let tray_state_cb = Arc::clone(&tray_state);
            let tray_locale = Arc::clone(&is_en_flag);
            let glass_ref = theme_glass_item.clone();
            let solid_ref = theme_solid_item.clone();

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Cool Widgets — Dynamic Island")
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "open_shelf" => {
                        tray_overlay.user_hidden.store(false, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", false);
                        let _ = app.emit("open-shelf", ());
                    }
                    "open_mta" => {
                        tray_overlay.user_hidden.store(false, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", false);
                        let _ = app.emit("open-mta", ());
                    }
                    "open_ports" => {
                        tray_overlay.user_hidden.store(false, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", false);
                        let _ = app.emit("open-ports", ());
                    }
                    "open_timer" => {
                        tray_overlay.user_hidden.store(false, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", false);
                        let _ = app.emit("open-timer", ());
                    }
                    "open_clipboard" => {
                        tray_overlay.user_hidden.store(false, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", false);
                        let _ = app.emit("open-clipboard", ());
                    }
                    "open_settings" => {
                        tray_overlay.user_hidden.store(false, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", false);
                        let _ = app.emit("open-settings", ());
                    }
                    "toggle" => {
                        let was_hidden = tray_overlay.user_hidden.fetch_xor(true, Ordering::Relaxed);
                        let _ = app.emit("user-hidden-changed", !was_hidden);
                    }
                    "theme_glass" => {
                        let _ = glass_ref.set_checked(true);
                        let _ = solid_ref.set_checked(false);
                        let _ = app.emit("theme-changed", "glass");
                    }
                    "theme_solid" => {
                        let _ = glass_ref.set_checked(false);
                        let _ = solid_ref.set_checked(true);
                        let _ = app.emit("theme-changed", "solid");
                    }
                    "pos_left" | "pos_center" | "pos_right" => {
                        let pos = match event.id.as_ref() {
                            "pos_left" => IslandPosition::Left,
                            "pos_right" => IslandPosition::Right,
                            _ => IslandPosition::Center,
                        };
                        if let Ok(mut g) = tray_overlay.position.lock() {
                            *g = pos;
                        }
                        tray_state_cb.sync_position_checks(pos);
                        let _ = app.emit("position-changed", pos.as_str());
                        if let Some(win) = app.get_webview_window("island") {
                            window::position_island(&win, pos, true);
                        }
                    }
                    "autohide" => {
                        let prev = tray_overlay
                            .auto_hide_fullscreen
                            .fetch_xor(true, Ordering::Relaxed);
                        let next = !prev;
                        tray_state_cb.sync_autohide_check(next);
                        let _ = app.emit("autohide-changed", next);
                    }
                    "test_notif" => {
                        notifications::emit_test_notification(
                            app.clone(),
                            tray_locale.load(Ordering::Relaxed),
                        );
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_media_state,
            media_play_pause,
            media_next,
            media_previous,
            media_seek,
            update_hit_box,
            set_backdrop_mode,
            sync_theme_menu,
            set_island_position,
            set_auto_hide_fullscreen,
            set_suppress_windows_banners,
            set_app_locale,
            trigger_test_notification,
            open_notification_app,
            begin_pill_drag,
            open_quick_share_download,
            get_clipboard_history,
            clipboard_copy_item,
            clipboard_delete_item,
            clipboard_clear_history,
            get_shelf_items,
            shelf_copy_file,
            shelf_copy_all,
            shelf_open_file,
            shelf_reveal_file,
            shelf_send_quickshare,
            shelf_send_all_quickshare,
            shelf_share_nearby,
            shelf_share_all_nearby,
            shelf_remove_item,
            shelf_clear,
            shelf_start_drag,
            get_dev_ports,
            open_dev_port,
            kill_dev_port,
            get_privacy_status,
            set_system_volume,
            toggle_system_mute,
            get_autostart_enabled,
            set_autostart_enabled,
            mta_get_capabilities,
            mta_start_scan,
            mta_restart_scan,
            mta_stop_scan,
            mta_get_devices,
            mta_get_transfer_state,
            mta_send_shelf,
            mta_send_paths,
            mta_cancel_transfer,
            mta_reset_transfer
        ])
        .run(tauri::generate_context!())
        .expect("error while running Cool Widgets");
}
