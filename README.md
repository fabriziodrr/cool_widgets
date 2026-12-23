<div align="center">

# Cool Widgets

**Minimal Frosted-Glass Dynamic Island & Desktop Widget Suite for Windows 11**

Built with **Rust**, **Tauri v2**, **Win32/WinRT**, and **React** — lightweight, native-feeling, and zero API keys required.

![Platform](https://img.shields.io/badge/Windows-11-0078D6?style=for-the-badge&logo=windows11&logoColor=white)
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
  - Configure **Language** (`Italiano` / `English`), **Theme** (`Glass` / `Solid`), **Clock Color**, **Base Position** (`Left` / `Center` / `Right`), **Notification Duration**, **Hide Windows Popups**, **Hide in Fullscreen**, and **Start with Windows**.
- **Dual Drop Zone: Quick Share (Android) & File Shelf (`📦`)**
  - Drag any file(s) onto the pill to reveal two side-by-side drop zones: drop left for **Google Quick Share** (Android), or drop right to park files on the **File Shelf**.
  - Click any parked file to copy the real file (`CF_HDROP`) to Windows Clipboard for instant `Ctrl+V` into Explorer, Discord, Mail, or Desktop, or reveal/send to Android with 1 click.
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
        W["window.rs<br/>Win32 Overlay · Click-Through<br/>Fullscreen Detect · Drag & Snap"]
        M["media.rs<br/>WinRT GSMTC · Artwork<br/>Dominant RGB Extraction"]
        A["audio.rs<br/>WASAPI Loopback<br/>5-Band Goertzel Analyzer"]
        N["notifications.rs<br/>SQLite WPN Reader<br/>Toast XML & Icon Parser"]
        Q["quickshare.rs<br/>Google Quick Share<br/>Context-Menu Launcher"]
    end

    subgraph UI["React + Framer Motion Frontend (src)"]
        D["DynamicIsland.tsx<br/>Spring Physics · Modes<br/>Glass & Solid Themes"]
        V["AudioVisualizer.tsx"]
        I["AppIcon.tsx"]
        C["MediaControls.tsx"]
    end

    M -- "media-state" --> D
    A -- "audio-levels (30fps)" --> V
    N -- "app-notification" --> D
    Q -- "quickshare-drag" --> D
    W -- "fullscreen / position / cursor" --> D
    D -- "Tauri invoke commands" --> Rust
```

---

## Project Structure

```text
cool_widgets/
├── src/
│   ├── App.tsx
│   ├── main.tsx
│   ├── styles.css                    # Frosted Glass & Solid themes + animations
│   ├── types/media.ts                # Shared TypeScript interfaces
│   └── components/
│       ├── DynamicIsland.tsx         # Core state machine & spring morphing pill
│       ├── AudioVisualizer.tsx       # 5-band live equalizer bars
│       ├── MediaControls.tsx         # Play/Pause/Prev/Next controls
│       └── AppIcon.tsx               # Dedicated SVG app brand icons
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json               # Transparent borderless window config
    ├── capabilities/default.json     # Tauri v2 permissions
    ├── patches/tauri-winres/         # Local fix for apostrophes in Windows paths
    └── src/
        ├── main.rs
        ├── lib.rs                    # Commands, DragDrop events & System Tray
        ├── window.rs                 # Win32 overlay, click-through & drag-snap
        ├── media.rs                  # Windows GSMTC Spotify/media integration
        ├── audio.rs                  # WASAPI loopback live audio visualizer
        ├── notifications.rs          # Windows Toast notification listener
        └── quickshare.rs             # Google Quick Share for Android launcher
```

---

## Download (Ready to Run)

Grab the latest pre-built Windows installer or standalone portable `.exe` from **[GitHub Releases](https://github.com/fabriziodrr/cool_widgets/releases/latest)**:

- **`Cool Widgets_0.2.0_x64-setup.exe`** — Recommended Windows installer (NSIS)
- **`Cool Widgets_0.2.0_x64_en-US.msi`** — Windows MSI package
- **`cool-widgets-portable-x64.exe`** — Zero-install standalone executable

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
| **Drag file(s) onto pill** | Opens **Quick Share** directly on the Android send screen |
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
- [ ] System stats mini-widget (CPU / RAM / GPU / Battery)
- [ ] Multi-monitor selector & live Weather widget

---

<div align="center">
Made with Rust &amp; Tauri v2 for Windows 11.
</div>
