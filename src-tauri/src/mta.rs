use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

/// Mutual Transmission Alliance (MTA — Xiaomi HyperOS/MIUI, OPPO ColorOS, vivo OriginOS,
/// OnePlus, Realme, Honor, Meizu, ZTE, CatShare) protocol constants.
const MTA_AES_IV: &[u8; 16] = b"0102030405060708";

#[cfg(windows)]
const MTA_ADV_UUID_STR: &str = "00003331-0000-1000-8000-008123456789";
#[cfg(windows)]
const MTA_GATT_SERVICE_UUID: u128 = 0x00009955_0000_1000_8000_00805f9b34fb;
#[cfg(windows)]
const MTA_CHAR_STATUS_UUID: u128 = 0x00009954_0000_1000_8000_00805f9b34fb;
#[cfg(windows)]
const MTA_CHAR_P2P_UUID: u128 = 0x00009953_0000_1000_8000_00805f9b34fb;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MtaDevice {
    pub id: String,
    pub ble_address: u64,
    pub sender_id: String,
    pub name: String,
    pub brand: String,
    pub brand_key: String,
    pub supports_5ghz: bool,
    pub rssi: i16,
    pub last_seen_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MtaTransferState {
    /// "idle" | "preparing" | "starting_ap" | "connecting_ble" | "waiting_accept" | "transferring" | "done" | "rejected" | "error" | "cancelled"
    pub status: String,
    pub device_name: String,
    pub file_count: usize,
    pub file_name: String,
    pub bytes_sent: u64,
    pub total_bytes: u64,
    pub progress: f64,
    pub message: String,
}

impl Default for MtaTransferState {
    fn default() -> Self {
        Self {
            status: "idle".into(),
            device_name: String::new(),
            file_count: 0,
            file_name: String::new(),
            bytes_sent: 0,
            total_bytes: 0,
            progress: 0.0,
            message: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MtaCapabilities {
    pub supported: bool,
    pub scanning: bool,
    pub platform: String,
    pub note: String,
}

pub struct MtaState {
    pub scanning: Arc<AtomicBool>,
    pub cancel_flag: Arc<AtomicBool>,
    pub devices: Arc<Mutex<HashMap<u64, MtaDevice>>>,
    pub transfer: Arc<Mutex<MtaTransferState>>,
}

impl MtaState {
    pub fn new() -> Self {
        Self {
            scanning: Arc::new(AtomicBool::new(false)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            devices: Arc::new(Mutex::new(HashMap::new())),
            transfer: Arc::new(Mutex::new(MtaTransferState::default())),
        }
    }

    pub fn capabilities(&self) -> MtaCapabilities {
        #[cfg(windows)]
        {
            MtaCapabilities {
                supported: true,
                scanning: self.scanning.load(Ordering::Relaxed),
                platform: "windows".into(),
                note: "BLE + Wi-Fi Direct (Xiaomi / OPPO / vivo / OnePlus / Realme)".into(),
            }
        }
        #[cfg(not(windows))]
        {
            MtaCapabilities {
                supported: false,
                scanning: false,
                platform: std::env::consts::OS.into(),
                note: "MTA BLE + Wi-Fi Direct è attualmente supportato su Windows 11".into(),
            }
        }
    }

    pub fn get_devices(&self) -> Vec<MtaDevice> {
        let now = now_ms();
        let Ok(mut guard) = self.devices.lock() else {
            return Vec::new();
        };
        guard.retain(|_, d| now.saturating_sub(d.last_seen_ms) < 15_000);
        let mut list: Vec<MtaDevice> = guard.values().cloned().collect();
        list.sort_by(|a, b| b.rssi.cmp(&a.rssi).then_with(|| a.name.cmp(&b.name)));
        list
    }

    pub fn get_transfer(&self) -> MtaTransferState {
        self.transfer
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn cancel_transfer(&self, app: &AppHandle) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.emit_transfer(
            app,
            MtaTransferState {
                status: "cancelled".into(),
                message: "Trasferimento annullato".into(),
                ..self.get_transfer()
            },
        );
    }

    fn emit_transfer(&self, app: &AppHandle, state: MtaTransferState) {
        if let Ok(mut g) = self.transfer.lock() {
            *g = state.clone();
        }
        let _ = app.emit("mta-transfer-state", &state);
    }

    fn emit_devices(&self, app: &AppHandle) {
        let list = self.get_devices();
        let _ = app.emit("mta-devices", &list);
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn format_ble_addr(addr: u64) -> String {
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        (addr >> 40) & 0xFF,
        (addr >> 32) & 0xFF,
        (addr >> 24) & 0xFF,
        (addr >> 16) & 0xFF,
        (addr >> 8) & 0xFF,
        addr & 0xFF
    )
}

/// Maps MTA BLE Brand ID byte (low 7 bits of the `0x01XX` Service Data UUID) and/or device name
/// to a user-facing brand label and style key.
pub fn resolve_mta_brand(brand_byte: u8, name: &str) -> (String, String) {
    let lower = name.to_lowercase();
    if lower.contains("xiaomi") || lower.contains("redmi") || lower.contains("poco") || lower.starts_with("mi ") {
        return ("Xiaomi".into(), "xiaomi".into());
    }
    if lower.contains("oneplus") {
        return ("OnePlus".into(), "oneplus".into());
    }
    if lower.contains("realme") {
        return ("Realme".into(), "realme".into());
    }
    if lower.contains("oppo") || lower.contains("find x") || lower.contains("reno") {
        return ("OPPO".into(), "oppo".into());
    }
    if lower.contains("vivo") || lower.contains("iqoo") {
        return ("vivo".into(), "vivo".into());
    }
    if lower.contains("honor") {
        return ("Honor".into(), "honor".into());
    }
    if lower.contains("meizu") {
        return ("Meizu".into(), "meizu".into());
    }
    if lower.contains("nubia") || lower.contains("redmagic") || lower.contains("zte") {
        return ("ZTE / Nubia".into(), "zte".into());
    }
    if lower.contains("samsung") || lower.contains("galaxy") {
        return ("Samsung".into(), "samsung".into());
    }

    let id = brand_byte & 0x7F;
    match id {
        0x01 | 0x10..=0x1F => ("Xiaomi".into(), "xiaomi".into()),
        0x02 | 0x20..=0x28 => ("vivo".into(), "vivo".into()),
        0x03 | 0x0A => ("OPPO".into(), "oppo".into()),
        0x0B => ("OnePlus".into(), "oneplus".into()),
        0x0C => ("Realme".into(), "realme".into()),
        0x04 => ("Meizu".into(), "meizu".into()),
        0x05 | 0x29 => ("Honor".into(), "honor".into()),
        0x06 => ("ZTE / Nubia".into(), "zte".into()),
        0x07 | 0x08 => ("BlackShark".into(), "xiaomi".into()),
        _ => ("MTA Phone".into(), "generic".into()),
    }
}

/// Pure-Rust MTA cryptography: Ephemeral ECDH (`secp256r1` / P-256) + X.509 SPKI DER public key
/// + AES-256-CTR with the MTA fixed 16-byte IV (`"0102030405060708"`).
pub struct MtaCrypto {
    secret: p256::ecdh::EphemeralSecret,
    pub public_spki_b64: String,
}

impl MtaCrypto {
    pub fn generate() -> Result<Self, String> {
        use p256::pkcs8::EncodePublicKey;
        let secret = p256::ecdh::EphemeralSecret::random(&mut rand::rngs::OsRng);
        let pub_key = p256::PublicKey::from(&secret);
        let der = pub_key
            .to_public_key_der()
            .map_err(|e| format!("SPKI DER encode: {e}"))?;
        Ok(Self {
            secret,
            public_spki_b64: BASE64.encode(der.as_bytes()),
        })
    }

    pub fn encrypt_for_peer(&self, peer_spki_b64: &str, plaintext: &[u8]) -> Result<Vec<u8>, String> {
        use aes::cipher::{KeyIvInit, StreamCipher};
        use p256::pkcs8::DecodePublicKey;

        let der = BASE64
            .decode(peer_spki_b64.trim())
            .map_err(|e| format!("Peer key base64 decode: {e}"))?;
        let peer_pub = p256::PublicKey::from_public_key_der(&der)
            .map_err(|e| format!("Peer SPKI parse: {e}"))?;
        let shared = self.secret.diffie_hellman(&peer_pub);
        let key_bytes = shared.raw_secret_bytes();

        type Aes256Ctr = ctr::Ctr128BE<aes::Aes256>;
        let mut cipher = Aes256Ctr::new(key_bytes.as_slice().into(), MTA_AES_IV.into());
        let mut buf = plaintext.to_vec();
        cipher.apply_keystream(&mut buf);
        Ok(buf)
    }
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MtaDeviceInfoPayload {
    #[serde(default)]
    state: i32,
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    mac: Option<String>,
    #[serde(default)]
    cat_share: Option<i32>,
}

#[allow(dead_code)]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MtaP2pInfoPayload {
    id: String,
    ssid: String,
    psk: String,
    mac: String,
    port: u16,
    key: String,
    cat_share: i32,
}

/// Parses an MTA BLE 16-bit Service Data section (`DataType == 0x16`).
/// Returns `(is_identity_packet, brand_byte, supports_5ghz, sender_id_opt, device_name_opt)`.
pub fn parse_mta_service_data(data: &[u8]) -> Option<(bool, u8, bool, Option<String>, Option<String>)> {
    if data.len() < 4 {
        return None;
    }
    let uuid16 = u16::from_le_bytes([data[0], data[1]]);
    let payload = &data[2..];

    // 1. Main Advertisement Identity Packet: UUID 0x01XX (6-byte payload: [sender_hi, sender_lo, 0, 0, 0, 0])
    if (uuid16 & 0xFF00) == 0x0100 && payload.len() >= 2 {
        let brand_byte = (uuid16 & 0x00FF) as u8;
        let supports_5ghz = (brand_byte & 0x80) != 0;
        let sender_id = format!("{:02x}{:02x}", payload[0], payload[1]);
        return Some((true, brand_byte, supports_5ghz, Some(sender_id), None));
    }

    // 2. Scan Response Name Packet: UUID 0xFFFF (27-byte payload: [0..8 header, 8..10 sender_id, 10..26 UTF-8 name, 26 tail])
    if uuid16 == 0xFFFF && payload.len() >= 12 {
        let sender_id = format!("{:02x}{:02x}", payload[8], payload[9]);
        let name_end = payload.len().min(26);
        let raw_name = &payload[10..name_end];
        let trimmed = raw_name
            .split(|&b| b == 0)
            .next()
            .unwrap_or(raw_name);
        let name = String::from_utf8_lossy(trimmed).trim().to_string();
        let name_opt = if name.is_empty() { None } else { Some(name) };
        return Some((false, 0, false, Some(sender_id), name_opt));
    }

    None
}

// ============================================================================
// Windows 11 Live BLE Discovery (Active Scanning for Xiaomi / OPPO / vivo MTA)
// ============================================================================

#[cfg(windows)]
pub fn start_scan(app: AppHandle, state: Arc<MtaState>) -> bool {
    if state.scanning.swap(true, Ordering::SeqCst) {
        return true;
    }

    if let Ok(mut g) = state.devices.lock() {
        g.clear();
    }
    state.emit_devices(&app);

    let thread_state = Arc::clone(&state);
    std::thread::Builder::new()
        .name("mta-ble-scanner".into())
        .spawn(move || {
            use windows::Devices::Bluetooth::Advertisement::{
                BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher,
                BluetoothLEScanningMode,
            };
            use windows::Foundation::TypedEventHandler;
            use windows::Storage::Streams::DataReader;
            use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }

            let Ok(watcher) = BluetoothLEAdvertisementWatcher::new() else {
                thread_state.scanning.store(false, Ordering::SeqCst);
                unsafe { CoUninitialize() };
                return;
            };
            // Active scanning requests Scan Response packets (carrying the 0xFFFF UTF-8 device name)
            let _ = watcher.SetScanningMode(BluetoothLEScanningMode::Active);

            let cb_state = Arc::clone(&thread_state);
            let cb_app = app.clone();
            let handler = TypedEventHandler::<
                BluetoothLEAdvertisementWatcher,
                BluetoothLEAdvertisementReceivedEventArgs,
            >::new(move |_watcher, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let Ok(ble_addr) = args.BluetoothAddress() else {
                    return Ok(());
                };
                let rssi = args.RawSignalStrengthInDBm().unwrap_or(-70);
                let Ok(adv) = args.Advertisement() else {
                    return Ok(());
                };

                let mut is_mta = false;
                let mut brand_byte: Option<u8> = None;
                let mut supports_5ghz: Option<bool> = None;
                let mut sender_id: Option<String> = None;
                let mut parsed_name: Option<String> = None;

                // Check advertised Service UUIDs for 0x3331 / 00003331-0000-1000-8000-008123456789
                if let Ok(uuids) = adv.ServiceUuids() {
                    if let Ok(len) = uuids.Size() {
                        for i in 0..len {
                            if let Ok(u) = uuids.GetAt(i) {
                                let s = format!("{:?}", u).to_lowercase();
                                if u.data1 == 0x00003331 || s.contains(MTA_ADV_UUID_STR) {
                                    is_mta = true;
                                }
                            }
                        }
                    }
                }

                // Check DataSections for 16-bit Service Data (DataType = 0x16)
                if let Ok(sections) = adv.DataSections() {
                    if let Ok(len) = sections.Size() {
                        for i in 0..len {
                            if let Ok(sec) = sections.GetAt(i) {
                                let dtype = sec.DataType().unwrap_or(0);
                                if dtype == 0x16 {
                                    if let Ok(buf) = sec.Data() {
                                        if let Ok(reader) = DataReader::FromBuffer(&buf) {
                                            let blen = reader.UnconsumedBufferLength().unwrap_or(0) as usize;
                                            if blen >= 4 && blen <= 64 {
                                                let mut raw = vec![0u8; blen];
                                                if reader.ReadBytes(&mut raw).is_ok() {
                                                    if let Some((is_id, bb, s5, sid, nm)) =
                                                        parse_mta_service_data(&raw)
                                                    {
                                                        if is_id {
                                                            is_mta = true;
                                                            brand_byte = Some(bb);
                                                            supports_5ghz = Some(s5);
                                                        }
                                                        if sid.is_some() {
                                                            sender_id = sid;
                                                        }
                                                        if nm.is_some() {
                                                            parsed_name = nm;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                let local_name = adv
                    .LocalName()
                    .ok()
                    .map(|h| h.to_string_lossy().trim().to_string())
                    .filter(|s| !s.is_empty());

                // Only record or update devices confirmed to speak MTA (either this packet or a prior one for ble_addr)
                let mut changed = false;
                if let Ok(mut guard) = cb_state.devices.lock() {
                    let already_known = guard.contains_key(&ble_addr);
                    if is_mta || (already_known && (parsed_name.is_some() || sender_id.is_some())) {
                        let entry = guard.entry(ble_addr).or_insert_with(|| {
                            changed = true;
                            let initial_name = parsed_name
                                .clone()
                                .or_else(|| local_name.clone())
                                .unwrap_or_else(|| format!("Telefono {}", &format_ble_addr(ble_addr)[12..]));
                            let (brand, brand_key) =
                                resolve_mta_brand(brand_byte.unwrap_or(0), &initial_name);
                            MtaDevice {
                                id: format_ble_addr(ble_addr),
                                ble_address: ble_addr,
                                sender_id: sender_id.clone().unwrap_or_default(),
                                name: initial_name,
                                brand,
                                brand_key,
                                supports_5ghz: supports_5ghz.unwrap_or(true),
                                rssi,
                                last_seen_ms: now_ms(),
                            }
                        });

                        entry.rssi = rssi;
                        entry.last_seen_ms = now_ms();
                        if let Some(s5) = supports_5ghz {
                            entry.supports_5ghz = s5;
                        }
                        if let Some(sid) = sender_id {
                            if !sid.is_empty() && entry.sender_id != sid {
                                entry.sender_id = sid;
                                changed = true;
                            }
                        }
                        if let Some(nm) = parsed_name.or(local_name) {
                            if !nm.is_empty() && entry.name != nm {
                                entry.name = nm;
                                let (brand, brand_key) =
                                    resolve_mta_brand(brand_byte.unwrap_or(0), &entry.name);
                                entry.brand = brand;
                                entry.brand_key = brand_key;
                                changed = true;
                            }
                        } else if let Some(bb) = brand_byte {
                            let (brand, brand_key) = resolve_mta_brand(bb, &entry.name);
                            if entry.brand != brand {
                                entry.brand = brand;
                                entry.brand_key = brand_key;
                                changed = true;
                            }
                        }
                    }
                }

                if changed {
                    cb_state.emit_devices(&cb_app);
                }

                Ok(())
            });

            let token = match watcher.Received(&handler) {
                Ok(t) => t,
                Err(_) => {
                    thread_state.scanning.store(false, Ordering::SeqCst);
                    unsafe { CoUninitialize() };
                    return;
                }
            };

            if watcher.Start().is_err() {
                let _ = watcher.RemoveReceived(token);
                thread_state.scanning.store(false, Ordering::SeqCst);
                unsafe { CoUninitialize() };
                return;
            }

            // Periodically prune stale devices while scanning stays active
            let mut ticks = 0u32;
            while thread_state.scanning.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
                ticks += 1;
                if ticks % 12 == 0 {
                    thread_state.emit_devices(&app);
                }
            }

            let _ = watcher.Stop();
            let _ = watcher.RemoveReceived(token);
            unsafe {
                CoUninitialize();
            }
        })
        .ok();

    true
}

#[cfg(not(windows))]
pub fn start_scan(_app: AppHandle, _state: Arc<MtaState>) -> bool {
    false
}

pub fn stop_scan(state: &MtaState) {
    state.scanning.store(false, Ordering::SeqCst);
}

// ============================================================================
// Payload Preparation (Single File or Stored-Mode Multi-File ZIP)
// ============================================================================

struct PreparedPayload {
    payload_path: PathBuf,
    is_temp_zip: bool,
    display_name: String,
    mime_type: String,
    file_count: usize,
    total_bytes: u64,
}

impl Drop for PreparedPayload {
    fn drop(&mut self) {
        if self.is_temp_zip {
            let _ = std::fs::remove_file(&self.payload_path);
        }
    }
}

fn guess_mime_type(path: &PathBuf) -> String {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "mp4" | "m4v" => "video/mp4",
        "mkv" => "video/x-matroska",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "txt" | "md" | "log" => "text/plain",
        "apk" => "application/vnd.android.package-archive",
        _ => "application/octet-stream",
    }
    .into()
}

fn prepare_payload(paths: &[PathBuf], task_id: &str) -> Result<PreparedPayload, String> {
    let valid: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
    if valid.is_empty() {
        return Err("Nessun file valido da inviare".into());
    }

    if valid.len() == 1 && valid[0].is_file() {
        let p = &valid[0];
        let meta = std::fs::metadata(p).map_err(|e| format!("Lettura file fallita: {e}"))?;
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file.bin".into());
        return Ok(PreparedPayload {
            payload_path: p.clone(),
            is_temp_zip: false,
            display_name: name,
            mime_type: guess_mime_type(p),
            file_count: 1,
            total_bytes: meta.len(),
        });
    }

    // Multiple files or directory: pack into a Stored (uncompressed) ZIP for full Wi-Fi Direct speed
    let zip_path = std::env::temp_dir().join(format!("cool_widgets_mta_{}.zip", task_id));
    let file = std::fs::File::create(&zip_path).map_err(|e| format!("Creazione ZIP: {e}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);

    let mut total_files = 0usize;
    fn add_recursive(
        zip: &mut zip::ZipWriter<std::fs::File>,
        opts: zip::write::SimpleFileOptions,
        path: &PathBuf,
        prefix: &str,
        count: &mut usize,
    ) -> Result<(), String> {
        if path.is_file() {
            let fname = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "file".into());
            let entry = if prefix.is_empty() {
                fname
            } else {
                format!("{}/{}", prefix, fname)
            };
            zip.start_file(entry, opts)
                .map_err(|e| format!("ZIP start_file: {e}"))?;
            let mut src = std::fs::File::open(path).map_err(|e| format!("Open file: {e}"))?;
            std::io::copy(&mut src, zip).map_err(|e| format!("ZIP copy: {e}"))?;
            *count += 1;
        } else if path.is_dir() {
            let dir_name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "folder".into());
            let next_prefix = if prefix.is_empty() {
                dir_name
            } else {
                format!("{}/{}", prefix, dir_name)
            };
            if let Ok(rd) = std::fs::read_dir(path) {
                for entry in rd.flatten() {
                    add_recursive(zip, opts, &entry.path(), &next_prefix, count)?;
                }
            }
        }
        Ok(())
    }

    for p in &valid {
        add_recursive(&mut zip, opts, p, "", &mut total_files)?;
    }
    zip.finish().map_err(|e| format!("ZIP finish: {e}"))?;

    let meta = std::fs::metadata(&zip_path).map_err(|e| format!("ZIP metadata: {e}"))?;
    let display_name = if valid.len() == 1 {
        format!(
            "{}.zip",
            valid[0]
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "CoolWidgets".into())
        )
    } else {
        format!("CoolWidgets_{}_files.zip", total_files)
    };

    Ok(PreparedPayload {
        payload_path: zip_path,
        is_temp_zip: true,
        display_name,
        mime_type: "application/zip".into(),
        file_count: total_files.max(1),
        total_bytes: meta.len(),
    })
}

// ============================================================================
// Embedded Pure-Rust HTTP + RFC 6455 WebSocket MTA Transfer Server
// ============================================================================

fn compute_ws_accept(client_key: &str) -> String {
    use sha1::{Digest, Sha1};
    let mut hasher = Sha1::new();
    hasher.update(client_key.trim().as_bytes());
    hasher.update(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    BASE64.encode(hasher.finalize())
}

fn encode_ws_text_frame(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut frame = Vec::with_capacity(bytes.len() + 10);
    frame.push(0x81); // FIN + Text frame
    if bytes.len() < 126 {
        frame.push(bytes.len() as u8);
    } else if bytes.len() <= 65535 {
        frame.push(126);
        frame.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
    } else {
        frame.push(127);
        frame.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(bytes);
    frame
}

#[cfg(windows)]
async fn read_ws_frame(stream: &mut tokio::net::TcpStream) -> Option<(u8, Vec<u8>)> {
    use tokio::io::AsyncReadExt;
    let mut header = [0u8; 2];
    stream.read_exact(&mut header).await.ok()?;
    let opcode = header[0] & 0x0F;
    let masked = (header[1] & 0x80) != 0;
    let len_byte = header[1] & 0x7F;
    let payload_len: usize = if len_byte < 126 {
        len_byte as usize
    } else if len_byte == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext).await.ok()?;
        u16::from_be_bytes(ext) as usize
    } else {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext).await.ok()?;
        u64::from_be_bytes(ext) as usize
    };
    if payload_len > 2 * 1024 * 1024 {
        return None;
    }
    let mut mask = [0u8; 4];
    if masked {
        stream.read_exact(&mut mask).await.ok()?;
    }
    let mut data = vec![0u8; payload_len];
    if payload_len > 0 {
        stream.read_exact(&mut data).await.ok()?;
    }
    if masked {
        for (i, b) in data.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
    }
    Some((opcode, data))
}

#[cfg(windows)]
fn get_local_pc_name() -> String {
    std::env::var("COMPUTERNAME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Cool Widgets PC".into())
}

#[cfg(windows)]
pub fn send_files_to_device(
    app: AppHandle,
    state: Arc<MtaState>,
    ble_address: u64,
    paths: Vec<PathBuf>,
) {
    state.cancel_flag.store(false, Ordering::SeqCst);

    let device_name = state
        .devices
        .lock()
        .ok()
        .and_then(|g| g.get(&ble_address).map(|d| d.name.clone()))
        .unwrap_or_else(|| format_ble_addr(ble_address));

    std::thread::Builder::new()
        .name("mta-transfer".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    state.emit_transfer(
                        &app,
                        MtaTransferState {
                            status: "error".into(),
                            device_name,
                            message: format!("Runtime async: {e}"),
                            ..Default::default()
                        },
                    );
                    return;
                }
            };

            rt.block_on(async move {
                if let Err(err) =
                    run_windows_mta_send(&app, &state, ble_address, &device_name, &paths).await
                {
                    if !state.cancel_flag.load(Ordering::SeqCst) {
                        state.emit_transfer(
                            &app,
                            MtaTransferState {
                                status: "error".into(),
                                device_name: device_name.clone(),
                                message: err,
                                ..state.get_transfer()
                            },
                        );
                    }
                }
            });
        })
        .ok();
}

#[cfg(not(windows))]
pub fn send_files_to_device(
    app: AppHandle,
    state: Arc<MtaState>,
    _ble_address: u64,
    _paths: Vec<PathBuf>,
) {
    state.emit_transfer(
        &app,
        MtaTransferState {
            status: "error".into(),
            message: "Condivisione MTA ROM cinesi disponibile attualmente su Windows 11".into(),
            ..Default::default()
        },
    );
}

#[cfg(windows)]
async fn run_windows_mta_send(
    app: &AppHandle,
    state: &Arc<MtaState>,
    ble_address: u64,
    device_name: &str,
    paths: &[PathBuf],
) -> Result<(), String> {
    use rand::Rng;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use windows::Devices::Bluetooth::GenericAttributeProfile::{
        GattCommunicationStatus, GattWriteOption,
    };
    use windows::Devices::Bluetooth::BluetoothLEDevice;
    use windows::Devices::WiFiDirect::WiFiDirectAdvertisementPublisher;
    use windows::Storage::Streams::{DataReader, DataWriter};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    let task_id = format!("{}", rand::thread_rng().gen_range(100_000_000u32..999_999_999));
    let sender_hex = format!("{:04x}", rand::thread_rng().gen::<u16>());

    state.emit_transfer(
        app,
        MtaTransferState {
            status: "preparing".into(),
            device_name: device_name.into(),
            file_count: paths.len(),
            message: "Preparazione file...".into(),
            ..Default::default()
        },
    );

    let payload = prepare_payload(paths, &task_id)?;
    let crypto = MtaCrypto::generate()?;

    // 1. Bind embedded HTTP + WebSocket transfer server on an ephemeral port
    let listener = tokio::net::TcpListener::bind("0.0.0.0:0")
        .await
        .map_err(|e| format!("Server TCP locale: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Local addr: {e}"))?
        .port();

    // 2. Start Windows 11 Wi-Fi Direct Autonomous Group Owner (SoftAP)
    state.emit_transfer(
        app,
        MtaTransferState {
            status: "starting_ap".into(),
            device_name: device_name.into(),
            file_count: payload.file_count,
            file_name: payload.display_name.clone(),
            total_bytes: payload.total_bytes,
            message: "Avvio hotspot Wi-Fi Direct...".into(),
            ..Default::default()
        },
    );

    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let publisher = WiFiDirectAdvertisementPublisher::new()
        .map_err(|e| format!("Wi-Fi Direct non disponibile: {e}"))?;
    let adv = publisher
        .Advertisement()
        .map_err(|e| format!("Wi-Fi Direct adv: {e}"))?;
    let _ = adv.SetIsAutonomousGroupOwnerEnabled(true);
    let legacy = adv
        .LegacySettings()
        .map_err(|e| format!("Wi-Fi Direct LegacySettings: {e}"))?;
    let _ = legacy.SetIsEnabled(true);
    publisher
        .Start()
        .map_err(|e| format!("Avvio Wi-Fi Direct fallito (verifica che il Wi-Fi sia acceso): {e}"))?;

    // Give Windows Wi-Fi Direct driver a brief moment to generate SSID & Passphrase
    tokio::time::sleep(Duration::from_millis(350)).await;
    let ssid = legacy
        .Ssid()
        .map_err(|e| format!("SSID Wi-Fi Direct: {e}"))?
        .to_string_lossy();
    let psk = legacy
        .Passphrase()
        .and_then(|c| c.Password())
        .map_err(|e| format!("Password Wi-Fi Direct: {e}"))?
        .to_string_lossy();

    if ssid.is_empty() || psk.is_empty() {
        let _ = publisher.Stop();
        return Err("Impossibile ottenere SSID/PSK Wi-Fi Direct dal driver".into());
    }

    // 3. Connect via BLE GATT to the target Xiaomi / OPPO / vivo phone
    state.emit_transfer(
        app,
        MtaTransferState {
            status: "connecting_ble".into(),
            device_name: device_name.into(),
            file_count: payload.file_count,
            file_name: payload.display_name.clone(),
            total_bytes: payload.total_bytes,
            message: format!("Handshake BLE con {}...", device_name),
            ..Default::default()
        },
    );

    let gatt_res: Result<(), String> = (|| {
        let ble_dev = BluetoothLEDevice::FromBluetoothAddressAsync(ble_address)
            .map_err(|e| format!("BLE connect async: {e}"))?
            .get()
            .map_err(|e| format!("Impossibile connettersi via BLE a {}: {e}", device_name))?;

        let svc_uuid = windows::core::GUID::from_u128(MTA_GATT_SERVICE_UUID);
        let svcs_res = ble_dev
            .GetGattServicesForUuidAsync(svc_uuid)
            .map_err(|e| format!("GATT service query: {e}"))?
            .get()
            .map_err(|e| format!("GATT service get: {e}"))?;
        if svcs_res.Status().unwrap_or(GattCommunicationStatus::Unreachable)
            != GattCommunicationStatus::Success
        {
            return Err("Servizio MTA GATT (0x9955) non raggiungibile sul telefono".into());
        }
        let services = svcs_res
            .Services()
            .map_err(|e| format!("GATT services list: {e}"))?;
        if services.Size().unwrap_or(0) == 0 {
            return Err("Il telefono non espone il servizio MTA (attiva Mi Share / OPPO Share)".into());
        }
        let svc = services
            .GetAt(0)
            .map_err(|e| format!("GATT service GetAt: {e}"))?;

        // Read STATUS characteristic (0x9954) for peer DeviceInfo JSON & ECDH public key
        let status_uuid = windows::core::GUID::from_u128(MTA_CHAR_STATUS_UUID);
        let status_chars = svc
            .GetCharacteristicsForUuidAsync(status_uuid)
            .map_err(|e| format!("STATUS char query: {e}"))?
            .get()
            .map_err(|e| format!("STATUS char get: {e}"))?
            .Characteristics()
            .map_err(|e| format!("STATUS chars: {e}"))?;

        let mut peer_pub_key: Option<String> = None;
        if status_chars.Size().unwrap_or(0) > 0 {
            if let Ok(ch) = status_chars.GetAt(0) {
                if let Ok(read_res) = ch.ReadValueAsync().and_then(|op| op.get()) {
                    if let Ok(buf) = read_res.Value() {
                        if let Ok(reader) = DataReader::FromBuffer(&buf) {
                            let len = reader.UnconsumedBufferLength().unwrap_or(0) as usize;
                            if len > 0 && len < 8192 {
                                let mut raw = vec![0u8; len];
                                if reader.ReadBytes(&mut raw).is_ok() {
                                    if let Ok(info) =
                                        serde_json::from_slice::<MtaDeviceInfoPayload>(&raw)
                                    {
                                        peer_pub_key = info.key;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Write P2pInfo JSON to P2P characteristic (0x9953) — encrypted via ECDH + AES-256-CTR if peer supplied key
        let p2p_uuid = windows::core::GUID::from_u128(MTA_CHAR_P2P_UUID);
        let p2p_chars = svc
            .GetCharacteristicsForUuidAsync(p2p_uuid)
            .map_err(|e| format!("P2P char query: {e}"))?
            .get()
            .map_err(|e| format!("P2P char get: {e}"))?
            .Characteristics()
            .map_err(|e| format!("P2P chars: {e}"))?;
        if p2p_chars.Size().unwrap_or(0) == 0 {
            return Err("Caratteristica P2P (0x9953) non trovata".into());
        }
        let p2p_char = p2p_chars
            .GetAt(0)
            .map_err(|e| format!("P2P char GetAt: {e}"))?;

        let p2p_info = MtaP2pInfoPayload {
            id: sender_hex.clone(),
            ssid: ssid.clone(),
            psk: psk.clone(),
            mac: "02:00:00:00:00:00".into(),
            port,
            key: crypto.public_spki_b64.clone(),
            cat_share: 1,
        };
        let p2p_json =
            serde_json::to_vec(&p2p_info).map_err(|e| format!("P2P JSON serialize: {e}"))?;
        let wire_bytes = if let Some(ref pk) = peer_pub_key {
            if !pk.is_empty() {
                crypto.encrypt_for_peer(pk, &p2p_json)?
            } else {
                p2p_json
            }
        } else {
            p2p_json
        };

        let writer = DataWriter::new().map_err(|e| format!("DataWriter: {e}"))?;
        writer
            .WriteBytes(&wire_bytes)
            .map_err(|e| format!("WriteBytes: {e}"))?;
        let ibuf = writer
            .DetachBuffer()
            .map_err(|e| format!("DetachBuffer: {e}"))?;
        let write_status = p2p_char
            .WriteValueWithOptionAsync(&ibuf, GattWriteOption::WriteWithResponse)
            .map_err(|e| format!("Write P2P async: {e}"))?
            .get()
            .map_err(|e| format!("Write P2P get: {e}"))?;
        if write_status != GattCommunicationStatus::Success {
            return Err("Scrittura credenziali P2P sul telefono fallita".into());
        }
        Ok(())
    })();

    if let Err(e) = gatt_res {
        let _ = publisher.Stop();
        return Err(e);
    }

    // 4. Wait for the phone to join our Wi-Fi Direct SoftAP, negotiate WebSocket & download payload
    state.emit_transfer(
        app,
        MtaTransferState {
            status: "waiting_accept".into(),
            device_name: device_name.into(),
            file_count: payload.file_count,
            file_name: payload.display_name.clone(),
            total_bytes: payload.total_bytes,
            message: format!("Accetta il trasferimento su {}...", device_name),
            ..Default::default()
        },
    );

    let done_flag = Arc::new(AtomicBool::new(false));
    let rejected_flag = Arc::new(AtomicBool::new(false));
    let deadline = tokio::time::Instant::now() + Duration::from_secs(90);

    let payload_path = payload.payload_path.clone();
    let display_name = payload.display_name.clone();
    let mime_type = payload.mime_type.clone();
    let file_count = payload.file_count;
    let total_bytes = payload.total_bytes;
    let sender_name = get_local_pc_name();

    while tokio::time::Instant::now() < deadline {
        if state.cancel_flag.load(Ordering::SeqCst)
            || done_flag.load(Ordering::SeqCst)
            || rejected_flag.load(Ordering::SeqCst)
        {
            break;
        }

        let accept_res = tokio::time::timeout(Duration::from_millis(350), listener.accept()).await;
        let Ok(Ok((mut stream, _addr))) = accept_res else {
            continue;
        };

        let app_c = app.clone();
        let state_c = Arc::clone(state);
        let done_c = Arc::clone(&done_flag);
        let rej_c = Arc::clone(&rejected_flag);
        let p_path = payload_path.clone();
        let d_name = display_name.clone();
        let m_type = mime_type.clone();
        let t_id = task_id.clone();
        let s_id = sender_hex.clone();
        let s_name = sender_name.clone();
        let dev_name = device_name.to_string();

        tokio::spawn(async move {
            let mut req_buf = vec![0u8; 4096];
            let Ok(n) = stream.read(&mut req_buf).await else {
                return;
            };
            if n == 0 {
                return;
            }
            let req_text = String::from_utf8_lossy(&req_buf[..n]).to_string();
            let first_line = req_text.lines().next().unwrap_or("");
            let is_ws = req_text
                .to_lowercase()
                .contains("upgrade: websocket");

            if is_ws {
                // Extract Sec-WebSocket-Key
                let ws_key = req_text
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.trim()
                            .eq_ignore_ascii_case("sec-websocket-key")
                            .then(|| v.trim().to_string())
                    })
                    .unwrap_or_default();
                let accept_key = compute_ws_accept(&ws_key);
                let resp = format!(
                    "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                    accept_key
                );
                if stream.write_all(resp.as_bytes()).await.is_err() {
                    return;
                }

                // Send MTA versionNegotiation + sendRequest actions
                let ver_msg = serde_json::json!({
                    "type": "action",
                    "id": 0,
                    "name": "versionNegotiation",
                    "payload": { "version": 1, "versions": "[1]" }
                })
                .to_string();
                let _ = stream.write_all(&encode_ws_text_frame(&ver_msg)).await;

                let send_req = serde_json::json!({
                    "type": "action",
                    "id": 1,
                    "name": "sendRequest",
                    "payload": {
                        "taskId": t_id,
                        "id": t_id,
                        "senderId": s_id,
                        "senderName": s_name,
                        "fileName": d_name,
                        "mimeType": m_type,
                        "fileCount": file_count,
                        "totalSize": total_bytes
                    }
                })
                .to_string();
                let _ = stream.write_all(&encode_ws_text_frame(&send_req)).await;

                // Pump incoming WebSocket control frames (accept / reject / complete / ping)
                while !state_c.cancel_flag.load(Ordering::SeqCst) && !done_c.load(Ordering::SeqCst) {
                    let frame = tokio::time::timeout(
                        Duration::from_secs(60),
                        read_ws_frame(&mut stream),
                    )
                    .await;
                    let Ok(Some((opcode, data))) = frame else {
                        break;
                    };
                    if opcode == 0x8 {
                        break; // Close
                    }
                    if opcode == 0x9 {
                        // Ping -> Pong
                        let mut pong = vec![0x8A, data.len().min(125) as u8];
                        pong.extend_from_slice(&data[..data.len().min(125)]);
                        let _ = stream.write_all(&pong).await;
                        continue;
                    }
                    if opcode == 0x1 {
                        let txt = String::from_utf8_lossy(&data).to_lowercase();
                        if txt.contains("reject") || txt.contains("refuse") || txt.contains("cancel") {
                            rej_c.store(true, Ordering::SeqCst);
                            state_c.emit_transfer(
                                &app_c,
                                MtaTransferState {
                                    status: "rejected".into(),
                                    device_name: dev_name.clone(),
                                    file_count,
                                    file_name: d_name.clone(),
                                    total_bytes,
                                    message: format!("{} ha rifiutato il trasferimento", dev_name),
                                    ..Default::default()
                                },
                            );
                            break;
                        }
                        if txt.contains("complete") || txt.contains("finish") {
                            done_c.store(true, Ordering::SeqCst);
                            break;
                        }
                    }
                }
            } else if first_line.starts_with("GET ") {
                // HTTP file download stream
                let Ok(mut f) = tokio::fs::File::open(&p_path).await else {
                    let _ = stream
                        .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                        .await;
                    return;
                };
                let headers = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Disposition: attachment; filename=\"{}\"\r\nConnection: close\r\n\r\n",
                    m_type,
                    total_bytes,
                    d_name.replace('"', "_")
                );
                if stream.write_all(headers.as_bytes()).await.is_err() {
                    return;
                }

                let mut sent: u64 = 0;
                let mut buf = vec![0u8; 64 * 1024];
                let mut last_emit = std::time::Instant::now();

                loop {
                    if state_c.cancel_flag.load(Ordering::SeqCst) {
                        return;
                    }
                    match f.read(&mut buf).await {
                        Ok(0) => break,
                        Ok(read_n) => {
                            if stream.write_all(&buf[..read_n]).await.is_err() {
                                return;
                            }
                            sent += read_n as u64;
                            if last_emit.elapsed() >= Duration::from_millis(120) || sent >= total_bytes {
                                last_emit = std::time::Instant::now();
                                let prog = if total_bytes > 0 {
                                    (sent as f64 / total_bytes as f64).clamp(0.0, 1.0)
                                } else {
                                    1.0
                                };
                                state_c.emit_transfer(
                                    &app_c,
                                    MtaTransferState {
                                        status: "transferring".into(),
                                        device_name: dev_name.clone(),
                                        file_count,
                                        file_name: d_name.clone(),
                                        bytes_sent: sent,
                                        total_bytes,
                                        progress: prog,
                                        message: format!("Invio a {} ({}%)", dev_name, (prog * 100.0).round() as u32),
                                    },
                                );
                            }
                        }
                        Err(_) => return,
                    }
                }

                let _ = stream.flush().await;
                done_c.store(true, Ordering::SeqCst);
                state_c.emit_transfer(
                    &app_c,
                    MtaTransferState {
                        status: "done".into(),
                        device_name: dev_name.clone(),
                        file_count,
                        file_name: d_name.clone(),
                        bytes_sent: total_bytes,
                        total_bytes,
                        progress: 1.0,
                        message: format!("Inviato a {}!", dev_name),
                    },
                );
            }
        });
    }

    let _ = publisher.Stop();

    if !done_flag.load(Ordering::SeqCst)
        && !rejected_flag.load(Ordering::SeqCst)
        && !state.cancel_flag.load(Ordering::SeqCst)
    {
        return Err(format!("Timeout connessione Wi-Fi Direct con {}", device_name));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mta_packets() {
        // Main advertisement identity packet: UUID 0x0181 (0x01 = Xiaomi, 0x80 = 5GHz), sender_id = ab12
        let main_pkt = [0x81u8, 0x01, 0xAB, 0x12, 0x00, 0x00, 0x00, 0x00];
        let parsed = parse_mta_service_data(&main_pkt).expect("identity parsed");
        assert!(parsed.0);
        assert_eq!(parsed.1, 0x81);
        assert!(parsed.2);
        assert_eq!(parsed.3.as_deref(), Some("ab12"));

        // Scan response name packet: UUID 0xFFFF + 8 header + 2 sender_id + 16 UTF-8 name + 1 tail
        let mut scan_resp = vec![0xFFu8, 0xFF];
        scan_resp.extend_from_slice(&[0u8; 8]);
        scan_resp.extend_from_slice(&[0xAB, 0x12]);
        let mut name_buf = [0u8; 16];
        name_buf[..10].copy_from_slice(b"Xiaomi 14\0");
        scan_resp.extend_from_slice(&name_buf);
        scan_resp.push(0);

        let parsed2 = parse_mta_service_data(&scan_resp).expect("scan resp parsed");
        assert!(!parsed2.0);
        assert_eq!(parsed2.3.as_deref(), Some("ab12"));
        assert_eq!(parsed2.4.as_deref(), Some("Xiaomi 14"));
    }

    #[test]
    fn test_ecdh_aes256_ctr_roundtrip() {
        let alice = MtaCrypto::generate().expect("alice keypair");
        let bob = MtaCrypto::generate().expect("bob keypair");
        let msg = br#"{"id":"ab12","ssid":"DIRECT-CW","psk":"12345678","port":8443}"#;
        let ct = alice.encrypt_for_peer(&bob.public_spki_b64, msg).expect("encrypt");
        assert_ne!(ct.as_slice(), msg);
        // AES-CTR is symmetric — encrypting ciphertext with same shared secret recovers plaintext
        let pt = bob.encrypt_for_peer(&alice.public_spki_b64, &ct).expect("decrypt");
        assert_eq!(pt.as_slice(), msg);
    }
}
