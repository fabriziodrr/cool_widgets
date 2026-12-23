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

- **Spotify & Universal Media Island (Native Windows GSMTC)**
  - Works out of the box with **Spotify**, Chrome/YouTube, Apple Music, Edge, VLC, and any Windows media player — **no OAuth, no API keys, no rate limits**.
  - Automatic spring pop-out animation on track start/change with **real-time dominant color extraction** from the album cover.
  - Hover to expand into a full player card with artwork, clickable progress scrubber (`seek`), and **Previous / Play-Pause / Next** controls.
- **Live Audio Visualizer (WASAPI Loopback)**
  - Captures system render audio in loopback mode and runs a lightweight 5-band Goertzel frequency analyzer in Rust.
  - Shuts down completely (**0% CPU**) whenever audio is paused.
- **Real-Time Windows App Notifications**
  - Reads live Windows Toast notifications (`wpndatabase.db`, read-only) from WhatsApp, Discord, Telegram, Antigravity, Mail, Chrome, Slack, Teams, VS Code, and more.
  - Extracts **real native Windows application icons** via Shell (`shell:AppsFolder` + `IShellItemImageFactory`) + contact avatars from toast XML payloads, with **configurable auto-dismiss duration (2s–12s)** and a live countdown hairline.
- **Built-In Settings Panel (`⚙`)**
  - Open directly from the pill or System Tray to configure **Theme** (`Glass` / `Solid`), **Base Position** (`Left` / `Center` / `Right`), **Notification Duration** (`2s–12s` + instant test button), and **Auto-Hide in Fullscreen** — all persisted automatically.
- **Animated 5×7 Pixel Matrix Clock & Date (Idle Mode)**
  - Retro-futuristic glowing dot-matrix pixel clock with live **animated per-digit seconds** (`HH:MM:SS`), pulsing colons, and crisp 3×5 pixel date (`MER 23 DIC`) whenever Spotify isn't playing.
- **Clipboard Text History (`📋`)**
  - Native Windows clipboard watcher (`GetClipboardSequenceNumber` + `CF_UNICODETEXT`, 0% idle CPU) storing the last 25 copied text snippets with instant deduplication, search filter, 1-click re-copy, and item deletion.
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

- **`Cool Widgets_0.1.0_x64-setup.exe`** — Recommended Windows installer (NSIS)
- **`Cool Widgets_0.1.0_x64_en-US.msi`** — Windows MSI package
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
- [x] Animated 5×7 pixel matrix clock with seconds & date
- [x] Clipboard text history panel with search & 1-click re-copy
- [ ] System stats mini-widget (CPU / RAM / GPU / Battery)
- [ ] Volume & Brightness custom glass OSD
- [ ] Weather & Pomodoro timer modes
- [ ] Multi-monitor selector & auto-start on Windows boot

---

<div align="center">
Made with Rust &amp; Tauri v2 for Windows 11.
</div>
