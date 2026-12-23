use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppNotification {
    pub id: i64,
    pub app_name: String,
    pub app_key: String,
    pub app_id: String,
    pub title: String,
    pub body: String,
    pub icon_data_url: Option<String>,
    pub accent_color: [u8; 3],
    pub arrival_ms: u64,
}

static TEST_NOTIF_INDEX: AtomicUsize = AtomicUsize::new(0);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn emit_test_notification(app: &AppHandle) {
    let idx = TEST_NOTIF_INDEX.fetch_add(1, Ordering::Relaxed) % 4;
    let (app_name, app_key, title, body, accent_color) = match idx {
        0 => (
            "WhatsApp",
            "whatsapp",
            "Marco",
            "Ci vediamo stasera alle 20:30?",
            [37, 211, 102],
        ),
        1 => (
            "Discord",
            "discord",
            "#generale · Alex",
            "Ho pushato il nuovo build su main!",
            [88, 101, 242],
        ),
        2 => (
            "Telegram",
            "telegram",
            "Gruppo Dev",
            "Guarda questo widget in Rust",
            [42, 171, 238],
        ),
        _ => (
            "Mail",
            "mail",
            "Nuova email ricevuta",
            "Conferma spedizione del tuo ordine",
            [14, 165, 233],
        ),
    };

    let notif = AppNotification {
        id: now_ms() as i64,
        app_name: app_name.into(),
        app_key: app_key.into(),
        app_id: app_key.into(),
        title: title.into(),
        body: body.into(),
        icon_data_url: None,
        accent_color,
        arrival_ms: now_ms(),
    };
    let _ = app.emit("app-notification", &notif);
}

#[cfg(windows)]
pub fn start_notification_listener(app: AppHandle) {
    std::thread::Builder::new()
        .name("wpn-notifications".into())
        .spawn(move || {
            use rusqlite::{Connection, OpenFlags};

            let Ok(local_app_data) = std::env::var("LOCALAPPDATA") else {
                return;
            };
            let db_path = PathBuf::from(local_app_data)
                .join("Microsoft")
                .join("Windows")
                .join("Notifications")
                .join("wpndatabase.db");
            let wal_path = PathBuf::from(format!("{}-wal", db_path.display()));

            let open_ro = || -> Option<Connection> {
                let conn = Connection::open_with_flags(
                    &db_path,
                    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
                )
                .ok()?;
                let _ = conn.busy_timeout(Duration::from_millis(250));
                Some(conn)
            };

            let mut last_seen_id: i64 = 0;
            if let Some(conn) = open_ro() {
                if let Ok(max_id) = conn.query_row(
                    "SELECT COALESCE(MAX(Id), 0) FROM Notification WHERE Type = 'toast'",
                    [],
                    |row| row.get::<_, i64>(0),
                ) {
                    last_seen_id = max_id;
                }
            }

            let mut last_sig: Option<(u64, u64)> = None;
            let mut tick: u32 = 0;

            loop {
                std::thread::sleep(Duration::from_millis(450));
                tick = tick.wrapping_add(1);

                let sig = file_change_signature(&db_path, &wal_path);
                let changed = sig != last_sig;
                if !changed && tick % 4 != 0 {
                    continue;
                }
                last_sig = sig;

                let Some(conn) = open_ro() else {
                    continue;
                };

                let Ok(mut stmt) = conn.prepare(
                    "SELECT n.Id, COALESCE(h.PrimaryId, ''), n.Payload \
                     FROM Notification n \
                     LEFT JOIN NotificationHandler h ON n.HandlerId = h.RecordId \
                     WHERE n.Type = 'toast' AND n.Id > ?1 \
                     ORDER BY n.Id ASC LIMIT 8",
                ) else {
                    continue;
                };

                let rows = stmt.query_map([last_seen_id], |row| {
                    let id: i64 = row.get(0)?;
                    let primary_id: String = row.get(1)?;
                    let payload: rusqlite::types::Value = row.get(2)?;
                    Ok((id, primary_id, payload))
                });

                let Ok(iter) = rows else {
                    continue;
                };

                for item in iter.flatten() {
                    let (id, primary_id, payload_val) = item;
                    if id > last_seen_id {
                        last_seen_id = id;
                    }

                    let payload_str = match payload_val {
                        rusqlite::types::Value::Text(s) => s,
                        rusqlite::types::Value::Blob(b) => String::from_utf8_lossy(&b).into_owned(),
                        _ => continue,
                    };

                    let texts = extract_xml_text_nodes(&payload_str);
                    if texts.is_empty() {
                        continue;
                    }

                    let (app_name, app_key, accent_color) = resolve_app_identity(&primary_id);
                    let icon_data_url = extract_toast_image_data_url(&payload_str);

                    let (title, body) = if texts.len() >= 3
                        && texts[0].eq_ignore_ascii_case(&app_name)
                    {
                        (texts[1].clone(), texts[2..].join(" · "))
                    } else if texts.len() == 2 && texts[0].eq_ignore_ascii_case(&app_name) {
                        (texts[1].clone(), String::new())
                    } else if texts.len() >= 2 {
                        (texts[0].clone(), texts[1..].join(" · "))
                    } else {
                        (texts[0].clone(), String::new())
                    };

                    if title.trim().is_empty() && body.trim().is_empty() {
                        continue;
                    }

                    let notif = AppNotification {
                        id,
                        app_name,
                        app_key,
                        app_id: primary_id,
                        title,
                        body,
                        icon_data_url,
                        accent_color,
                        arrival_ms: now_ms(),
                    };

                    let _ = app.emit("app-notification", &notif);
                }
            }
        })
        .ok();
}

#[cfg(not(windows))]
pub fn start_notification_listener(_app: AppHandle) {}

fn file_change_signature(db: &PathBuf, wal: &PathBuf) -> Option<(u64, u64)> {
    let f = |p: &PathBuf| -> u64 {
        let Ok(m) = std::fs::metadata(p) else {
            return 0;
        };
        let t = m
            .modified()
            .ok()
            .and_then(|st| st.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        t ^ m.len().wrapping_mul(31)
    };
    Some((f(db), f(wal)))
}

/// Extracts a local `<image src="..."/>` (e.g., WhatsApp contact avatar or appLogoOverride)
/// from the Toast XML and returns a compact 72x72 PNG data URL if readable.
fn extract_toast_image_data_url(xml: &str) -> Option<String> {
    let mut rest = xml;
    let mut fallback_src: Option<String> = None;

    while let Some(idx) = rest.find("<image") {
        let after = &rest[idx + 6..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..end];
        rest = &after[end + 1..];

        if let Some(src) = extract_xml_attr(tag, "src") {
            let decoded = decode_xml_entities(&src);
            let is_logo = tag.to_lowercase().contains("applogooverride");
            if is_logo {
                if let Some(url) = load_local_icon_data_url(&decoded) {
                    return Some(url);
                }
            } else if fallback_src.is_none() {
                fallback_src = Some(decoded);
            }
        }
    }

    fallback_src.and_then(|s| load_local_icon_data_url(&s))
}

fn extract_xml_attr(tag: &str, attr: &str) -> Option<String> {
    let pattern = format!("{}=\"", attr);
    let pos = tag.find(&pattern)?;
    let val_start = &tag[pos + pattern.len()..];
    let val_end = val_start.find('"')?;
    Some(val_start[..val_end].to_string())
}

fn load_local_icon_data_url(raw_src: &str) -> Option<String> {
    let trimmed = raw_src.trim();
    let path_str = if let Some(stripped) = trimmed.strip_prefix("file:///") {
        stripped.replace("%20", " ").replace('/', "\\")
    } else if let Some(stripped) = trimmed.strip_prefix("file://") {
        stripped.replace("%20", " ").replace('/', "\\")
    } else if trimmed.len() > 2 && trimmed.as_bytes()[1] == b':' {
        trimmed.to_string()
    } else {
        return None;
    };

    let path = PathBuf::from(&path_str);
    let meta = std::fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > 4_000_000 {
        return None;
    }

    let bytes = std::fs::read(&path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    let thumb = img.thumbnail(72, 72);
    let mut out = std::io::Cursor::new(Vec::new());
    thumb.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        BASE64.encode(out.into_inner())
    ))
}

fn extract_xml_text_nodes(xml: &str) -> Vec<String> {
    let mut results = Vec::new();
    let mut rest = xml;

    while let Some(start) = rest.find("<text") {
        let after_tag = &rest[start + 5..];
        let next_ch = after_tag.chars().next();
        if !matches!(
            next_ch,
            Some('>') | Some(' ') | Some('\t') | Some('\n') | Some('\r') | Some('/')
        ) {
            rest = after_tag;
            continue;
        }
        let Some(gt) = after_tag.find('>') else {
            break;
        };
        if gt > 0 && after_tag.as_bytes()[gt - 1] == b'/' {
            rest = &after_tag[gt + 1..];
            continue;
        }
        let content_start = &after_tag[gt + 1..];
        let Some(end) = content_start.find("</text>") else {
            break;
        };
        let raw = content_start[..end].trim();
        let decoded = decode_xml_entities(raw);
        let clean = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
        if !clean.is_empty() {
            results.push(clean);
        }
        rest = &content_start[end + 7..];
    }

    results
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#10;", " ")
        .replace("&#13;", " ")
}

fn resolve_app_identity(primary_id: &str) -> (String, String, [u8; 3]) {
    let lower = primary_id.to_lowercase();

    if lower.contains("whatsapp") {
        return ("WhatsApp".into(), "whatsapp".into(), [37, 211, 102]);
    }
    if lower.contains("discord") {
        return ("Discord".into(), "discord".into(), [88, 101, 242]);
    }
    if lower.contains("telegram") {
        return ("Telegram".into(), "telegram".into(), [42, 171, 238]);
    }
    if lower.contains("gmail") {
        return ("Gmail".into(), "gmail".into(), [234, 67, 53]);
    }
    if lower.contains("outlook") || lower.contains("windowscommunicationsapps") {
        return ("Mail".into(), "mail".into(), [14, 165, 233]);
    }
    if lower.contains("teams") {
        return ("Teams".into(), "teams".into(), [110, 114, 240]);
    }
    if lower.contains("slack") {
        return ("Slack".into(), "slack".into(), [236, 72, 153]);
    }
    if lower.contains("chrome") {
        return ("Chrome".into(), "chrome".into(), [66, 133, 244]);
    }
    if lower.contains("msedge") || lower.contains("edge") {
        return ("Edge".into(), "edge".into(), [56, 189, 248]);
    }
    if lower.contains("firefox") {
        return ("Firefox".into(), "firefox".into(), [251, 146, 60]);
    }
    if lower.contains("spotify") {
        return ("Spotify".into(), "spotify".into(), [30, 215, 96]);
    }
    if lower.contains("antigravity") {
        return ("Antigravity".into(), "antigravity".into(), [56, 189, 248]);
    }
    if lower.contains("vscode") || lower.contains("visual studio code") {
        return ("VS Code".into(), "vscode".into(), [59, 130, 246]);
    }
    if lower.contains("instagram") {
        return ("Instagram".into(), "instagram".into(), [244, 114, 182]);
    }
    if lower.contains("quickshare") || lower.contains("nearby") {
        return ("Quick Share".into(), "quickshare".into(), [66, 133, 244]);
    }
    if lower.contains("security")
        || lower.contains("windows.systemtoast")
        || lower.contains("explorer")
    {
        return ("Windows".into(), "windows".into(), [96, 165, 250]);
    }

    let cleaned = primary_id
        .rsplit('\\')
        .next()
        .unwrap_or(primary_id)
        .split('!')
        .next()
        .unwrap_or(primary_id)
        .split('_')
        .next()
        .unwrap_or(primary_id)
        .trim_start_matches("electron.app.")
        .trim_start_matches("com.squirrel.")
        .trim_start_matches("Microsoft.")
        .trim_end_matches(".exe")
        .trim_end_matches(".EXE");

    let pretty = cleaned.rsplit('.').next().unwrap_or(cleaned).trim();
    let name = if pretty.is_empty() {
        "Notifica".to_string()
    } else {
        pretty.to_string()
    };

    (name, "generic".into(), [148, 197, 255])
}
