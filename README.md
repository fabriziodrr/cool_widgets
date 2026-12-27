<div align="center">

# Cool Widgets

**Minimal WebGL2 Liquid-Glass Dynamic Island & Desktop Widget Suite for Windows, macOS & Linux**

Built with **Rust**, **Tauri v2**, **WebGL2**, and **React** — lightweight, native-feeling, and zero API keys required.

![Windows](https://img.shields.io/badge/Windows-11-0078D6?style=for-the-badge&logo=windows11&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-Apple_Silicon-000000?style=for-the-badge&logo=apple&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-Ubuntu%20%2F%20Wayland%20%2F%20X11-FCC624?style=for-the-badge&logo=linux&logoColor=black)
![Release](https://img.shields.io/github/v/release/fabriziodrr/cool_widgets?style=for-the-badge&color=22c55e)
![Rust](https://img.shields.io/badge/Rust-1.80%2B-000000?style=for-the-badge&logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-v2-24C8D8?style=for-the-badge&logo=tauri&logoColor=white)
![React](https://img.shields.io/badge/React-19-61DAFB?style=for-the-badge&logo=react&logoColor=black)
![TypeScript](https://img.shields.io/badge/TypeScript-5-3178C6?style=for-the-badge&logo=typescript&logoColor=white)

</div>

---

## Highlights

- **Spotify + Side-by-Side Pixel Clock (Native Windows GSMTC)**
  - Works out of the box with **Spotify**, Chrome/YouTube, Apple Music, Edge, VLC, and any Windows media player — **no OAuth, no API keys, no rate limits**.
  - Side-by-side layout displaying Spotify + live audio bars next to a compact ticking pixel clock, expanding on hover with artwork, clickable seek bar, and controls.
- **Volume OSD & macOS-Style Mic/Camera Privacy Dots**
  - Adjusting system volume or mute pops a sleek interactive glass volume bar right inside the pill.
  - Real-time orange (microphone) and green (webcam) privacy dots via Windows `CapabilityAccessManager`, with tooltip showing which app is capturing.
- **Pomodoro / Focus Timer (`⏱`)**
  - Built-in focus timer (`5m / 15m / 25m / 45m` + `±1m`) with live mini countdown chip, chime sound, and illuminated shake alert on completion.
- **Clipboard History (`📋` · `Alt + V`)**
  - Native Windows clipboard watcher (`GetClipboardSequenceNumber` + `CF_UNICODETEXT`), instant global `Alt + V` hotkey, Raycast-style compact rows with command/URL/text icons, search filter, and 1-click re-copy.
- **Real-Time Windows App Notifications (Zero Duplicates)**
  - Reads live Windows Toast notifications (`wpndatabase.db`) with **real native Windows app icons** via `IShellItemImageFactory`, illuminated rim + shake alert, configurable duration (`2s–12s`), and built-in **Windows native banner suppressor** so notifications never appear twice.
- **Animated 5×7 Pixel Matrix Clock & Date (IT/EN)**
  - Glowing dot-matrix clock with animated seconds (`24h` in Italian, `12h AM/PM` in English), 3×5 pixel date, and **6 selectable OLED color palettes**.
- **Built-In Settings Panel (`⚙`)**
  - Configure **Language** (`Italiano` / `English`), **Theme** (`Glass` / `Solid`), **Accent Color** (shared across clock, live audio wave, and media play/pause controls), **Base Position** (`Left` / `Center` / `Right`), **Notification Duration**, **Hide Windows Popups**, **Hide in Fullscreen**, and **Start with Windows**.
- **Chinese ROM Phone Sharing (Mutual Transmission Alliance / MTA)**
  - Native Windows 11 **BLE Active Discovery** (`0x3331` / `0x01XX` / `0xFFFF`) + **BLE GATT (`0x9955`)** + **ECDH P-256 / AES-256-CTR** + **Wi-Fi Direct Autonomous Group Owner** + embedded **HTTP/WebSocket** transfer server for **Xiaomi (HyperOS/MIUI), OPPO (ColorOS), vivo (OriginOS), OnePlus, Realme, Honor, Meizu, and ZTE**.
- **4-Zone Drop Bar: Quick Share (Android), Mi/OPPO/vivo (MTA), Nearby PC / AirDrop & File Shelf (`📦`)**
  - Drag any file(s) onto the pill to reveal four side-by-side drop zones: **Android Quick Share**, **Mi / OPPO / vivo (MTA)**, **Windows Nearby Sharing / macOS AirDrop / Linux LocalSend**, or **File Shelf**.
  - Native Windows 11 Share Sheet via WinRT `IDataTransferManagerInterop` (`ShowShareUIForWindow`), macOS AirDrop via `NSSharingService`, and Linux LocalSend/rquickshare/Warpinator.
  - Native OLE drag-out (`SHDoDragDrop`), direct open/reveal, and `CF_HDROP` copy from File Shelf directly into **RustyFiles**, File Explorer, Discord, Mail, or Desktop.
- **Real WebGL2 Liquid Glass + 7 Clock Styles & 7 UI Fonts**
  - Real-time physical refraction powered by `bilalgursen/liquid-glass` with live desktop backdrop capture (`WDA_EXCLUDEFROMCAPTURE`) and 35+ optical controls in Settings, plus matte **Solid** theme.
  - 7 clock styles (`Pixel`, `Dots`, `7-Seg`, `Clean`, `Mono`, `Serif`, `Thin`), 7 UI text fonts, 6 OLED accent palettes, and on-demand inline previews inside Settings.
- **Dev Ports Monitor (`>_`)**
  - Reads active local TCP listeners natively via Win32 `GetExtendedTcpTable` (Vite, Next.js, Node, Python, Rust, Docker, Postgres, etc.) — click to open `http://localhost:<port>` or stop the process with 1 click.
- **Instant Drag & Drop to Android via Quick Share**
  - Drag any file(s) from File Explorer or Desktop straight onto the pill bar.
  - Automatically blooms into a **Quick Share** drop zone and launches **Google Quick Share for Windows** directly onto the Android send screen (`--files-from=context-menu`).
- **Two Switchable Themes: `Glass` & `Solid`**
  - **Glass**: Translucent frosted crystal surface with specular edge catchlights, diagonal sheen, and micro-grain texture.
  - **Solid**: Pure matte pitch-black Dynamic Island aesthetic (`#06070a`).
  - Toggle anytime from inside the pill or the System Tray (persisted automatically).
- **Movable & Snap-to-Zone Positioning**
  - Drag the pill horizontally along the top edge of the screen to smoothly snap it **Left**, **Center**, or **Right** (also switchable with 1 click or from the System Tray).
- **Zero-Interference Overlay Behavior**
  - Smart cursor-tracking **click-through**: clicks outside the pill always pass straight through to underlying windows.
  - Hidden from Alt+Tab and Taskbar (`WS_EX_TOOLWINDOW`), always on top (`WS_EX_TOPMOST`), and **auto-hides in Fullscreen** apps/games.

---

## Architecture

```mermaid
flowchart LR
    subgraph Rust["Rust Backend (src-tauri)"]
        W["window.rs & backdrop.rs<br/>Overlay · Click-Through · Fullscreen<br/>Drag & Snap · Desktop Capture"]
        M["media.rs & audio.rs<br/>GSMTC / MPRIS / AppleScript<br/>WASAPI 5-Band Goertzel"]
        N["notifications.rs & hardware.rs<br/>SQLite WPN · Toast Suppressor<br/>Volume OSD · Mic/Cam Privacy"]
        S["quickshare.rs · nearby.rs · mta.rs · shelf.rs<br/>Quick Share · WinRT Share / AirDrop<br/>MTA BLE+Wi-Fi Direct · File Shelf"]
        T["clipboard.rs · devports.rs · system.rs<br/>Clipboard History · Local TCP Ports<br/>Single-Instance · Hotkeys · Autostart"]
    end

    subgraph UI["React + Framer Motion + WebGL2 Frontend (src)"]
        D["DynamicIsland.tsx<br/>State Machine · Spring Morphing<br/>Glass & Solid Themes · i18n"]
        G["liquid-glass/<br/>WebGL2 Refraction Shader Engine"]
        P["Panels<br/>Settings · MTA · Shelf · Ports<br/>Clipboard · Pomodoro · PixelClock"]
    end

    M -- "media-state / audio-levels" --> D
    N -- "app-notification / volume / privacy" --> D
    S -- "quickshare-drag / shelf / mta-*" --> D
    T -- "clipboard-history / dev-ports" --> D
    W -- "fullscreen / position / backdrop" --> D
    D <--> G
    D <--> P
    D -- "Tauri invoke commands" --> Rust
```

---

## Project Structure

```text
cool_widgets/
├── .github/workflows/
│   ├── ci.yml                        # Cross-platform typecheck, build & Rust tests
│   └── release.yml                   # Windows, macOS & Linux release builds
├── src/
│   ├── App.tsx
│   ├── main.tsx
│   ├── i18n.ts                       # Full IT/EN translations
│   ├── styles.css                    # Liquid Glass & Solid themes + animations
│   ├── types/media.ts                # Shared TypeScript interfaces & presets
│   └── components/
│       ├── DynamicIsland.tsx         # Core state machine & spring morphing pill
│       ├── SettingsPanel.tsx         # General + 35+ WebGL2 Liquid Glass controls
│       ├── MtaSharePanel.tsx         # Xiaomi / OPPO / vivo MTA BLE + Wi-Fi Direct UI
│       ├── ShelfPanel.tsx            # File Shelf (drag-out, copy, open, share)
│       ├── ClipboardPanel.tsx        # Raycast-style clipboard history + search
│       ├── DevPortsPanel.tsx         # Local TCP server monitor (open, copy URL, stop)
│       ├── PomodoroPanel.tsx         # Focus timer with presets & countdown
│       ├── PixelClock.tsx            # 7 clock styles, 6 OLED palettes & countdown
│       ├── AudioVisualizer.tsx       # 6-bar symmetric live acoustic waveform
│       ├── MediaControls.tsx         # Play/Pause/Prev/Next controls
│       ├── AppIcon.tsx               # Dedicated SVG app brand icons
│       └── liquid-glass/             # WebGL2 physical refraction shader engine
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json               # Transparent borderless window config
    ├── capabilities/default.json     # Tauri v2 permissions
    ├── patches/tauri-winres/         # Local fix for apostrophes in Windows paths
    └── src/
        ├── main.rs
        ├── lib.rs                    # Tauri commands, 4-zone DragDrop & localized Tray
        ├── window.rs                 # Overlay, click-through, fullscreen & drag-snap
        ├── backdrop.rs               # Live desktop / wallpaper capture for Liquid Glass
        ├── media.rs                  # Windows GSMTC, macOS AppleScript & Linux MPRIS
        ├── audio.rs                  # WASAPI loopback live audio visualizer
        ├── hardware.rs               # Volume OSD & Mic/Camera privacy indicators
        ├── notifications.rs          # Windows Toast listener & multi-locale suppressor
        ├── clipboard.rs              # Clipboard watcher (with password-manager privacy)
        ├── devports.rs               # Local TCP dev server scanner & process control
        ├── shelf.rs                  # File Shelf, RustyFiles integration & OLE drag-out
        ├── quickshare.rs             # Google Quick Share for Android launcher
        ├── nearby.rs                 # Windows Nearby Share / macOS AirDrop / Linux LocalSend
        ├── mta.rs                    # MTA BLE GATT + ECDH P-256 + Wi-Fi Direct engine
        └── system.rs                 # Single-instance guard, global hotkeys & autostart
```

---

## Download (Ready to Run)

Grab the latest pre-built installers for **Windows**, **macOS**, and **Linux** from **[GitHub Releases](https://github.com/fabriziodrr/cool_widgets/releases/latest)**:

- **Windows**: `Cool.Widgets_0.4.1_x64-setup.exe` (NSIS installer — recommended), `Cool.Widgets_0.4.1_x64_en-US.msi` (MSI installer), `cool-widgets-portable-x64.exe` (portable)
- **macOS**: `Cool.Widgets_0.4.1_aarch64.dmg`
- **Linux**: `Cool.Widgets_0.4.1_amd64.deb` & `Cool.Widgets_0.4.1_amd64.AppImage`

---

## Getting Started (Build from Source)

### Prerequisites

- **Windows 11** (WebView2 Runtime is pre-installed)
- **Node.js 20+** and **npm**
- **Rust toolchain** (`rustup` + Visual Studio C++ Build Tools / MSVC)
- *(Optional, for Android file drop)* **[Quick Share from Google](https://www.android.com/better-together/quick-share-app/)**:
  ```powershell
  winget install --id Google.QuickShare -e
  ```

### Run in Development Mode

```powershell
git clone https://github.com/fabriziodrr/cool_widgets.git
cd cool_widgets
npm install
npm run tauri dev
```

### Build Release Executable

```powershell
npm run tauri build
```

The compiled executable and installer will be output in `src-tauri/target/release/`.

---

## Usage Tips

| Action | Result |
| :--- | :--- |
| **Start Spotify / change track** | Pill pops open with cover art, title, artist, and live audio bars |
| **Hover over pill** | Expands into the interactive card (seek bar, controls, theme & position switches) |
| **Drag pill horizontally** | Snaps smoothly to **Left**, **Center**, or **Right** along the top edge |
| **Drag file(s) onto pill** | Opens the **4-Zone Drop Bar** (Quick Share, Mi/OPPO MTA, Nearby PC / AirDrop, File Shelf) |
| **Right-click System Tray icon** | Switch Glass/Solid theme, change position, test notifications, toggle fullscreen auto-hide |

---

## Roadmap

- [x] Minimal Dynamic Island pill with spring animations
- [x] Native Spotify & Windows media integration (GSMTC + album accent colors)
- [x] Real-time WASAPI loopback audio visualizer
- [x] Windows app notifications with brand icons & auto-dismiss
- [x] Drag & Drop file sharing via Google Quick Share (Android)
- [x] Frosted Glass & Solid matte themes
- [x] Draggable Left / Center / Right snap positioning
- [x] Animated 5×7 pixel matrix clock with seconds, date, IT/EN formats & 6 color palettes
- [x] Clipboard text history (`Alt + V`) with search & 1-click re-copy
- [x] Volume OSD & macOS-style Mic/Camera privacy indicator dots
- [x] Built-in Pomodoro / Focus timer with chime & alert
- [x] Start with Windows autostart toggle & duplicate Windows toast suppressor
- [x] File Shelf (dual drop zone with Quick Share + native `CF_HDROP` file copy)
- [x] Dev Ports Monitor (`localhost` live server list with 1-click open & kill)
- [x] WebGL2 Liquid Glass shader engine with full optical settings + 7 clock styles & 7 UI fonts
- [x] RustyFiles integration (reveal, open, OLE drag-out, DesktopCover support)
- [x] Native Windows Nearby Sharing (WinRT Share Sheet) & 4-zone Drop Bar
- [x] Cross-platform native backends & CI builds for macOS & Linux
- [x] Chinese ROM phone sharing (Xiaomi / OPPO / vivo / OnePlus / Realme Mutual Transmission Alliance — BLE GATT + ECDH P-256 + Wi-Fi Direct)
- [x] Single-instance guard & clean in-place NSIS upgrades
- [ ] System stats mini-widget (CPU / RAM / GPU / Battery)
- [ ] Multi-monitor selector & live Weather widget

---

<div align="center">
Made with Rust &amp; Tauri v2 for Windows 11.
</div>
