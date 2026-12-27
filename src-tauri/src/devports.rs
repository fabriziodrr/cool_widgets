use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[cfg(windows)]
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

/// Exact process names (lowercased, without `.exe`) excluded on all platforms
const IGNORED_EXACT_PROCESSES: &[&str] = &[
    "svchost",
    "system",
    "lsass",
    "services",
    "wininit",
    "spoolsv",
    "dashost",
    "adb",
    "steam",
    "teams",
    "msedge",
    "chrome",
    "firefox",
    "brave",
    "opera",
    "vivaldi",
    "code",
    "cursor",
    "windsurf",
    "obs64",
    "obs32",
    "parsec",
    "sunshine",
    "moonlight",
];

/// Unambiguous process-name substrings for noisy OS / desktop background daemons
const IGNORED_PROCESS_SUBSTRINGS: &[&str] = &[
    "searchindexer",
    "searchhost",
    "mdnsresponder",
    "spotify",
    "discord",
    "steamwebhelper",
    "ms-teams",
    "whatsapp",
    "telegram",
    "nearby_share",
    "intel_pie_service",
    "antigravity",
    "cool-widgets",
    "cool_widgets",
    "language_server",
    "crashpad",
    "msedgewebview",
    "wslrelay",
    "onedrive",
    "dropbox",
    "googledrive",
    "icloud",
    "megasync",
    "mathworks",
    "adobe",
    "ccxprocess",
    "armsvc",
    "agmservice",
    "agsservice",
    "razer",
    "corsair",
    "icue",
    "lghub",
    "armourycrate",
    "nvcontainer",
    "nvdisplay",
    "amdrsserv",
    "epicgames",
    "riotclient",
    "battle.net",
    "eadesktop",
    "galaxyclient",
    "gamingservices",
    "tailscaled",
    "zerotier",
    "warp-svc",
    "nordvpn",
    "protonvpn",
    "anydesk",
    "teamviewer",
    "rustdesk",
    "streamdeck",
    "rustyfiles",
    "powertoys",
    "officeclicktorun",
    "phoneexperiencehost",
    "msmpeng",
    "applemobiledeviceservice",
    "bonjour",
    // macOS / Linux background services
    "controlcenter",
    "rapportd",
    "sharingd",
    "airplayxpchelper",
    "avahi-daemon",
    "cupsd",
    "systemd-resolve",
    "systemd-resolved",
    "snapd",
    "dbus-daemon",
    "pipewire",
    "pulseaudio",
];

fn is_ignored_process(lower: &str) -> bool {
    IGNORED_EXACT_PROCESSES.contains(&lower)
        || IGNORED_PROCESS_SUBSTRINGS
            .iter()
            .any(|bad| lower.contains(bad))
}

/// Well-known local developer HTTP/API port bands allowed for custom compiled servers
/// whose binary name is not a recognized runtime (e.g. a compiled Go/Rust binary).
fn is_common_dev_port(port: u16) -> bool {
    matches!(
        port,
        80 | 443
            | 1313
            | 1420
            | 2368
            | 3000..=3099
            | 4000..=4399
            | 5000..=5199
            | 6006
            | 7000..=7099
            | 8000..=8199
            | 8443
            | 8888
            | 9000..=9099
    )
}

/// Returns `Some(label)` if `(proc_name, port)` should appear in the Dev Ports list.
fn filter_and_label_port(proc_name: &str, port: u16) -> Option<String> {
    if port < 80 || port >= 49152 || matches!(port, 135 | 139 | 445) {
        return None;
    }
    if cfg!(debug_assertions) && (port == 1420 || port == 1421) {
        return None;
    }

    let lower = proc_name.to_lowercase();
    if is_ignored_process(&lower) {
        return None;
    }

    let (is_known_dev, label) = classify_dev_process(&lower, port);
    if !is_known_dev && !is_common_dev_port(port) {
        return None;
    }

    Some(label)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DevPortEntry {
    pub port: u16,
    pub pid: u32,
    pub process_name: String,
    pub label: String,
    pub address: String,
}

/// Starts a lightweight background monitor that emits `dev-ports` whenever the set
/// of active local developer listening ports changes.
pub fn start_dev_ports_monitor(app: AppHandle) {
    std::thread::Builder::new()
        .name("dev-ports-monitor".into())
        .spawn(move || {
            let mut last: Vec<DevPortEntry> = Vec::new();
            loop {
                let curr = scan_dev_ports();
                if curr != last {
                    let _ = app.emit("dev-ports", &curr);
                    last = curr;
                }
                std::thread::sleep(Duration::from_millis(2800));
            }
        })
        .ok();
}

#[cfg(windows)]
pub fn scan_dev_ports() -> Vec<DevPortEntry> {
    use windows::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCP6TABLE_OWNER_PID, MIB_TCPROW_OWNER_PID,
        MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
    };
    use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6};

    let own_pid = std::process::id();
    let mut by_port: BTreeMap<u16, DevPortEntry> = BTreeMap::new();

    unsafe {
        // 1. Scan IPv4 TCP listeners
        let mut size4 = 0u32;
        let _ = GetExtendedTcpTable(
            None,
            &mut size4,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if size4 > 0 {
            let mut buf = vec![0u8; size4 as usize];
            let ret = GetExtendedTcpTable(
                Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
                &mut size4,
                false,
                AF_INET.0 as u32,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            );
            if ret == 0 {
                let table = &*(buf.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
                let count = table.dwNumEntries as usize;
                let rows = std::slice::from_raw_parts(
                    table.table.as_ptr() as *const MIB_TCPROW_OWNER_PID,
                    count,
                );
                for row in rows {
                    let port = u16::from_be(row.dwLocalPort as u16);
                    let pid = row.dwOwningPid;
                    let ip_bytes = row.dwLocalAddr.to_ne_bytes();
                    let addr = format!(
                        "{}.{}.{}.{}",
                        ip_bytes[0], ip_bytes[1], ip_bytes[2], ip_bytes[3]
                    );
                    maybe_insert_port(&mut by_port, port, pid, own_pid, addr);
                }
            }
        }

        // 2. Scan IPv6 TCP listeners (Vite, Next.js, Node often bind ::1 or ::)
        let mut size6 = 0u32;
        let _ = GetExtendedTcpTable(
            None,
            &mut size6,
            false,
            AF_INET6.0 as u32,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if size6 > 0 {
            let mut buf = vec![0u8; size6 as usize];
            let ret = GetExtendedTcpTable(
                Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
                &mut size6,
                false,
                AF_INET6.0 as u32,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            );
            if ret == 0 {
                let table = &*(buf.as_ptr() as *const MIB_TCP6TABLE_OWNER_PID);
                let count = table.dwNumEntries as usize;
                let rows = std::slice::from_raw_parts(
                    table.table.as_ptr() as *const MIB_TCP6ROW_OWNER_PID,
                    count,
                );
                for row in rows {
                    let port = u16::from_be(row.dwLocalPort as u16);
                    let pid = row.dwOwningPid;
                    let addr = if row.ucLocalAddr == [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
                    {
                        "::1".to_string()
                    } else if row.ucLocalAddr == [0; 16] {
                        "::".to_string()
                    } else {
                        "ipv6".to_string()
                    };
                    maybe_insert_port(&mut by_port, port, pid, own_pid, addr);
                }
            }
        }
    }

    by_port.into_values().collect()
}


#[cfg(windows)]
fn maybe_insert_port(
    map: &mut BTreeMap<u16, DevPortEntry>,
    port: u16,
    pid: u32,
    own_pid: u32,
    address: String,
) {
    if pid <= 4 || pid == own_pid || port < 80 || port >= 49152 || map.contains_key(&port) {
        return;
    }

    let Some(proc_name) = lookup_process_name(pid) else {
        return;
    };
    let Some(label) = filter_and_label_port(&proc_name, port) else {
        return;
    };

    map.insert(
        port,
        DevPortEntry {
            port,
            pid,
            process_name: proc_name,
            label,
            address,
        },
    );
}

#[cfg(windows)]
fn lookup_process_name(pid: u32) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 520];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(handle);

        if !ok || size == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..size as usize]);
        PathBuf::from(full)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
    }
}

fn classify_dev_process(lower: &str, port: u16) -> (bool, String) {
    if lower == "node"
        || lower == "nodejs"
        || lower.starts_with("node-")
        || lower == "vite"
        || lower == "tsx"
        || lower == "esbuild"
        || lower == "next-server"
    {
        let tag = match port {
            1420 => "Vite · Tauri",
            5173..=5179 => "Vite",
            3000..=3005 => "Node / Next",
            4200 => "Angular",
            4321 => "Astro",
            8080..=8085 => "Node Dev",
            _ => "Node.js",
        };
        return (true, tag.into());
    }
    if lower == "bun" || lower == "bunx" {
        return (true, "Bun".into());
    }
    if lower == "deno" {
        return (true, "Deno".into());
    }
    if lower.starts_with("python") || lower.contains("uvicorn") || lower.contains("gunicorn") {
        return (true, "Python".into());
    }
    if lower == "cargo" || lower == "rustc" || lower == "trunk" || lower == "dx" {
        return (true, "Rust".into());
    }
    if lower == "go" || lower == "air" {
        return (true, "Go".into());
    }
    if lower == "java" || lower == "javaw" {
        return (true, "Java / JVM".into());
    }
    if lower == "dotnet" {
        return (true, ".NET".into());
    }
    if lower == "php" || lower == "php-fpm" {
        return (true, "PHP".into());
    }
    if lower == "ruby" || lower == "puma" {
        return (true, "Ruby".into());
    }
    if lower == "hugo" {
        return (true, "Hugo".into());
    }
    if lower == "beam" || lower == "beam.smp" || lower == "mix" {
        return (true, "Elixir / Erlang".into());
    }
    if lower.contains("postgres") {
        return (true, "PostgreSQL".into());
    }
    if lower.contains("mysqld") || lower.contains("mariadb") {
        return (true, "MySQL".into());
    }
    if lower.contains("redis") {
        return (true, "Redis".into());
    }
    if lower.contains("mongod") {
        return (true, "MongoDB".into());
    }
    if lower == "ollama" {
        return (true, "Ollama".into());
    }
    if lower == "minio" {
        return (true, "MinIO".into());
    }
    if lower == "mailpit" || lower == "mailhog" {
        return (true, "Mail Dev".into());
    }
    if lower == "meilisearch" {
        return (true, "Meilisearch".into());
    }
    if lower == "qdrant" {
        return (true, "Qdrant".into());
    }
    if lower.contains("docker") || lower.contains("com.docker") {
        return (true, "Docker".into());
    }
    if lower.contains("nginx")
        || lower.contains("caddy")
        || lower == "traefik"
        || lower == "httpd"
        || lower.starts_with("apache")
    {
        return (true, "Proxy".into());
    }
    (false, "Local Server".into())
}

#[cfg(windows)]
pub fn open_localhost_port(port: u16) {
    let url = format!("http://localhost:{}", port);
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", &url])
        .spawn();
}

#[cfg(target_os = "macos")]
pub fn scan_dev_ports() -> Vec<DevPortEntry> {
    let own_pid = std::process::id();
    let mut by_port: BTreeMap<u16, DevPortEntry> = BTreeMap::new();

    let Ok(out) = std::process::Command::new("lsof")
        .args(["-iTCP", "-sTCP:LISTEN", "-nP", "-F", "pcn"])
        .output()
    else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut cur_pid = 0u32;
    let mut cur_name = String::new();

    for line in text.lines() {
        if let Some(rest) = line.strip_prefix('p') {
            cur_pid = rest.parse().unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix('c') {
            cur_name = rest.to_string();
        } else if let Some(rest) = line.strip_prefix('n') {
            if let Some((addr_part, port_str)) = rest.rsplit_once(':') {
                if let Ok(port) = port_str.parse::<u16>() {
                    if cur_pid != 0 && cur_pid != own_pid {
                        insert_unix_port(
                            &mut by_port,
                            port,
                            cur_pid,
                            cur_name.clone(),
                            addr_part.trim_matches(&['[', ']'][..]).to_string(),
                        );
                    }
                }
            }
        }
    }

    by_port.into_values().collect()
}

#[cfg(target_os = "linux")]
pub fn scan_dev_ports() -> Vec<DevPortEntry> {
    let own_pid = std::process::id();
    let mut by_port: BTreeMap<u16, DevPortEntry> = BTreeMap::new();

    let Ok(out) = std::process::Command::new("ss")
        .args(["-ltnpH"])
        .output()
    else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 {
            continue;
        }
        let local = cols[3];
        let Some((addr_part, port_str)) = local.rsplit_once(':') else {
            continue;
        };
        let Ok(port) = port_str.parse::<u16>() else {
            continue;
        };

        // Parse users:(("node",pid=1234,fd=20))
        let mut pid = 0u32;
        let mut proc_name = String::from("server");
        if let Some(users) = cols.get(5..) {
            let joined = users.join(" ");
            if let Some(q1) = joined.find('"') {
                if let Some(q2) = joined[q1 + 1..].find('"') {
                    proc_name = joined[q1 + 1..q1 + 1 + q2].to_string();
                }
            }
            if let Some(p_idx) = joined.find("pid=") {
                let digits: String = joined[p_idx + 4..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                pid = digits.parse().unwrap_or(0);
            }
        }

        if pid != 0 && pid != own_pid {
            insert_unix_port(
                &mut by_port,
                port,
                pid,
                proc_name,
                addr_part.trim_matches(&['[', ']'][..]).to_string(),
            );
        }
    }

    by_port.into_values().collect()
}

#[cfg(not(windows))]
fn insert_unix_port(
    map: &mut BTreeMap<u16, DevPortEntry>,
    port: u16,
    pid: u32,
    proc_name: String,
    address: String,
) {
    if map.contains_key(&port) {
        return;
    }
    let Some(label) = filter_and_label_port(&proc_name, port) else {
        return;
    };
    map.insert(
        port,
        DevPortEntry {
            port,
            pid,
            process_name: proc_name,
            label,
            address,
        },
    );
}

#[cfg(target_os = "macos")]
pub fn open_localhost_port(port: u16) {
    let url = format!("http://localhost:{}", port);
    let _ = std::process::Command::new("open").arg(&url).spawn();
}

#[cfg(target_os = "linux")]
pub fn open_localhost_port(port: u16) {
    let url = format!("http://localhost:{}", port);
    let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
}

#[cfg(windows)]
pub fn kill_process_by_pid(pid: u32) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    if pid <= 4 || pid == std::process::id() {
        return false;
    }

    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, pid) else {
            return false;
        };
        let ok = TerminateProcess(handle, 1).is_ok();
        let _ = CloseHandle(handle);
        ok
    }
}

#[cfg(not(windows))]
pub fn kill_process_by_pid(pid: u32) -> bool {
    if pid <= 1 || pid == std::process::id() {
        return false;
    }
    std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_proprietary_background_daemons() {
        assert_eq!(filter_and_label_port("MathWorksServiceHost", 2680), None);
        assert_eq!(filter_and_label_port("MathWorksServiceHost", 3000), None);
        assert_eq!(filter_and_label_port("OneDrive.Sync.Service", 42050), None);
        assert_eq!(filter_and_label_port("SpotifyLauncher", 53066), None);
        assert_eq!(filter_and_label_port("msedgewebview2", 9222), None);
        assert_eq!(filter_and_label_port("cool-widgets-portable-x64", 3000), None);
        assert_eq!(filter_and_label_port("CorsairService", 5000), None);
        assert_eq!(filter_and_label_port("RandomVendorHelper", 2680), None);
    }

    #[test]
    fn detects_real_dev_servers() {
        assert_eq!(filter_and_label_port("node", 5173).as_deref(), Some("Vite"));
        assert_eq!(
            filter_and_label_port("node", 3000).as_deref(),
            Some("Node / Next")
        );
        assert_eq!(
            filter_and_label_port("python3", 8000).as_deref(),
            Some("Python")
        );
        assert_eq!(
            filter_and_label_port("ollama", 11434).as_deref(),
            Some("Ollama")
        );
        assert_eq!(filter_and_label_port("air", 8080).as_deref(), Some("Go"));
        assert_eq!(
            filter_and_label_port("my-rust-api", 8080).as_deref(),
            Some("Local Server")
        );
    }
}
