#[cfg(windows)]
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
#[cfg(windows)]
use image::GenericImageView;
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    pub has_session: bool,
    pub is_playing: bool,
    pub is_spotify: bool,
    pub source_app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub artwork_data_url: Option<String>,
    pub accent_color: [u8; 3],
    pub accent_secondary: [u8; 3],
    pub position_secs: f64,
    pub duration_secs: f64,
    pub updated_at_ms: u64,
    pub can_play_pause: bool,
    pub can_next: bool,
    pub can_previous: bool,
    pub track_id: String,
}

impl Default for MediaState {
    fn default() -> Self {
        Self {
            has_session: false,
            is_playing: false,
            is_spotify: false,
            source_app: String::new(),
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            artwork_data_url: None,
            accent_color: [30, 215, 96],
            accent_secondary: [16, 185, 129],
            position_secs: 0.0,
            duration_secs: 0.0,
            updated_at_ms: now_ms(),
            can_play_pause: false,
            can_next: false,
            can_previous: false,
            track_id: String::new(),
        }
    }
}

#[derive(Debug)]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
    Seek(f64),
}

pub struct MediaManagerState {
    pub current: Arc<Mutex<MediaState>>,
    pub tx: mpsc::UnboundedSender<MediaCommand>,
    pub is_playing_flag: Arc<AtomicBool>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Extract vibrant primary & secondary accent RGB colors from album cover bytes,
/// and return a compact resized PNG data URL so the WebView renders smoothly.
#[cfg(windows)]
fn process_artwork(bytes: &[u8], is_spotify: bool) -> (Option<String>, [u8; 3], [u8; 3]) {
    let default_primary = if is_spotify {
        [30, 215, 96]
    } else {
        [99, 179, 237]
    };
    let default_secondary = if is_spotify {
        [18, 168, 120]
    } else {
        [139, 92, 246]
    };

    let Ok(img) = image::load_from_memory(bytes) else {
        return (None, default_primary, default_secondary);
    };

    // Downscale for fast color analysis
    let sample = img.thumbnail(36, 36);
    let (w, h) = sample.dimensions();

    let mut best_score = 0.0f32;
    let mut best_rgb = default_primary;
    let mut sum_r = 0.0f32;
    let mut sum_g = 0.0f32;
    let mut sum_b = 0.0f32;
    let mut weight_sum = 0.0f32;

    for y in 0..h {
        for x in 0..w {
            let p = sample.get_pixel(x, y);
            let r = p[0] as f32 / 255.0;
            let g = p[1] as f32 / 255.0;
            let b = p[2] as f32 / 255.0;

            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let delta = max - min;
            let l = (max + min) * 0.5;
            let s = if delta < 0.001 {
                0.0
            } else {
                delta / (1.0 - (2.0 * l - 1.0).abs())
            };

            // Favor vivid, mid-luminance colors so they glow beautifully on dark glass
            let lum_weight = 1.0 - ((l - 0.52).abs() * 1.8).min(1.0);
            let score = s * s * lum_weight;

            if score > 0.06 {
                sum_r += r * score;
                sum_g += g * score;
                sum_b += b * score;
                weight_sum += score;
            }

            if score > best_score {
                best_score = score;
                best_rgb = [p[0], p[1], p[2]];
            }
        }
    }

    let primary = if weight_sum > 0.5 {
        // Blend weighted average with peak vibrant color
        let avg_r = (sum_r / weight_sum * 255.0) as f32;
        let avg_g = (sum_g / weight_sum * 255.0) as f32;
        let avg_b = (sum_b / weight_sum * 255.0) as f32;
        [
            ((avg_r * 0.55 + best_rgb[0] as f32 * 0.45).clamp(40.0, 245.0)) as u8,
            ((avg_g * 0.55 + best_rgb[1] as f32 * 0.45).clamp(40.0, 245.0)) as u8,
            ((avg_b * 0.55 + best_rgb[2] as f32 * 0.45).clamp(40.0, 245.0)) as u8,
        ]
    } else if best_score > 0.08 {
        best_rgb
    } else {
        default_primary
    };

    // Derive a harmonious secondary tint (slightly warmer/cooler shift)
    let secondary = [
        (primary[0] as f32 * 0.72 + 45.0).min(255.0) as u8,
        (primary[1] as f32 * 0.68 + 30.0).min(255.0) as u8,
        (primary[2] as f32 * 0.85 + 55.0).min(255.0) as u8,
    ];

    // Resize artwork to crisp 180x180 PNG for fast UI rendering
    let display_img = img.thumbnail(180, 180);
    let mut out_buf = std::io::Cursor::new(Vec::new());
    let data_url = if display_img
        .write_to(&mut out_buf, image::ImageFormat::Png)
        .is_ok()
    {
        Some(format!(
            "data:image/png;base64,{}",
            BASE64.encode(out_buf.into_inner())
        ))
    } else {
        None
    };

    (data_url, primary, secondary)
}

#[cfg(windows)]
pub fn start_media_service(app: AppHandle) -> MediaManagerState {
    let current = Arc::new(Mutex::new(MediaState::default()));
    let is_playing_flag = Arc::new(AtomicBool::new(false));
    let (tx, mut rx) = mpsc::unbounded_channel::<MediaCommand>();

    let current_clone = Arc::clone(&current);
    let playing_clone = Arc::clone(&is_playing_flag);

    std::thread::Builder::new()
        .name("gsmtc-media-worker".into())
        .spawn(move || {
            use windows::Media::Control::{
                GlobalSystemMediaTransportControlsSession,
                GlobalSystemMediaTransportControlsSessionManager,
                GlobalSystemMediaTransportControlsSessionPlaybackStatus,
            };
            use windows::Storage::Streams::{Buffer, InputStreamOptions};
            use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }

            // Cached artwork so we only decode once per track change
            let mut cached_track_id = String::new();
            let mut cached_artwork: Option<String> = None;
            let mut cached_accent: [u8; 3] = [30, 215, 96];
            let mut cached_secondary: [u8; 3] = [16, 185, 129];

            let mut manager_opt: Option<GlobalSystemMediaTransportControlsSessionManager> = None;

            let pick_best_session =
                |mgr: &GlobalSystemMediaTransportControlsSessionManager|
                 -> Option<GlobalSystemMediaTransportControlsSession> {
                    let mut spotify_playing = None;
                    let mut any_playing = None;
                    let mut spotify_paused = None;

                    if let Ok(sessions) = mgr.GetSessions() {
                        let count = sessions.Size().unwrap_or(0);
                        for i in 0..count {
                            let Ok(s) = sessions.GetAt(i) else { continue };
                            let app_id = s
                                .SourceAppUserModelId()
                                .map(|h| h.to_string().to_lowercase())
                                .unwrap_or_default();
                            let is_spot = app_id.contains("spotify");
                            let is_playing = s
                                .GetPlaybackInfo()
                                .and_then(|p| p.PlaybackStatus())
                                .map(|st| {
                                    st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
                                })
                                .unwrap_or(false);

                            if is_spot && is_playing {
                                spotify_playing = Some(s);
                                break;
                            } else if is_playing && any_playing.is_none() {
                                any_playing = Some(s);
                            } else if is_spot && spotify_paused.is_none() {
                                spotify_paused = Some(s);
                            }
                        }
                    }

                    spotify_playing
                        .or(any_playing)
                        .or(spotify_paused)
                        .or_else(|| mgr.GetCurrentSession().ok())
                };

            let read_thumbnail_bytes =
                |session: &GlobalSystemMediaTransportControlsSession| -> Option<Vec<u8>> {
                    let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
                    let thumb_ref = props.Thumbnail().ok()?;
                    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
                    let size = stream.Size().ok()? as u32;
                    if size == 0 || size > 15_000_000 {
                        return None;
                    }
                    let buf = Buffer::Create(size).ok()?;
                    stream
                        .ReadAsync(&buf, size, InputStreamOptions::ReadAhead)
                        .ok()?
                        .get()
                        .ok()?;

                    // Read bytes out of WinRT IBuffer via DataReader
                    let reader = windows::Storage::Streams::DataReader::FromBuffer(&buf).ok()?;
                    let len = reader.UnconsumedBufferLength().ok()? as usize;
                    let mut bytes = vec![0u8; len];
                    reader.ReadBytes(&mut bytes).ok()?;
                    Some(bytes)
                };

            let mut last_emitted = MediaState::default();
            let mut last_emit_time = std::time::Instant::now() - Duration::from_secs(10);

            loop {
                // Lazily connect to GSMTC manager (retries gracefully if OS isn't ready yet)
                if manager_opt.is_none() {
                    if let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                    {
                        if let Ok(mgr) = op.get() {
                            manager_opt = Some(mgr);
                        }
                    }
                }

                // Drain any pending media control commands immediately
                let mut command_executed = false;
                while let Ok(cmd) = rx.try_recv() {
                    if let Some(ref mgr) = manager_opt {
                        if let Some(session) = pick_best_session(mgr) {
                            match cmd {
                                MediaCommand::PlayPause => {
                                    let _ = session.TryTogglePlayPauseAsync().and_then(|op| op.get());
                                }
                                MediaCommand::Next => {
                                    let _ = session.TrySkipNextAsync().and_then(|op| op.get());
                                }
                                MediaCommand::Previous => {
                                    let _ = session.TrySkipPreviousAsync().and_then(|op| op.get());
                                }
                                MediaCommand::Seek(secs) => {
                                    // GSMTC position is in 100-nanosecond ticks
                                    let ticks = (secs.max(0.0) * 10_000_000.0) as i64;
                                    let _ = session
                                        .TryChangePlaybackPositionAsync(ticks)
                                        .and_then(|op| op.get());
                                }
                            }
                            command_executed = true;
                        }
                    }
                }

                let next_state = if let Some(ref mgr) = manager_opt {
                    if let Some(session) = pick_best_session(mgr) {
                        let raw_app = session
                            .SourceAppUserModelId()
                            .map(|h| h.to_string())
                            .unwrap_or_default();
                        let is_spotify = raw_app.to_lowercase().contains("spotify");
                        let source_app = format_app_name(&raw_app);

                        let (title, artist, album) = session
                            .TryGetMediaPropertiesAsync()
                            .and_then(|op| op.get())
                            .map(|p| {
                                (
                                    p.Title().map(|h| h.to_string()).unwrap_or_default(),
                                    p.Artist().map(|h| h.to_string()).unwrap_or_default(),
                                    p.AlbumTitle().map(|h| h.to_string()).unwrap_or_default(),
                                )
                            })
                            .unwrap_or_default();

                        let (is_playing, can_play_pause, can_next, can_previous) = session
                            .GetPlaybackInfo()
                            .map(|info| {
                                let playing = info
                                    .PlaybackStatus()
                                    .map(|st| {
                                        st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
                                    })
                                    .unwrap_or(false);
                                let controls = info.Controls().ok();
                                let pp = controls
                                    .as_ref()
                                    .and_then(|c| c.IsPlayPauseToggleEnabled().ok())
                                    .unwrap_or(true);
                                let nx = controls
                                    .as_ref()
                                    .and_then(|c| c.IsNextEnabled().ok())
                                    .unwrap_or(true);
                                let pv = controls
                                    .as_ref()
                                    .and_then(|c| c.IsPreviousEnabled().ok())
                                    .unwrap_or(true);
                                (playing, pp, nx, pv)
                            })
                            .unwrap_or((false, true, true, true));

                        let (position_secs, duration_secs) = session
                            .GetTimelineProperties()
                            .map(|tl| {
                                let start = tl.StartTime().map(|t| t.Duration).unwrap_or(0);
                                let end = tl.EndTime().map(|t| t.Duration).unwrap_or(0);
                                let pos = tl.Position().map(|t| t.Duration).unwrap_or(0);
                                let dur_s = ((end - start).max(0) as f64) / 10_000_000.0;
                                let pos_s = ((pos - start).max(0) as f64) / 10_000_000.0;
                                (pos_s.min(dur_s.max(pos_s)), dur_s)
                            })
                            .unwrap_or((0.0, 0.0));

                        let track_id = format!("{}|{}|{}", source_app, title, artist);

                        if !title.is_empty() && track_id != cached_track_id {
                            cached_track_id = track_id.clone();
                            if let Some(bytes) = read_thumbnail_bytes(&session) {
                                let (art, c1, c2) = process_artwork(&bytes, is_spotify);
                                cached_artwork = art;
                                cached_accent = c1;
                                cached_secondary = c2;
                            } else {
                                cached_artwork = None;
                                cached_accent = if is_spotify {
                                    [30, 215, 96]
                                } else {
                                    [99, 179, 237]
                                };
                                cached_secondary = if is_spotify {
                                    [18, 168, 120]
                                } else {
                                    [139, 92, 246]
                                };
                            }
                        }

                        if title.is_empty() && artist.is_empty() {
                            MediaState::default()
                        } else {
                            MediaState {
                                has_session: true,
                                is_playing,
                                is_spotify,
                                source_app,
                                title,
                                artist,
                                album,
                                artwork_data_url: cached_artwork.clone(),
                                accent_color: cached_accent,
                                accent_secondary: cached_secondary,
                                position_secs,
                                duration_secs,
                                updated_at_ms: now_ms(),
                                can_play_pause,
                                can_next,
                                can_previous,
                                track_id,
                            }
                        }
                    } else {
                        MediaState::default()
                    }
                } else {
                    MediaState::default()
                };

                playing_clone.store(next_state.is_playing, Ordering::Relaxed);

                // Emit immediately on meaningful state changes, or every ~2s to keep timeline synced
                let meaningful_change = next_state.has_session != last_emitted.has_session
                    || next_state.is_playing != last_emitted.is_playing
                    || next_state.track_id != last_emitted.track_id
                    || (next_state.position_secs - last_emitted.position_secs).abs() > 2.5
                    || (next_state.duration_secs - last_emitted.duration_secs).abs() > 0.5
                    || command_executed;

                let periodic_sync =
                    next_state.has_session && last_emit_time.elapsed() >= Duration::from_secs(2);

                if meaningful_change || periodic_sync {
                    if let Ok(mut guard) = current_clone.lock() {
                        *guard = next_state.clone();
                    }
                    let _ = app.emit("media-state", &next_state);
                    last_emitted = next_state;
                    last_emit_time = std::time::Instant::now();
                }

                std::thread::sleep(Duration::from_millis(if command_executed { 120 } else { 350 }));
            }

            #[allow(unreachable_code)]
            unsafe {
                CoUninitialize();
            }
        })
        .ok();

    MediaManagerState {
        current,
        tx,
        is_playing_flag,
    }
}

#[cfg(not(windows))]
pub fn start_media_service(app: AppHandle) -> MediaManagerState {
    let current = Arc::new(Mutex::new(MediaState::default()));
    let is_playing_flag = Arc::new(AtomicBool::new(false));
    let (tx, mut rx) = mpsc::unbounded_channel::<MediaCommand>();

    let cur_clone = Arc::clone(&current);
    let playing_clone = Arc::clone(&is_playing_flag);
    std::thread::Builder::new()
        .name("unix-media-service".into())
        .spawn(move || {
            let mut last = MediaState::default();
            let mut last_emit_time = std::time::Instant::now() - Duration::from_secs(10);
            loop {
                let mut command_executed = false;
                while let Ok(cmd) = rx.try_recv() {
                    dispatch_unix_media_command(cmd, &last.source_app);
                    command_executed = true;
                }
                let next = poll_unix_media().unwrap_or_default();
                playing_clone.store(next.is_playing, Ordering::Relaxed);

                // Compare meaningful fields (excluding `updated_at_ms`) to avoid emitting every tick
                let meaningful_change = next.has_session != last.has_session
                    || next.is_playing != last.is_playing
                    || next.is_spotify != last.is_spotify
                    || next.track_id != last.track_id
                    || (next.position_secs - last.position_secs).abs() > 2.5
                    || (next.duration_secs - last.duration_secs).abs() > 0.5
                    || command_executed;

                let periodic_sync =
                    next.has_session && last_emit_time.elapsed() >= Duration::from_secs(2);

                if meaningful_change || periodic_sync {
                    last = next.clone();
                    last_emit_time = std::time::Instant::now();
                    if let Ok(mut g) = cur_clone.lock() {
                        *g = next.clone();
                    }
                    let _ = app.emit("media-state", &next);
                }
                std::thread::sleep(Duration::from_millis(if command_executed { 200 } else { 650 }));
            }
        })
        .ok();

    MediaManagerState {
        current,
        tx,
        is_playing_flag,
    }
}

#[cfg(target_os = "macos")]
fn poll_unix_media() -> Option<MediaState> {
    // Query Spotify first, then Apple Music via osascript
    for (app_name, is_spotify) in [("Spotify", true), ("Music", false)] {
        let script = format!(
            r#"if application "{0}" is running then
  tell application "{0}"
    set st to player state as string
    if st is "playing" or st is "paused" then
      set tName to name of current track
      set tArtist to artist of current track
      set tAlbum to album of current track
      set tPos to player position
      set tDur to duration of current track
      return st & "|||" & tName & "|||" & tArtist & "|||" & tAlbum & "|||" & tPos & "|||" & tDur
    end if
  end tell
end if"#,
            app_name
        );
        let Ok(out) = std::process::Command::new("osascript")
            .args(["-e", &script])
            .output()
        else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if raw.is_empty() {
            continue;
        }
        let parts: Vec<&str> = raw.split("|||").collect();
        if parts.len() < 6 {
            continue;
        }
        let is_playing = parts[0].eq_ignore_ascii_case("playing");
        let title = parts[1].to_string();
        let artist = parts[2].to_string();
        let album = parts[3].to_string();
        let position_secs = parts[4].replace(',', ".").parse::<f64>().unwrap_or(0.0);
        let raw_dur = parts[5].replace(',', ".").parse::<f64>().unwrap_or(0.0);
        // Spotify AppleScript reports duration in ms, Apple Music reports seconds
        let duration_secs = if is_spotify && raw_dur > 1000.0 {
            raw_dur / 1000.0
        } else {
            raw_dur
        };
        return Some(MediaState {
            has_session: !title.is_empty(),
            is_playing,
            is_spotify,
            source_app: app_name.into(),
            title: title.clone(),
            artist: artist.clone(),
            album,
            artwork_data_url: None,
            accent_color: if is_spotify { [30, 215, 96] } else { [250, 45, 72] },
            accent_secondary: if is_spotify { [18, 168, 120] } else { [244, 114, 182] },
            position_secs,
            duration_secs,
            updated_at_ms: now_ms(),
            can_play_pause: true,
            can_next: true,
            can_previous: true,
            track_id: format!("{}::{}", title, artist),
        });
    }
    None
}

#[cfg(target_os = "macos")]
fn dispatch_unix_media_command(cmd: MediaCommand, source_app: &str) {
    let app_name = if source_app.eq_ignore_ascii_case("Music") {
        "Music"
    } else if source_app.eq_ignore_ascii_case("Spotify") {
        "Spotify"
    } else {
        return;
    };
    let action = match cmd {
        MediaCommand::PlayPause => "playpause".to_string(),
        MediaCommand::Next => "next track".to_string(),
        MediaCommand::Previous => "previous track".to_string(),
        MediaCommand::Seek(secs) => format!("set player position to {:.1}", secs.max(0.0)),
    };
    let script = format!("tell application \"{}\" to {}", app_name, action);
    let _ = std::process::Command::new("osascript")
        .args(["-e", &script])
        .spawn();
}

#[cfg(target_os = "linux")]
fn poll_unix_media() -> Option<MediaState> {
    // MPRIS2 via playerctl (works with Spotify, Chrome, Firefox, VLC, Rhythmbox, etc.)
    let out = std::process::Command::new("playerctl")
        .args([
            "metadata",
            "--format",
            "{{playerName}}|||{{status}}|||{{title}}|||{{artist}}|||{{album}}|||{{position}}|||{{mpris:length}}",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let parts: Vec<&str> = raw.split("|||").collect();
    if parts.len() < 7 {
        return None;
    }
    let player = parts[0].to_string();
    let is_spotify = player.to_lowercase().contains("spotify");
    let is_playing = parts[1].eq_ignore_ascii_case("playing");
    let title = parts[2].to_string();
    let artist = parts[3].to_string();
    let album = parts[4].to_string();
    let position_secs = parts[5].parse::<f64>().unwrap_or(0.0) / 1_000_000.0;
    let duration_secs = parts[6].parse::<f64>().unwrap_or(0.0) / 1_000_000.0;
    if title.is_empty() {
        return None;
    }
    Some(MediaState {
        has_session: true,
        is_playing,
        is_spotify,
        source_app: format_app_name(&player),
        title: title.clone(),
        artist: artist.clone(),
        album,
        artwork_data_url: None,
        accent_color: if is_spotify { [30, 215, 96] } else { [99, 179, 237] },
        accent_secondary: if is_spotify { [18, 168, 120] } else { [139, 92, 246] },
        position_secs,
        duration_secs,
        updated_at_ms: now_ms(),
        can_play_pause: true,
        can_next: true,
        can_previous: true,
        track_id: format!("{}::{}", title, artist),
    })
}

#[cfg(target_os = "linux")]
fn dispatch_unix_media_command(cmd: MediaCommand, _source_app: &str) {
    let args: Vec<String> = match cmd {
        MediaCommand::PlayPause => vec!["play-pause".into()],
        MediaCommand::Next => vec!["next".into()],
        MediaCommand::Previous => vec!["previous".into()],
        MediaCommand::Seek(secs) => vec!["position".into(), format!("{:.1}", secs.max(0.0))],
    };
    let _ = std::process::Command::new("playerctl").args(&args).spawn();
}

fn format_app_name(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("spotify") {
        return "Spotify".into();
    }
    if lower.contains("chrome") {
        return "Chrome".into();
    }
    if lower.contains("msedge") || lower.contains("edge") {
        return "Edge".into();
    }
    if lower.contains("firefox") {
        return "Firefox".into();
    }
    if lower.contains("applemusic") {
        return "Apple Music".into();
    }
    if lower.contains("vlc") {
        return "VLC".into();
    }
    if lower.contains("tidal") {
        return "TIDAL".into();
    }
    raw.split('!')
        .next()
        .unwrap_or(raw)
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE")
        .to_string()
}
