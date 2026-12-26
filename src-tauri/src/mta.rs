use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
#[cfg(windows)]
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

/// Mutual Transmission Alliance (MTA — Xiaomi HyperOS/MIUI, OPPO ColorOS, vivo OriginOS,
/// OnePlus, Realme, Honor, Meizu, ZTE, CatShare) protocol constants.
const MTA_AES_IV: &[u8; 16] = b"0102030405060708";
#[cfg(windows)]
const MANUF_ID_XIAOMI: u16 = 0x038F;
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
    pub scan_gen: Arc<AtomicU64>,
    pub transfer_active: Arc<AtomicBool>,
    pub cancel_flag: Arc<AtomicBool>,
    pub devices: Arc<Mutex<HashMap<u64, MtaDevice>>>,
    pub transfer: Arc<Mutex<MtaTransferState>>,
}

impl MtaState {
    pub fn new() -> Self {
        Self {
            scanning: Arc::new(AtomicBool::new(false)),
            scan_gen: Arc::new(AtomicU64::new(0)),
            transfer_active: Arc::new(AtomicBool::new(false)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            devices: Arc::new(Mutex::new(HashMap::new())),
            transfer: Arc::new(Mutex::new(MtaTransferState::default())),
        }
    }

    pub fn capabilities(&self, is_en: bool) -> MtaCapabilities {
        #[cfg(windows)]
        {
            let _ = is_en;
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
                note: if is_en {
                    "MTA BLE + Wi-Fi Direct is currently supported on Windows 11".into()
                } else {
                    "MTA BLE + Wi-Fi Direct è attualmente supportato su Windows 11".into()
                },
            }
        }
    }

    pub fn get_devices(&self) -> Vec<MtaDevice> {
        let now = now_ms();
        let Ok(mut guard) = self.devices.lock() else {
            return Vec::new();
        };
        guard.retain(|_, d| now.saturating_sub(d.last_seen_ms) < 20_000);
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

    pub fn cancel_transfer(&self, app: &AppHandle, is_en: bool) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.emit_transfer(
            app,
            MtaTransferState {
                status: "cancelled".into(),
                message: if is_en {
                    "Transfer cancelled".into()
                } else {
                    "Trasferimento annullato".into()
                },
                ..self.get_transfer()
            },
        );
    }

    pub fn reset_transfer(&self, app: &AppHandle) -> bool {
        if self.transfer_active.load(Ordering::SeqCst) {
            return false;
        }
        self.emit_transfer(app, MtaTransferState::default());
        true
    }

    fn emit_transfer(&self, app: &AppHandle, state: MtaTransferState) {
        if let Ok(mut g) = self.transfer.lock() {
            *g = state.clone();
        }
        let _ = app.emit("mta-transfer-state", &state);
    }

    #[allow(dead_code)]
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

#[cfg(windows)]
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

/// Official Mutual Transmission Alliance (CatShare / Mi Share / OPPO Share / vivo Share)
/// Brand ID mapping derived from the decompiled MTA protocol spec.
pub fn resolve_mta_brand(brand_id: Option<i16>, name: &str) -> (String, String) {
    let lower = name.to_lowercase();
    if lower.contains("xiaomi")
        || lower.contains("redmi")
        || lower.contains("poco")
        || lower.starts_with("mi ")
        || lower.contains("black shark")
    {
        return ("Xiaomi".into(), "xiaomi".into());
    }
    if lower.contains("oneplus") {
        return ("OnePlus".into(), "oneplus".into());
    }
    if lower.contains("realme") {
        return ("realme".into(), "realme".into());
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

    match brand_id.unwrap_or(-1) {
        11 => ("realme".into(), "realme".into()),
        10..=19 => ("OPPO".into(), "oppo".into()),
        20..=29 => ("vivo".into(), "vivo".into()),
        32 => ("Black Shark".into(), "xiaomi".into()),
        30..=39 => ("Xiaomi".into(), "xiaomi".into()),
        41..=45 => ("OnePlus".into(), "oneplus".into()),
        50..=59 => ("Meizu".into(), "meizu".into()),
        60..=69 => ("Nubia".into(), "zte".into()),
        70..=75 => ("Samsung".into(), "samsung".into()),
        80..=89 => ("ZTE".into(), "zte".into()),
        100..=109 => ("Lenovo".into(), "generic".into()),
        110..=119 => ("Motorola".into(), "generic".into()),
        140..=149 => ("Honor".into(), "honor".into()),
        _ => ("MTA Phone".into(), "generic".into()),
    }
}

/// Extracts the cleanest human-readable ASCII device name from Manufacturer Data (e.g. Xiaomi 0x038F).
pub fn extract_ascii_name(data: &[u8]) -> Option<String> {
    const KNOWN_BRANDS: &[&str] = &[
        "Redmi", "Xiaomi", "Mi", "POCO", "OnePlus", "OPPO", "vivo", "iQOO", "realme", "Realme",
        "Honor", "Meizu", "Nubia", "Galaxy",
    ];
    data.split(|&b| !matches!(b, 32..=126))
        .filter(|chunk| chunk.len() >= 4)
        .filter_map(|chunk| std::str::from_utf8(chunk).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| s.len() >= 4 && s.chars().any(|c| c.is_ascii_alphabetic()))
        .max_by_key(|s| {
            let mut score = s.len();
            if KNOWN_BRANDS.iter().any(|b| s.contains(b)) {
                score += 100;
            }
            score
        })
}

/// Pure-Rust MTA cryptography: Ephemeral ECDH (`secp256r1` / P-256) + X.509 SPKI DER / SEC1
/// + AES-256-CTR with the MTA fixed 16-byte ASCII IV (`"0102030405060708"`).
/// NOTE: Per the real CatShare/MTA protocol, ONLY individual string fields (`ssid`, `psk`, `mac`)
/// are AES-CTR encrypted and Base64-encoded inside the plain UTF-8 `P2pInfo` JSON!
pub struct MtaCrypto {
    secret: p256::ecdh::EphemeralSecret,
    pub public_spki_b64: String,
}

pub struct MtaSessionCipher {
    key: [u8; 32],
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

    pub fn derive_session_cipher(&self, peer_pub_b64: &str) -> Result<MtaSessionCipher, String> {
        use p256::pkcs8::DecodePublicKey;

        let raw = BASE64
            .decode(peer_pub_b64.trim())
            .map_err(|e| format!("Peer key base64 decode: {e}"))?;

        let peer_pub = if raw.first() == Some(&0x30) {
            p256::PublicKey::from_public_key_der(&raw)
                .map_err(|e| format!("Peer SPKI parse: {e}"))?
        } else if raw.len() == 65 && raw[0] == 0x04 {
            p256::PublicKey::from_sec1_bytes(&raw)
                .map_err(|e| format!("Peer SEC1 parse: {e}"))?
        } else {
            p256::PublicKey::from_public_key_der(&raw)
                .map_err(|e| format!("Peer key parse: {e}"))?
        };

        let shared = self.secret.diffie_hellman(&peer_pub);
        let mut key = [0u8; 32];
        key.copy_from_slice(shared.raw_secret_bytes().as_slice());
        Ok(MtaSessionCipher { key })
    }
}

impl MtaSessionCipher {
    /// Encrypts a UTF-8 string field (`ssid`, `psk`, or `mac`) using AES-256-CTR with fresh fixed IV
    /// and returns Base64 text ready for `P2pInfo` JSON (exact CatShare / Mi Share spec).
    pub fn encrypt_field(&self, plaintext: &str) -> String {
        use aes::cipher::{KeyIvInit, StreamCipher};
        type Aes256Ctr = ctr::Ctr128BE<aes::Aes256>;

        let mut buf = plaintext.as_bytes().to_vec();
        let mut cipher = Aes256Ctr::new(&self.key.into(), MTA_AES_IV.into());
        cipher.apply_keystream(&mut buf);
        BASE64.encode(buf)
    }

    #[cfg(test)]
    pub fn decrypt_field(&self, encoded_b64: &str) -> Result<String, String> {
        use aes::cipher::{KeyIvInit, StreamCipher};
        type Aes256Ctr = ctr::Ctr128BE<aes::Aes256>;

        let mut buf = BASE64
            .decode(encoded_b64.trim())
            .map_err(|e| format!("base64: {e}"))?;
        let mut cipher = Aes256Ctr::new(&self.key.into(), MTA_AES_IV.into());
        cipher.apply_keystream(&mut buf);
        String::from_utf8(buf).map_err(|e| format!("utf8: {e}"))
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
    #[serde(skip_serializing_if = "Option::is_none")]
    key: Option<String>,
    cat_share: i32,
}

/// Parses an MTA BLE 16-bit Service Data section (`DataType == 0x16`).
/// Returns `(is_mta_match, brand_id_opt, supports_5ghz_opt, sender_id_opt, device_name_opt)`.
pub fn parse_mta_service_data(
    data: &[u8],
) -> Option<(bool, Option<i16>, Option<bool>, Option<String>, Option<String>)> {
    if data.len() < 4 {
        return None;
    }
    let uuid16 = u16::from_le_bytes([data[0], data[1]]);
    let payload = &data[2..];

    // 1. 6-byte Identity Service Data: UUID = 0x01XX (5GHz=true) or 0x00XX (5GHz=false), low byte = Brand ID (10..179)
    if payload.len() == 6 && (uuid16 >> 8) <= 1 {
        let supports_5ghz = (uuid16 >> 8) == 1;
        let brand_byte = (uuid16 & 0x00FF) as u8;
        let brand_id = brand_byte as i16;
        let sender_id = format!("{:02x}{:02x}", payload[0], payload[1]);
        return Some((true, Some(brand_id), Some(supports_5ghz), Some(sender_id), None));
    }

    // 2. Service Data under MTA UUID range 0x3331..=0x3334
    if matches!(uuid16, 0x3331..=0x3334) {
        let sender_id = if payload.len() >= 2 {
            Some(format!("{:02x}{:02x}", payload[0], payload[1]))
        } else {
            None
        };
        return Some((true, None, None, sender_id, None));
    }

    // 3. 27-byte Scan Response Service Data: UUID 0xFFFF ([0..8 header, 8..10 sender_id, 10..26 UTF-8 name, 26 tail])
    if uuid16 == 0xFFFF && payload.len() >= 12 {
        let sender_id = format!("{:02x}{:02x}", payload[8], payload[9]);
        let name_end = payload.len().min(26);
        let raw_name = &payload[10..name_end];
        let trimmed = raw_name.split(|&b| b == 0).next().unwrap_or(raw_name);
        let name = String::from_utf8_lossy(trimmed)
            .trim()
            .trim_matches(|c| c == '(' || c == '$' || c == '\t')
            .to_string();
        let name_opt = if name.is_empty() { None } else { Some(name) };
        return Some((true, None, None, Some(sender_id), name_opt));
    }

    None
}

/// Formats and parses the real MTA WebSocket text message format: `type:id:name?json`
#[derive(Debug, Clone)]
pub struct MtaWsMessage {
    pub msg_type: String,
    pub id: u32,
    pub name: String,
    pub payload: Option<serde_json::Value>,
}

impl MtaWsMessage {
    pub fn format_text(msg_type: &str, id: u32, name: &str, payload: Option<&serde_json::Value>) -> String {
        match payload {
            Some(p) => format!("{}:{}:{}?{}", msg_type, id, name, p),
            None => format!("{}:{}:{}", msg_type, id, name),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let trimmed = text.trim();
        let (head, payload_str) = match trimmed.split_once('?') {
            Some((h, p)) => (h, Some(p)),
            None => (trimmed, None),
        };
        let mut parts = head.splitn(3, ':');
        let msg_type = parts.next()?.trim().to_string();
        let id = parts.next()?.trim().parse::<u32>().ok()?;
        let name = parts.next()?.trim().to_string();
        if msg_type.is_empty() || name.is_empty() {
            return None;
        }
        let payload = payload_str.and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok());
        Some(Self {
            msg_type,
            id,
            name,
            payload,
        })
    }
}

// ============================================================================
// Windows 11 Live BLE Discovery (Active Scanning for Xiaomi / OPPO / vivo MTA)
// ============================================================================

#[cfg(windows)]
pub fn start_scan(app: AppHandle, state: Arc<MtaState>) -> bool {
    if state.scanning.load(Ordering::SeqCst) {
        // Already scanning: emit currently known devices without wiping or spawning a duplicate thread
        state.emit_devices(&app);
        return true;
    }
    spawn_ble_scanner(app, state, false)
}

#[cfg(windows)]
pub fn restart_scan(app: AppHandle, state: Arc<MtaState>) -> bool {
    spawn_ble_scanner(app, state, true)
}

#[cfg(windows)]
fn spawn_ble_scanner(app: AppHandle, state: Arc<MtaState>, clear_devices: bool) -> bool {
    // Advance generation counter first so any prior scanner thread immediately sees it is superseded
    let my_gen = state.scan_gen.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    state.scanning.store(true, Ordering::SeqCst);

    if clear_devices {
        if let Ok(mut g) = state.devices.lock() {
            g.clear();
        }
    }
    state.emit_devices(&app);

    let thread_state = Arc::clone(&state);
    std::thread::Builder::new()
        .name(format!("mta-ble-scanner-{}", my_gen))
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
                if thread_state.scan_gen.load(Ordering::SeqCst) == my_gen {
                    thread_state.scanning.store(false, Ordering::SeqCst);
                }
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
                if cb_state.scan_gen.load(Ordering::SeqCst) != my_gen {
                    return Ok(());
                }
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
                let mut brand_id: Option<i16> = None;
                let mut supports_5ghz: Option<bool> = None;
                let mut sender_id: Option<String> = None;
                let mut parsed_name: Option<String> = None;

                // 1. Check advertised Service UUIDs for MTA range 00003331..=00003334
                if let Ok(uuids) = adv.ServiceUuids() {
                    if let Ok(len) = uuids.Size() {
                        for i in 0..len {
                            if let Ok(u) = uuids.GetAt(i) {
                                if matches!(u.data1, 0x00003331..=0x00003334) {
                                    is_mta = true;
                                }
                            }
                        }
                    }
                }

                // 2. Check Manufacturer Data (specifically Xiaomi 0x038F which embeds device name)
                if let Ok(m_list) = adv.ManufacturerData() {
                    if let Ok(len) = m_list.Size() {
                        for i in 0..len {
                            if let Ok(md) = m_list.GetAt(i) {
                                let cid = md.CompanyId().unwrap_or(0);
                                if let Ok(buf) = md.Data() {
                                    if let Ok(reader) = DataReader::FromBuffer(&buf) {
                                        let blen = reader.UnconsumedBufferLength().unwrap_or(0) as usize;
                                        if blen > 0 && blen <= 128 {
                                            let mut raw = vec![0u8; blen];
                                            if reader.ReadBytes(&mut raw).is_ok() {
                                                if cid == MANUF_ID_XIAOMI {
                                                    if let Some(nm) = extract_ascii_name(&raw) {
                                                        parsed_name = Some(nm);
                                                        is_mta = true;
                                                        brand_id.get_or_insert(30); // Xiaomi
                                                    }
                                                } else if parsed_name.is_none() && is_mta {
                                                    if let Some(nm) = extract_ascii_name(&raw) {
                                                        parsed_name = Some(nm);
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

                // 3. Check DataSections for 16-bit Service Data (DataType = 0x16)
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
                                                    if let Some((matched, bid, s5, sid, nm)) =
                                                        parse_mta_service_data(&raw)
                                                    {
                                                        if matched {
                                                            is_mta = true;
                                                        }
                                                        if bid.is_some() {
                                                            brand_id = bid;
                                                        }
                                                        if s5.is_some() {
                                                            supports_5ghz = s5;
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
                    .map(|h| {
                        h.to_string_lossy()
                            .trim()
                            .trim_matches(|c| c == '(' || c == '$' || c == '\t')
                            .to_string()
                    })
                    .filter(|s| !s.is_empty());

                // Record or update devices confirmed to speak MTA (either this packet or a prior one for ble_addr)
                let mut changed = false;
                if let Ok(mut guard) = cb_state.devices.lock() {
                    let already_known = guard.contains_key(&ble_addr);
                    if is_mta
                        || (already_known
                            && (parsed_name.is_some() || local_name.is_some() || sender_id.is_some()))
                    {
                        let entry = guard.entry(ble_addr).or_insert_with(|| {
                            changed = true;
                            let initial_name = parsed_name
                                .clone()
                                .or_else(|| local_name.clone())
                                .unwrap_or_else(|| {
                                    format!("Telefono {}", &format_ble_addr(ble_addr)[12..])
                                });
                            let (brand, brand_key) = resolve_mta_brand(brand_id, &initial_name);
                            MtaDevice {
                                id: format_ble_addr(ble_addr),
                                ble_address: ble_addr,
                                sender_id: sender_id.clone().unwrap_or_else(|| "0000".into()),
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
                            if !sid.is_empty() && sid != "0000" && entry.sender_id != sid {
                                entry.sender_id = sid;
                                changed = true;
                            }
                        }
                        if let Some(nm) = parsed_name.or(local_name) {
                            if !nm.is_empty() && entry.name != nm {
                                entry.name = nm;
                                let (brand, brand_key) = resolve_mta_brand(brand_id, &entry.name);
                                entry.brand = brand;
                                entry.brand_key = brand_key;
                                changed = true;
                            }
                        } else if brand_id.is_some() {
                            let (brand, brand_key) = resolve_mta_brand(brand_id, &entry.name);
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
                    if thread_state.scan_gen.load(Ordering::SeqCst) == my_gen {
                        thread_state.scanning.store(false, Ordering::SeqCst);
                    }
                    unsafe { CoUninitialize() };
                    return;
                }
            };

            if watcher.Start().is_err() {
                let _ = watcher.RemoveReceived(token);
                if thread_state.scan_gen.load(Ordering::SeqCst) == my_gen {
                    thread_state.scanning.store(false, Ordering::SeqCst);
                }
                unsafe { CoUninitialize() };
                return;
            }

            let mut ticks = 0u32;
            while thread_state.scanning.load(Ordering::SeqCst)
                && thread_state.scan_gen.load(Ordering::SeqCst) == my_gen
            {
                std::thread::sleep(Duration::from_millis(200));
                ticks += 1;
                if ticks % 15 == 0 && thread_state.scan_gen.load(Ordering::SeqCst) == my_gen {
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

#[cfg(not(windows))]
pub fn restart_scan(_app: AppHandle, _state: Arc<MtaState>) -> bool {
    false
}

pub fn stop_scan(state: &MtaState) {
    state.scanning.store(false, Ordering::SeqCst);
    state.scan_gen.fetch_add(1, Ordering::SeqCst);
}

// ============================================================================
// Payload Preparation (MTA Stored ZIP with `0/filename`, `1/filename2` entries)
// ============================================================================

#[cfg(windows)]
struct PreparedPayload {
    zip_path: PathBuf,
    display_name: String,
    mime_type: String,
    file_count: usize,
    total_raw_bytes: u64,
    zip_bytes: u64,
}

#[cfg(windows)]
impl Drop for PreparedPayload {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.zip_path);
    }
}

#[cfg(windows)]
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

/// Collects all files (expanding folders) and packs them into an MTA-compliant Stored ZIP
/// (`0/file1.jpg`, `1/file2.pdf`, ...) as required by CatShare / Mi Share / OPPO Share `/download`.
#[cfg(windows)]
fn prepare_mta_zip(paths: &[PathBuf], task_id: &str, is_en: bool) -> Result<PreparedPayload, String> {
    let mut flat_files: Vec<PathBuf> = Vec::new();
    fn collect_files(path: &PathBuf, out: &mut Vec<PathBuf>) {
        if path.is_file() {
            out.push(path.clone());
        } else if path.is_dir() {
            if let Ok(rd) = std::fs::read_dir(path) {
                for entry in rd.flatten() {
                    collect_files(&entry.path(), out);
                }
            }
        }
    }
    for p in paths {
        if p.exists() {
            collect_files(p, &mut flat_files);
        }
    }
    if flat_files.is_empty() {
        return Err(if is_en {
            "No valid files to send".into()
        } else {
            "Nessun file valido da inviare".into()
        });
    }

    let first_name = flat_files[0]
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file.bin".into());
    let first_mime = guess_mime_type(&flat_files[0]);

    let zip_path = std::env::temp_dir().join(format!("cool_widgets_mta_{}.zip", task_id));
    let file = std::fs::File::create(&zip_path).map_err(|e| format!("Creazione ZIP: {e}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);

    let mut total_raw_bytes: u64 = 0;
    for (idx, fp) in flat_files.iter().enumerate() {
        let fname = fp
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("file_{}", idx));
        // CatShare / MTA receiver expects `<index>/<filename>` inside the downloaded ZIP
        let entry_name = format!("{}/{}", idx, fname);
        zip.start_file(&entry_name, opts)
            .map_err(|e| format!("ZIP start_file: {e}"))?;
        let mut src = std::fs::File::open(fp).map_err(|e| format!("Lettura file: {e}"))?;
        let copied = std::io::copy(&mut src, &mut zip).map_err(|e| format!("ZIP copy: {e}"))?;
        total_raw_bytes += copied;
    }
    zip.finish().map_err(|e| format!("ZIP finish: {e}"))?;

    let zip_bytes = std::fs::metadata(&zip_path)
        .map(|m| m.len())
        .unwrap_or(total_raw_bytes);

    Ok(PreparedPayload {
        zip_path,
        display_name: first_name,
        mime_type: if flat_files.len() == 1 {
            first_mime
        } else {
            "application/zip".into()
        },
        file_count: flat_files.len(),
        total_raw_bytes,
        zip_bytes,
    })
}

// ============================================================================
// Embedded Pure-Rust HTTP + RFC 6455 WebSocket MTA Transfer Server
// ============================================================================

#[cfg(windows)]
fn compute_ws_accept(client_key: &str) -> String {
    use sha1::{Digest, Sha1};
    let mut hasher = Sha1::new();
    hasher.update(client_key.trim().as_bytes());
    hasher.update(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    BASE64.encode(hasher.finalize())
}

#[cfg(windows)]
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
struct TransferActiveGuard(Arc<AtomicBool>);

#[cfg(windows)]
impl Drop for TransferActiveGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

#[cfg(windows)]
pub fn send_files_to_device(
    app: AppHandle,
    state: Arc<MtaState>,
    ble_address: u64,
    paths: Vec<PathBuf>,
    is_en: bool,
) -> bool {
    // Prevent overlapping concurrent transfers on the same Wi-Fi Direct SoftAP / state
    if state.transfer_active.swap(true, Ordering::SeqCst) {
        return false;
    }
    state.cancel_flag.store(false, Ordering::SeqCst);

    let device_name = state
        .devices
        .lock()
        .ok()
        .and_then(|g| g.get(&ble_address).map(|d| d.name.clone()))
        .unwrap_or_else(|| format_ble_addr(ble_address));

    let spawn_state = Arc::clone(&state);
    let spawned = std::thread::Builder::new()
        .name("mta-transfer".into())
        .spawn(move || {
            let _active_guard = TransferActiveGuard(Arc::clone(&spawn_state.transfer_active));

            let rt = match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    spawn_state.emit_transfer(
                        &app,
                        MtaTransferState {
                            status: "error".into(),
                            device_name,
                            message: format!("Async runtime: {e}"),
                            ..Default::default()
                        },
                    );
                    return;
                }
            };

            rt.block_on(async move {
                if let Err(err) = run_windows_mta_send(
                    &app,
                    &spawn_state,
                    ble_address,
                    &device_name,
                    &paths,
                    is_en,
                )
                .await
                {
                    if !spawn_state.cancel_flag.load(Ordering::SeqCst) {
                        spawn_state.emit_transfer(
                            &app,
                            MtaTransferState {
                                status: "error".into(),
                                device_name: device_name.clone(),
                                message: err,
                                ..spawn_state.get_transfer()
                            },
                        );
                    }
                }
            });
        });

    if spawned.is_err() {
        state.transfer_active.store(false, Ordering::SeqCst);
        return false;
    }

    true
}

#[cfg(not(windows))]
pub fn send_files_to_device(
    app: AppHandle,
    state: Arc<MtaState>,
    _ble_address: u64,
    _paths: Vec<PathBuf>,
    is_en: bool,
) -> bool {
    state.emit_transfer(
        &app,
        MtaTransferState {
            status: "error".into(),
            message: if is_en {
                "Chinese ROM MTA sharing is currently available on Windows 11".into()
            } else {
                "Condivisione MTA ROM cinesi disponibile attualmente su Windows 11".into()
            },
            ..Default::default()
        },
    );
    false
}

#[cfg(windows)]
async fn run_windows_mta_send(
    app: &AppHandle,
    state: &Arc<MtaState>,
    ble_address: u64,
    device_name: &str,
    paths: &[PathBuf],
    is_en: bool,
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
            message: if is_en {
                "Preparing MTA archive...".into()
            } else {
                "Preparazione archivio MTA...".into()
            },
            ..Default::default()
        },
    );

    let payload = prepare_mta_zip(paths, &task_id, is_en)?;
    let crypto = MtaCrypto::generate()?;

    // 1. Bind embedded HTTP + WebSocket transfer server on an ephemeral port
    let listener = tokio::net::TcpListener::bind("0.0.0.0:0")
        .await
        .map_err(|e| {
            if is_en {
                format!("Local TCP server: {e}")
            } else {
                format!("Server TCP locale: {e}")
            }
        })?;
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
            total_bytes: payload.zip_bytes,
            message: if is_en {
                "Starting Wi-Fi Direct hotspot...".into()
            } else {
                "Avvio hotspot Wi-Fi Direct...".into()
            },
            ..Default::default()
        },
    );

    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let publisher = WiFiDirectAdvertisementPublisher::new().map_err(|e| {
        if is_en {
            format!("Wi-Fi Direct unavailable: {e}")
        } else {
            format!("Wi-Fi Direct non disponibile: {e}")
        }
    })?;
    let adv = publisher
        .Advertisement()
        .map_err(|e| format!("Wi-Fi Direct adv: {e}"))?;
    let _ = adv.SetIsAutonomousGroupOwnerEnabled(true);
    let legacy = adv
        .LegacySettings()
        .map_err(|e| format!("Wi-Fi Direct LegacySettings: {e}"))?;
    let _ = legacy.SetIsEnabled(true);
    publisher.Start().map_err(|e| {
        if is_en {
            format!("Wi-Fi Direct failed to start (check that Wi-Fi is enabled): {e}")
        } else {
            format!("Avvio Wi-Fi Direct fallito (verifica che il Wi-Fi sia acceso): {e}")
        }
    })?;

    tokio::time::sleep(Duration::from_millis(400)).await;
    let ssid = legacy
        .Ssid()
        .map_err(|e| format!("Wi-Fi Direct SSID: {e}"))?
        .to_string_lossy();
    let psk = legacy
        .Passphrase()
        .and_then(|c| c.Password())
        .map_err(|e| format!("Wi-Fi Direct Password: {e}"))?
        .to_string_lossy();

    if ssid.is_empty() || psk.is_empty() {
        let _ = publisher.Stop();
        return Err(if is_en {
            "Unable to retrieve Wi-Fi Direct SSID/PSK from driver".into()
        } else {
            "Impossibile ottenere SSID/PSK Wi-Fi Direct dal driver".into()
        });
    }

    // 3. Connect via BLE GATT to the target Xiaomi / OPPO / vivo phone
    state.emit_transfer(
        app,
        MtaTransferState {
            status: "connecting_ble".into(),
            device_name: device_name.into(),
            file_count: payload.file_count,
            file_name: payload.display_name.clone(),
            total_bytes: payload.zip_bytes,
            message: if is_en {
                format!("BLE handshake with {}...", device_name)
            } else {
                format!("Handshake BLE con {}...", device_name)
            },
            ..Default::default()
        },
    );

    let gatt_res: Result<(), String> = (|| {
        let ble_dev = BluetoothLEDevice::FromBluetoothAddressAsync(ble_address)
            .map_err(|e| format!("BLE connect async: {e}"))?
            .get()
            .map_err(|e| {
                if is_en {
                    format!("Unable to connect via BLE to {}: {e}", device_name)
                } else {
                    format!("Impossibile connettersi via BLE a {}: {e}", device_name)
                }
            })?;

        let svc_uuid = windows::core::GUID::from_u128(MTA_GATT_SERVICE_UUID);
        let svcs_res = ble_dev
            .GetGattServicesForUuidAsync(svc_uuid)
            .map_err(|e| format!("GATT service query: {e}"))?
            .get()
            .map_err(|e| format!("GATT service get: {e}"))?;
        if svcs_res.Status().unwrap_or(GattCommunicationStatus::Unreachable)
            != GattCommunicationStatus::Success
        {
            return Err(if is_en {
                "MTA GATT service (0x9955) unreachable on phone".into()
            } else {
                "Servizio MTA GATT (0x9955) non raggiungibile sul telefono".into()
            });
        }
        let services = svcs_res
            .Services()
            .map_err(|e| format!("GATT services list: {e}"))?;
        if services.Size().unwrap_or(0) == 0 {
            return Err(if is_en {
                "Phone does not expose MTA service (enable Mi Share / OPPO Share)".into()
            } else {
                "Il telefono non espone il servizio MTA (attiva Mi Share / OPPO Share)".into()
            });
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

        // Standard Android/CatShare placeholder MAC (receiver joins SoftAP via SSID + PSK).
        // Encrypt ONLY ssid, psk, mac as Base64 strings inside plain UTF-8 JSON (exact CatShare/MTA spec).
        let raw_mac = "02:00:00:00:00:00";
        let p2p_info = if let Some(ref pk) = peer_pub_key.filter(|k| !k.trim().is_empty()) {
            let cipher = crypto.derive_session_cipher(pk)?;
            MtaP2pInfoPayload {
                id: sender_hex.clone(),
                ssid: cipher.encrypt_field(&ssid),
                psk: cipher.encrypt_field(&psk),
                mac: cipher.encrypt_field(raw_mac),
                port,
                key: Some(crypto.public_spki_b64.clone()),
                cat_share: 1,
            }
        } else {
            MtaP2pInfoPayload {
                id: sender_hex.clone(),
                ssid: ssid.clone(),
                psk: psk.clone(),
                mac: raw_mac.into(),
                port,
                key: None,
                cat_share: 1,
            }
        };

        let p2p_json =
            serde_json::to_vec(&p2p_info).map_err(|e| format!("P2P JSON serialize: {e}"))?;

        // Write plain UTF-8 P2pInfo JSON to P2P characteristic (0x9953)
        let p2p_uuid = windows::core::GUID::from_u128(MTA_CHAR_P2P_UUID);
        let p2p_chars = svc
            .GetCharacteristicsForUuidAsync(p2p_uuid)
            .map_err(|e| format!("P2P char query: {e}"))?
            .get()
            .map_err(|e| format!("P2P char get: {e}"))?
            .Characteristics()
            .map_err(|e| format!("P2P chars: {e}"))?;
        if p2p_chars.Size().unwrap_or(0) == 0 {
            return Err(if is_en {
                "P2P characteristic (0x9953) not found".into()
            } else {
                "Caratteristica P2P (0x9953) non trovata".into()
            });
        }
        let p2p_char = p2p_chars
            .GetAt(0)
            .map_err(|e| format!("P2P char GetAt: {e}"))?;

        let writer = DataWriter::new().map_err(|e| format!("DataWriter: {e}"))?;
        writer
            .WriteBytes(&p2p_json)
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
            return Err(if is_en {
                "Writing P2P credentials to phone failed".into()
            } else {
                "Scrittura credenziali P2P sul telefono fallita".into()
            });
        }
        Ok(())
    })();

    if let Err(e) = gatt_res {
        let _ = publisher.Stop();
        return Err(e);
    }

    // 4. Wait for phone to join our Wi-Fi Direct SoftAP, negotiate WebSocket & GET /download
    state.emit_transfer(
        app,
        MtaTransferState {
            status: "waiting_accept".into(),
            device_name: device_name.into(),
            file_count: payload.file_count,
            file_name: payload.display_name.clone(),
            total_bytes: payload.zip_bytes,
            message: if is_en {
                format!("Accept the transfer on {}...", device_name)
            } else {
                format!("Accetta il trasferimento su {}...", device_name)
            },
            ..Default::default()
        },
    );

    let download_done = Arc::new(AtomicBool::new(false));
    let ws_confirmed = Arc::new(AtomicBool::new(false));
    let rejected_flag = Arc::new(AtomicBool::new(false));
    let deadline = tokio::time::Instant::now() + Duration::from_secs(90);

    let zip_path = payload.zip_path.clone();
    let display_name = payload.display_name.clone();
    let mime_type = payload.mime_type.clone();
    let file_count = payload.file_count;
    let total_raw_bytes = payload.total_raw_bytes;
    let zip_bytes = payload.zip_bytes;
    let sender_name = get_local_pc_name();

    while tokio::time::Instant::now() < deadline {
        if state.cancel_flag.load(Ordering::SeqCst)
            || ws_confirmed.load(Ordering::SeqCst)
            || rejected_flag.load(Ordering::SeqCst)
        {
            break;
        }
        if download_done.load(Ordering::SeqCst) {
            // Allow phone up to 1.5s to flush ZIP and send final WS status confirmation before stopping SoftAP
            let grace_end = tokio::time::Instant::now() + Duration::from_millis(1500);
            while tokio::time::Instant::now() < grace_end
                && !ws_confirmed.load(Ordering::SeqCst)
                && !state.cancel_flag.load(Ordering::SeqCst)
            {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            break;
        }

        let accept_res = tokio::time::timeout(Duration::from_millis(350), listener.accept()).await;
        let Ok(Ok((mut stream, _addr))) = accept_res else {
            continue;
        };

        let app_c = app.clone();
        let state_c = Arc::clone(state);
        let dl_done_c = Arc::clone(&download_done);
        let ws_done_c = Arc::clone(&ws_confirmed);
        let rej_c = Arc::clone(&rejected_flag);
        let z_path = zip_path.clone();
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
            let is_ws = req_text.to_lowercase().contains("upgrade: websocket");

            if is_ws {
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

                // Step 1: Send MTA versionNegotiation in exact `type:id:name?json` wire format
                let ver_payload = serde_json::json!({ "version": 1, "versions": [1] });
                let ver_text =
                    MtaWsMessage::format_text("action", 0, "versionNegotiation", Some(&ver_payload));
                let _ = stream.write_all(&encode_ws_text_frame(&ver_text)).await;

                let mut sent_request = false;

                while !state_c.cancel_flag.load(Ordering::SeqCst)
                    && !ws_done_c.load(Ordering::SeqCst)
                {
                    let frame = tokio::time::timeout(
                        Duration::from_secs(60),
                        read_ws_frame(&mut stream),
                    )
                    .await;
                    let Ok(Some((opcode, data))) = frame else {
                        break;
                    };
                    if opcode == 0x8 {
                        break;
                    }
                    if opcode == 0x9 {
                        let mut pong = vec![0x8A, data.len().min(125) as u8];
                        pong.extend_from_slice(&data[..data.len().min(125)]);
                        let _ = stream.write_all(&pong).await;
                        continue;
                    }
                    if opcode == 0x1 {
                        let txt = String::from_utf8_lossy(&data);
                        if let Some(ws_msg) = MtaWsMessage::parse(&txt) {
                            match ws_msg.msg_type.as_str() {
                                "ack" if ws_msg.name == "versionNegotiation" && !sent_request => {
                                    sent_request = true;
                                    let req_payload = serde_json::json!({
                                        "taskId": t_id,
                                        "id": t_id,
                                        "senderId": s_id,
                                        "senderName": s_name,
                                        "fileName": d_name,
                                        "mimeType": m_type,
                                        "fileCount": file_count,
                                        "totalSize": total_raw_bytes
                                    });
                                    let req_text = MtaWsMessage::format_text(
                                        "action",
                                        1,
                                        "sendRequest",
                                        Some(&req_payload),
                                    );
                                    let _ = stream.write_all(&encode_ws_text_frame(&req_text)).await;
                                }
                                "action" => {
                                    // Always ACK incoming actions
                                    let ack_payload = if ws_msg.name == "versionNegotiation" {
                                        Some(serde_json::json!({ "version": 1 }))
                                    } else {
                                        None
                                    };
                                    let ack_text = MtaWsMessage::format_text(
                                        "ack",
                                        ws_msg.id,
                                        &ws_msg.name,
                                        ack_payload.as_ref(),
                                    );
                                    let _ = stream.write_all(&encode_ws_text_frame(&ack_text)).await;

                                    if ws_msg.name == "versionNegotiation" && !sent_request {
                                        sent_request = true;
                                        let req_payload = serde_json::json!({
                                            "taskId": t_id,
                                            "id": t_id,
                                            "senderId": s_id,
                                            "senderName": s_name,
                                            "fileName": d_name,
                                            "mimeType": m_type,
                                            "fileCount": file_count,
                                            "totalSize": total_raw_bytes
                                        });
                                        let req_text = MtaWsMessage::format_text(
                                            "action",
                                            1,
                                            "sendRequest",
                                            Some(&req_payload),
                                        );
                                        let _ = stream
                                            .write_all(&encode_ws_text_frame(&req_text))
                                            .await;
                                    } else if ws_msg.name == "status" {
                                        if let Some(ref p) = ws_msg.payload {
                                            let st_type =
                                                p.get("type").and_then(|v| v.as_i64()).unwrap_or(0);
                                            if st_type == 1 {
                                                ws_done_c.store(true, Ordering::SeqCst);
                                                state_c.emit_transfer(
                                                    &app_c,
                                                    MtaTransferState {
                                                        status: "done".into(),
                                                        device_name: dev_name.clone(),
                                                        file_count,
                                                        file_name: d_name.clone(),
                                                        bytes_sent: zip_bytes,
                                                        total_bytes: zip_bytes,
                                                        progress: 1.0,
                                                        message: if is_en {
                                                            format!("Sent to {}!", dev_name)
                                                        } else {
                                                            format!("Inviato a {}!", dev_name)
                                                        },
                                                    },
                                                );
                                                break;
                                            } else if st_type == 3 {
                                                rej_c.store(true, Ordering::SeqCst);
                                                state_c.emit_transfer(
                                                    &app_c,
                                                    MtaTransferState {
                                                        status: "rejected".into(),
                                                        device_name: dev_name.clone(),
                                                        file_count,
                                                        file_name: d_name.clone(),
                                                        total_bytes: zip_bytes,
                                                        message: if is_en {
                                                            format!(
                                                                "{} declined the transfer",
                                                                dev_name
                                                            )
                                                        } else {
                                                            format!(
                                                                "{} ha rifiutato il trasferimento",
                                                                dev_name
                                                            )
                                                        },
                                                        ..Default::default()
                                                    },
                                                );
                                                break;
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            } else if first_line.starts_with("GET ") {
                // HTTP GET /download?taskId=... -> always stream MTA Stored ZIP (`application/zip`)
                let Ok(mut f) = tokio::fs::File::open(&z_path).await else {
                    let _ = stream
                        .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                        .await;
                    return;
                };
                let headers = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {}\r\nContent-Disposition: attachment; filename=\"files.zip\"\r\nConnection: close\r\n\r\n",
                    zip_bytes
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
                            if last_emit.elapsed() >= Duration::from_millis(120)
                                || sent >= zip_bytes
                            {
                                last_emit = std::time::Instant::now();
                                let prog = if zip_bytes > 0 {
                                    (sent as f64 / zip_bytes as f64).clamp(0.0, 1.0)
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
                                        total_bytes: zip_bytes,
                                        progress: prog,
                                        message: if is_en {
                                            format!(
                                                "Sending to {} ({}%)",
                                                dev_name,
                                                (prog * 100.0).round() as u32
                                            )
                                        } else {
                                            format!(
                                                "Invio a {} ({}%)",
                                                dev_name,
                                                (prog * 100.0).round() as u32
                                            )
                                        },
                                    },
                                );
                            }
                        }
                        Err(_) => return,
                    }
                }

                let _ = stream.flush().await;
                dl_done_c.store(true, Ordering::SeqCst);
                state_c.emit_transfer(
                    &app_c,
                    MtaTransferState {
                        status: "done".into(),
                        device_name: dev_name.clone(),
                        file_count,
                        file_name: d_name.clone(),
                        bytes_sent: zip_bytes,
                        total_bytes: zip_bytes,
                        progress: 1.0,
                        message: if is_en {
                            format!("Sent to {}!", dev_name)
                        } else {
                            format!("Inviato a {}!", dev_name)
                        },
                    },
                );
            }
        });
    }

    let _ = publisher.Stop();

    if !download_done.load(Ordering::SeqCst)
        && !ws_confirmed.load(Ordering::SeqCst)
        && !rejected_flag.load(Ordering::SeqCst)
        && !state.cancel_flag.load(Ordering::SeqCst)
    {
        return Err(if is_en {
            format!(
                "Wi-Fi Direct timeout with {} (check Windows Firewall)",
                device_name
            )
        } else {
            format!(
                "Timeout Wi-Fi Direct con {} (controlla Firewall Windows)",
                device_name
            )
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_mta_packets_and_brands() {
        // 6-byte Identity packet: UUID 0x011E (0x01 = 5GHz, 0x1E = 30 = Xiaomi), sender_id = ab12
        let main_pkt = [0x1Eu8, 0x01, 0xAB, 0x12, 0x00, 0x00, 0x00, 0x00];
        let parsed = parse_mta_service_data(&main_pkt).expect("identity parsed");
        assert!(parsed.0);
        assert_eq!(parsed.1, Some(30));
        assert_eq!(parsed.2, Some(true));
        assert_eq!(parsed.3.as_deref(), Some("ab12"));
        assert_eq!(resolve_mta_brand(parsed.1, "").0, "Xiaomi");
        assert_eq!(resolve_mta_brand(Some(10), "").0, "OPPO");
        assert_eq!(resolve_mta_brand(Some(20), "").0, "vivo");
        assert_eq!(resolve_mta_brand(Some(41), "").0, "OnePlus");

        // 27-byte Scan Response name packet: UUID 0xFFFF
        let mut scan_resp = vec![0xFFu8, 0xFF];
        scan_resp.extend_from_slice(&[0u8; 8]);
        scan_resp.extend_from_slice(&[0xAB, 0x12]);
        let mut name_buf = [0u8; 16];
        name_buf[..10].copy_from_slice(b"Xiaomi 14\0");
        scan_resp.extend_from_slice(&name_buf);
        scan_resp.push(0);

        let parsed2 = parse_mta_service_data(&scan_resp).expect("scan resp parsed");
        assert!(parsed2.0);
        assert_eq!(parsed2.3.as_deref(), Some("ab12"));
        assert_eq!(parsed2.4.as_deref(), Some("Xiaomi 14"));
    }

    #[test]
    fn test_field_ecdh_aes256_ctr_and_ws_protocol() {
        let alice = MtaCrypto::generate().expect("alice");
        let bob = MtaCrypto::generate().expect("bob");
        let c_a = alice.derive_session_cipher(&bob.public_spki_b64).expect("derive a");
        let c_b = bob.derive_session_cipher(&alice.public_spki_b64).expect("derive b");

        let enc_ssid = c_a.encrypt_field("DIRECT-CW-1234");
        assert_eq!(c_b.decrypt_field(&enc_ssid).unwrap(), "DIRECT-CW-1234");

        let ws = MtaWsMessage::format_text(
            "action",
            0,
            "versionNegotiation",
            Some(&serde_json::json!({"version": 1, "versions": [1]})),
        );
        assert!(ws.starts_with("action:0:versionNegotiation?"));
        let parsed = MtaWsMessage::parse(&ws).expect("parse ws");
        assert_eq!(parsed.msg_type, "action");
        assert_eq!(parsed.id, 0);
        assert_eq!(parsed.name, "versionNegotiation");
    }

    #[test]
    fn test_mta_scan_gen_and_stop() {
        let state = MtaState::new();
        assert_eq!(state.scan_gen.load(Ordering::SeqCst), 0);
        state.scanning.store(true, Ordering::SeqCst);
        stop_scan(&state);
        assert!(!state.scanning.load(Ordering::SeqCst));
        assert_eq!(state.scan_gen.load(Ordering::SeqCst), 1);
    }
}
