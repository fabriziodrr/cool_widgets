mod audio;
mod clipboard;
mod media;
mod notifications;
mod quickshare;
mod window;

use clipboard::{ClipboardEntry, ClipboardHistoryState};
use media::{MediaCommand, MediaManagerState, MediaState};
use serde::Serialize;
use std::sync::{atomic::Ordering, Arc, Mutex};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent,
};
use window::{HitBox, IslandPosition, WindowOverlayState};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct QuickShareDragPayload {
    state: String,
    count: usize,
    names: Vec<String>,
    message: Option<String>,
    installed: bool,
}

struct NotificationSettingsState {
    suppress_native_banners: Arc<std::sync::atomic::AtomicBool>,
}

struct TrayMenuState {
    glass_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    solid_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    pos_left_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    pos_center_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    pos_right_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
    autohide_item: Mutex<Option<CheckMenuItem<tauri::Wry>>>,
}

impl TrayMenuState {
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
fn set_suppress_windows_banners(
    state: State<'_, NotificationSettingsState>,
    enabled: bool,
) {
    state
        .suppress_native_banners
        .store(enabled, Ordering::Relaxed);
}

#[tauri::command]
fn trigger_test_notification(app: AppHandle) {
    notifications::emit_test_notification(app);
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();

            // 1. Setup overlay window position, styles & native drag-drop Quick Share listener
            let overlay_state = Arc::new(WindowOverlayState::new());
            app.manage(Arc::clone(&overlay_state));

            if let Some(island) = app.get_webview_window("island") {
                window::position_island(&island, IslandPosition::Center, false);
                window::apply_windows_overlay_styles(&island);

                let drag_handle = handle.clone();
                let drag_overlay = Arc::clone(&overlay_state);
                island.on_window_event(move |event| {
                    if let WindowEvent::DragDrop(dd) = event {
                        match dd {
                            DragDropEvent::Enter { paths, .. } => {
                                drag_overlay.is_dragging_files.store(true, Ordering::Relaxed);
                                let names: Vec<String> = paths
                                    .iter()
                                    .filter_map(|p| {
                                        p.file_name().map(|n| n.to_string_lossy().into_owned())
                                    })
                                    .take(3)
                                    .collect();
                                let _ = drag_handle.emit(
                                    "quickshare-drag",
                                    QuickShareDragPayload {
                                        state: "enter".into(),
                                        count: paths.len(),
                                        names,
                                        message: None,
                                        installed: quickshare::find_quick_share_exe().is_some(),
                                    },
                                );
                            }
                            DragDropEvent::Leave => {
                                drag_overlay.is_dragging_files.store(false, Ordering::Relaxed);
                                let _ = drag_handle.emit(
                                    "quickshare-drag",
                                    QuickShareDragPayload {
                                        state: "leave".into(),
                                        count: 0,
                                        names: vec![],
                                        message: None,
                                        installed: true,
                                    },
                                );
                            }
                            DragDropEvent::Drop { paths, .. } => {
                                drag_overlay.is_dragging_files.store(false, Ordering::Relaxed);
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

                                let _ = emit_handle.emit(
                                    "quickshare-drag",
                                    QuickShareDragPayload {
                                        state: "sending".into(),
                                        count,
                                        names: names.clone(),
                                        message: Some("Apertura Quick Share...".into()),
                                        installed: true,
                                    },
                                );

                                std::thread::spawn(move || {
                                    let res = quickshare::send_files(&dropped);
                                    let _ = emit_handle.emit(
                                        "quickshare-drag",
                                        QuickShareDragPayload {
                                            state: if res.ok {
                                                "sent".into()
                                            } else {
                                                "error".into()
                                            },
                                            count: res.file_count,
                                            names,
                                            message: Some(res.message),
                                            installed: res.installed,
                                        },
                                    );
                                });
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

            // 3. Start Windows App Notifications listener (wpndatabase.db + real Windows Shell icons + native banner suppressor)
            let suppress_native = Arc::new(std::sync::atomic::AtomicBool::new(true));
            app.manage(NotificationSettingsState {
                suppress_native_banners: Arc::clone(&suppress_native),
            });
            notifications::start_notification_listener(handle.clone(), suppress_native);

            // 4. Start Windows Clipboard History watcher
            let clipboard_state = clipboard::start_clipboard_watcher(handle.clone());
            app.manage(clipboard_state);

            // 5. Build System Tray menu
            let clipboard_item = MenuItem::with_id(
                app,
                "open_clipboard",
                "Cronologia appunti",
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
                glass_item: Mutex::new(Some(theme_glass_item.clone())),
                solid_item: Mutex::new(Some(theme_solid_item.clone())),
                pos_left_item: Mutex::new(Some(pos_left_item.clone())),
                pos_center_item: Mutex::new(Some(pos_center_item.clone())),
                pos_right_item: Mutex::new(Some(pos_right_item.clone())),
                autohide_item: Mutex::new(Some(autohide_item.clone())),
            });
            app.manage(Arc::clone(&tray_state));

            let menu = Menu::with_items(
                app,
                &[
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
            let glass_ref = theme_glass_item.clone();
            let solid_ref = theme_solid_item.clone();

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Cool Widgets — Dynamic Island")
                .on_menu_event(move |app, event| match event.id.as_ref() {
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
                        notifications::emit_test_notification(app.clone());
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
            sync_theme_menu,
            set_island_position,
            set_auto_hide_fullscreen,
            set_suppress_windows_banners,
            trigger_test_notification,
            begin_pill_drag,
            open_quick_share_download,
            get_clipboard_history,
            clipboard_copy_item,
            clipboard_delete_item,
            clipboard_clear_history
        ])
        .run(tauri::generate_context!())
        .expect("error while running Cool Widgets");
}
