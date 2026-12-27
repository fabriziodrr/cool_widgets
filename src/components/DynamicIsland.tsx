import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Archive,
  CheckCircle2,
  ClipboardList,
  Disc3,
  Download,
  Laptop,
  MoveHorizontal,
  Music2,
  Radio,
  Settings,
  Share2,
  Terminal,
  Timer,
  UploadCloud,
  Volume1,
  Volume2,
  VolumeX,
} from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import {
  AppLocale,
  AppNotification,
  ClipboardEntry,
  ClockColorPreset,
  ClockStyle,
  DEFAULT_LIQUID_GLASS,
  DEFAULT_MEDIA_STATE,
  DevPortEntry,
  IslandMode,
  LiquidGlassSettings,
  MediaState,
  MtaCapabilities,
  MtaDevice,
  MtaDropFilesPayload,
  MtaTransferState,
  PillPosition,
  PillTheme,
  PrivacyStatus,
  QuickShareDragPayload,
  ShelfItem,
  UI_FONT_STACKS,
  UiFontPreset,
  VolumeState,
} from "../types/media";
import { AppIcon } from "./AppIcon";
import { AudioVisualizer } from "./AudioVisualizer";
import { ClipboardPanel } from "./ClipboardPanel";
import { DevPortsPanel } from "./DevPortsPanel";
import { MediaControls } from "./MediaControls";
import { MtaSharePanel } from "./MtaSharePanel";
import { CLOCK_PALETTES, PixelClock, PixelCountdown } from "./PixelClock";
import { PomodoroPanel } from "./PomodoroPanel";
import { SettingsPanel } from "./SettingsPanel";
import { ShelfPanel } from "./ShelfPanel";
import {
  GlassLayer,
  followGlass,
  type GlassOptics,
} from "./liquid-glass/glass-layer";

const THEME_STORAGE_KEY = "cool-widgets-theme";
const POSITION_STORAGE_KEY = "cool-widgets-position";
const NOTIF_DURATION_STORAGE_KEY = "cool-widgets-notif-duration";
const AUTOHIDE_STORAGE_KEY = "cool-widgets-autohide-fullscreen";
const SUPPRESS_BANNERS_STORAGE_KEY = "cool-widgets-suppress-win-banners";
const LOCALE_STORAGE_KEY = "cool-widgets-locale";
const CLOCK_COLOR_STORAGE_KEY = "cool-widgets-clock-color";
const CLOCK_STYLE_STORAGE_KEY = "cool-widgets-clock-style";
const UI_FONT_STORAGE_KEY = "cool-widgets-ui-font";
const LIQUID_GLASS_STORAGE_KEY = "cool-widgets-liquid-glass-v3";

const DIMENSIONS: Record<IslandMode, { width: number; height: number; radius: number }> = {
  idle: { width: 256, height: 36, radius: 19 },
  "idle-hover": { width: 344, height: 56, radius: 22 },
  compact: { width: 348, height: 38, radius: 20 },
  announce: { width: 414, height: 50, radius: 25 },
  expanded: { width: 398, height: 172, radius: 28 },
  notification: { width: 416, height: 84, radius: 26 },
  quickshare: { width: 444, height: 92, radius: 26 },
  settings: { width: 404, height: 432, radius: 24 },
  clipboard: { width: 396, height: 256, radius: 24 },
  shelf: { width: 396, height: 256, radius: 24 },
  ports: { width: 396, height: 256, radius: 24 },
  mta: { width: 396, height: 268, radius: 24 },
  volume: { width: 286, height: 42, radius: 21 },
  timer: { width: 386, height: 196, radius: 24 },
};

function playTimerChime() {
  try {
    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;
    const ctx = new AudioCtx();
    const notes = [880, 1174.66];
    notes.forEach((freq, i) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.value = freq;
      const start = ctx.currentTime + i * 0.16;
      gain.gain.setValueAtTime(0.0001, start);
      gain.gain.exponentialRampToValueAtTime(0.14, start + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.0001, start + 0.45);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(start);
      osc.stop(start + 0.48);
    });
    window.setTimeout(() => {
      ctx.close().catch(() => {});
    }, 900);
  } catch {
    // Audio playback optional
  }
}

const SPRING_CONFIG = {
  type: "spring" as const,
  stiffness: 430,
  damping: 33,
  mass: 0.84,
};

const MINI_CLOCK_WIDTH: Record<ClockStyle, number> = {
  pixel: 78,
  dots: 78,
  segment: 72,
  minimal: 62,
  mono: 68,
  serif: 64,
  thin: 62,
};

let textMeasureCtx: CanvasRenderingContext2D | null | undefined;

function measureTextWidth(
  text: string,
  fontFamily: string,
  sizePx: number,
  weight = 600
): number {
  if (!text) return 0;
  try {
    if (textMeasureCtx === undefined) {
      const canvas = document.createElement("canvas");
      textMeasureCtx = canvas.getContext("2d");
    }
    if (textMeasureCtx) {
      textMeasureCtx.font = `${weight} ${sizePx}px ${fontFamily}`;
      return Math.ceil(textMeasureCtx.measureText(text).width);
    }
  } catch {
    // Fallback if canvas context is unavailable
  }
  return Math.ceil(text.length * sizePx * 0.58);
}

function formatTime(secs: number): string {
  if (!Number.isFinite(secs) || secs < 0) return "0:00";
  const whole = Math.floor(secs);
  const m = Math.floor(whole / 60);
  const s = whole % 60;
  return `${m}:${s.toString().padStart(2, "0")}`;
}

const SpotifyBadge: React.FC<{ size?: number }> = ({ size = 13 }) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="#1ED760"
    aria-label="Spotify"
    style={{ flexShrink: 0 }}
  >
    <path d="M12 0C5.4 0 0 5.4 0 12s5.4 12 12 12 12-5.4 12-12S18.66 0 12 0zm5.521 17.34c-.24.359-.66.48-1.021.24-2.82-1.74-6.36-2.101-10.561-1.141-.418.122-.779-.179-.899-.539-.12-.421.18-.78.54-.9 4.56-1.021 8.52-.6 11.64 1.32.42.18.479.659.301 1.02zm1.44-3.3c-.301.42-.841.6-1.262.3-3.239-1.98-8.159-2.58-11.939-1.38-.479.12-1.02-.12-1.14-.6-.12-.48.12-1.021.6-1.141C9.6 9.9 15 10.561 18.72 12.84c.361.181.54.78.241 1.2zm.12-3.36C15.24 8.4 8.82 8.16 5.16 9.301c-.6.179-1.2-.181-1.38-.721-.18-.601.18-1.2.72-1.381 4.26-1.26 11.28-1.02 15.72 1.621.539.3.719 1.02.419 1.56-.299.421-1.02.599-1.559.3z" />
  </svg>
);

export const DynamicIsland: React.FC = () => {
  const [locale, setLocale] = useState<AppLocale>(() => {
    const saved = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    return saved === "en" ? "en" : "it";
  });

  const [theme, setTheme] = useState<PillTheme>(() => {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    return saved === "solid" ? "solid" : "glass";
  });

  const [clockStyle, setClockStyle] = useState<ClockStyle>(() => {
    const saved = window.localStorage.getItem(CLOCK_STYLE_STORAGE_KEY);
    if (
      saved === "dots" ||
      saved === "segment" ||
      saved === "minimal" ||
      saved === "mono" ||
      saved === "serif" ||
      saved === "thin"
    ) {
      return saved;
    }
    return "pixel";
  });

  const [uiFont, setUiFont] = useState<UiFontPreset>(() => {
    const saved = window.localStorage.getItem(UI_FONT_STORAGE_KEY);
    if (
      saved === "inter" ||
      saved === "grotesk" ||
      saved === "rounded" ||
      saved === "mono" ||
      saved === "serif" ||
      saved === "condensed"
    ) {
      return saved;
    }
    return "system";
  });

  const [clockColor, setClockColor] = useState<ClockColorPreset>(() => {
    const saved = window.localStorage.getItem(CLOCK_COLOR_STORAGE_KEY);
    if (
      saved === "emerald" ||
      saved === "amber" ||
      saved === "rose" ||
      saved === "violet" ||
      saved === "mono"
    ) {
      return saved;
    }
    return "ice";
  });

  const [position, setPosition] = useState<PillPosition>(() => {
    const saved = window.localStorage.getItem(POSITION_STORAGE_KEY);
    if (saved === "left" || saved === "right") return saved;
    return "center";
  });

  const [notifDurationSecs, setNotifDurationSecs] = useState<number>(() => {
    const raw = Number(window.localStorage.getItem(NOTIF_DURATION_STORAGE_KEY));
    if (Number.isFinite(raw) && raw >= 2 && raw <= 12) return Math.round(raw);
    return 4;
  });

  const [suppressWindowsBanners, setSuppressWindowsBanners] = useState<boolean>(() => {
    const saved = window.localStorage.getItem(SUPPRESS_BANNERS_STORAGE_KEY);
    return saved === "false" ? false : true;
  });

  const [autoHideFullscreen, setAutoHideFullscreen] = useState<boolean>(() => {
    const saved = window.localStorage.getItem(AUTOHIDE_STORAGE_KEY);
    return saved === "false" ? false : true;
  });

  const [autostart, setAutostart] = useState(false);

  const [liquidGlass, setLiquidGlass] = useState<LiquidGlassSettings>(() => {
    try {
      const raw = window.localStorage.getItem(LIQUID_GLASS_STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<LiquidGlassSettings>;
        return { ...DEFAULT_LIQUID_GLASS, ...parsed };
      }
    } catch {
      // Ignore invalid stored config
    }
    return { ...DEFAULT_LIQUID_GLASS };
  });

  const backdropCanvasRef = useRef<HTMLCanvasElement>(null);
  const backdropImgRef = useRef<HTMLImageElement | null>(null);

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [clipboardOpen, setClipboardOpen] = useState(false);
  const [timerOpen, setTimerOpen] = useState(false);
  const [shelfOpen, setShelfOpen] = useState(false);
  const [portsOpen, setPortsOpen] = useState(false);
  const [mtaOpen, setMtaOpen] = useState(false);
  const [mtaTargetShelfId, setMtaTargetShelfId] = useState<number | null>(null);
  const [mtaDroppedFiles, setMtaDroppedFiles] = useState<MtaDropFilesPayload | null>(null);
  const [clipboardItems, setClipboardItems] = useState<ClipboardEntry[]>([]);
  const [shelfItems, setShelfItems] = useState<ShelfItem[]>([]);
  const [devPorts, setDevPorts] = useState<DevPortEntry[]>([]);
  const [mtaDevices, setMtaDevices] = useState<MtaDevice[]>([]);
  const [mtaTransfer, setMtaTransfer] = useState<MtaTransferState>({
    status: "idle",
    deviceName: "",
    fileCount: 0,
    fileName: "",
    bytesSent: 0,
    totalBytes: 0,
    progress: 0,
    message: "",
  });
  const [mtaCaps, setMtaCaps] = useState<MtaCapabilities>({
    supported: true,
    scanning: false,
    platform: "windows",
    note: "",
  });
  const [dragPreviewZone, setDragPreviewZone] = useState<PillPosition | null>(null);

  // Volume OSD & Privacy indicators
  const [volumeOsd, setVolumeOsd] = useState<VolumeState | null>(null);
  const volumeTimerRef = useRef<number | null>(null);
  const [privacy, setPrivacy] = useState<PrivacyStatus>({
    micActive: false,
    camActive: false,
  });

  // Pomodoro / Timer state
  const [timerTotalSecs, setTimerTotalSecs] = useState(25 * 60);
  const [timerRemainingSecs, setTimerRemainingSecs] = useState(25 * 60);
  const [timerRunning, setTimerRunning] = useState(false);
  const timerRemainingRef = useRef(timerRemainingSecs);
  timerRemainingRef.current = timerRemainingSecs;
  const localeRef = useRef<AppLocale>(locale);
  localeRef.current = locale;

  const [media, setMedia] = useState<MediaState>(DEFAULT_MEDIA_STATE);
  const [levels, setLevels] = useState<number[]>([0, 0, 0, 0, 0]);
  const [hovered, setHovered] = useState(false);
  const [announcing, setAnnouncing] = useState(false);
  const [shimmerKey, setShimmerKey] = useState(0);
  const [fullscreenHidden, setFullscreenHidden] = useState(false);
  const [userHidden, setUserHidden] = useState(false);
  const [now, setNow] = useState(() => new Date());
  const [elapsedSecs, setElapsedSecs] = useState(0);

  // Notifications queue (tracked with refs to avoid StrictMode double-enqueue)
  const [activeNotif, setActiveNotif] = useState<(AppNotification & { seq: number }) | null>(null);
  const activeNotifRef = useRef<(AppNotification & { seq: number }) | null>(null);
  const notifQueueRef = useRef<(AppNotification & { seq: number })[]>([]);
  const seenNotifIdsRef = useRef<Set<number>>(new Set());
  const notifSeqRef = useRef(0);
  const notifTimerRef = useRef<number | null>(null);

  // Quick Share Drag & Drop state
  const [quickShare, setQuickShare] = useState<QuickShareDragPayload | null>(null);
  const quickShareTimerRef = useRef<number | null>(null);

  const pillRef = useRef<HTMLDivElement>(null);
  const leaveTimerRef = useRef<number | null>(null);
  const announceTimerRef = useRef<number | null>(null);
  const prevTrackRef = useRef<string>("");
  const prevPlayingRef = useRef<boolean>(false);

  const applyLocale = useCallback((next: AppLocale) => {
    setLocale(next);
    window.localStorage.setItem(LOCALE_STORAGE_KEY, next);
    invoke("set_app_locale", { locale: next })
      .then(() =>
        invoke<MtaCapabilities>("mta_get_capabilities")
          .then((caps) => setMtaCaps(caps))
          .catch(() => {})
      )
      .catch(() => {});
  }, []);

  // Stable MTA callbacks so MtaSharePanel's scan lifecycle effect only runs on mount/unmount
  const handleMtaStartScan = useCallback(() => {
    invoke("mta_start_scan").catch(() => {});
    invoke<MtaDevice[]>("mta_get_devices")
      .then((devs) => setMtaDevices(devs))
      .catch(() => {});
    invoke<MtaTransferState>("mta_get_transfer_state")
      .then((st) => setMtaTransfer(st))
      .catch(() => {});
  }, []);

  const handleMtaRestartScan = useCallback(() => {
    invoke("mta_restart_scan").catch(() => {});
  }, []);

  const handleMtaStopScan = useCallback(() => {
    invoke("mta_stop_scan").catch(() => {});
  }, []);

  const handleMtaCancelTransfer = useCallback(() => {
    invoke("mta_cancel_transfer").catch(() => {});
  }, []);

  const handleMtaDismissTransfer = useCallback(() => {
    invoke("mta_reset_transfer").catch(() => {});
  }, []);

  const applyTheme = useCallback((next: PillTheme, syncBackend = true) => {
    setTheme(next);
    window.localStorage.setItem(THEME_STORAGE_KEY, next);
    if (syncBackend) {
      invoke("sync_theme_menu", { theme: next }).catch(() => {});
    }
  }, []);

  const applyClockStyle = useCallback((next: ClockStyle) => {
    setClockStyle(next);
    window.localStorage.setItem(CLOCK_STYLE_STORAGE_KEY, next);
  }, []);

  const applyUiFont = useCallback((next: UiFontPreset) => {
    setUiFont(next);
    window.localStorage.setItem(UI_FONT_STORAGE_KEY, next);
  }, []);

  useEffect(() => {
    document.documentElement.style.setProperty("--ui-font", UI_FONT_STACKS[uiFont]);
  }, [uiFont]);

  const applyClockColor = useCallback((next: ClockColorPreset) => {
    setClockColor(next);
    window.localStorage.setItem(CLOCK_COLOR_STORAGE_KEY, next);
  }, []);

  const applySuppressBanners = useCallback((enabled: boolean) => {
    setSuppressWindowsBanners(enabled);
    window.localStorage.setItem(SUPPRESS_BANNERS_STORAGE_KEY, String(enabled));
    invoke("set_suppress_windows_banners", { enabled }).catch(() => {});
  }, []);

  const applyPosition = useCallback(
    (next: PillPosition, syncBackend = true, animate = true) => {
      setPosition(next);
      window.localStorage.setItem(POSITION_STORAGE_KEY, next);
      if (syncBackend) {
        invoke("set_island_position", { position: next, animate }).catch(() => {});
      }
    },
    []
  );

  const applyNotifDuration = useCallback((secs: number) => {
    const clamped = Math.max(2, Math.min(12, Math.round(secs)));
    setNotifDurationSecs(clamped);
    window.localStorage.setItem(NOTIF_DURATION_STORAGE_KEY, String(clamped));
  }, []);

  const updateLiquidGlass = useCallback((patch: Partial<LiquidGlassSettings>) => {
    setLiquidGlass((prev) => {
      const next = { ...prev, ...patch };
      window.localStorage.setItem(LIQUID_GLASS_STORAGE_KEY, JSON.stringify(next));
      return next;
    });
  }, []);

  const resetLiquidGlass = useCallback(() => {
    const fresh = { ...DEFAULT_LIQUID_GLASS };
    setLiquidGlass(fresh);
    window.localStorage.setItem(LIQUID_GLASS_STORAGE_KEY, JSON.stringify(fresh));
  }, []);

  // Sync Rust Windows desktop backdrop capture with Glass theme & liveDesktop setting
  useEffect(() => {
    invoke("set_backdrop_mode", {
      active: theme === "glass",
      liveDesktop: liquidGlass.liveDesktop,
    }).catch(() => {});
  }, [theme, liquidGlass.liveDesktop]);

  // Receive live Windows desktop / wallpaper frames from Rust and paint onto hidden backdrop canvas
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;

    if (!backdropImgRef.current) {
      backdropImgRef.current = new Image();
      backdropImgRef.current.decoding = "async";
    }

    listen<string>("desktop-backdrop", (e) => {
      if (disposed || !e.payload) return;
      const img = backdropImgRef.current;
      const canvas = backdropCanvasRef.current;
      if (!img || !canvas) return;

      img.onload = () => {
        if (disposed) return;
        const ctx = canvas.getContext("2d");
        if (!ctx) return;
        ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
        pillRef.current?.dispatchEvent(new Event("glass-measure"));
      };
      img.src = e.payload;
    })
      .then((fn) => {
        if (disposed) fn();
        else unlisten = fn;
      })
      .catch(() => {});

    return () => {
      disposed = true;
      if (unlisten) unlisten();
    };
  }, []);

  const glassOptics = useMemo<GlassOptics>(
    () => ({
      tintColor: liquidGlass.tintColor,
      borderColor: liquidGlass.borderColor,
      borderAlpha: liquidGlass.borderAlpha,
      borderWidth: liquidGlass.borderWidth,
      outlineColor: liquidGlass.outlineColor,
      outlineAlpha: liquidGlass.outlineAlpha,
      outlineWidth: liquidGlass.outlineWidth,
      frostMix: liquidGlass.frostMix,
      frostEdge: liquidGlass.frostEdge,
      saturation: liquidGlass.saturation,
      clearBlur: liquidGlass.clearBlur,
      clearBlurEdge: liquidGlass.clearBlurEdge,
      refraction: liquidGlass.refraction,
      bendMode: liquidGlass.bendMode,
      bendDepth: liquidGlass.bendDepth,
      bendCurve: liquidGlass.bendCurve,
      dispersion: liquidGlass.dispersion,
      magnify: liquidGlass.magnify,
      zoom: liquidGlass.zoom,
      rimShine: liquidGlass.rimShine,
      light: liquidGlass.light,
      rim: liquidGlass.rim,
      rimWidth: liquidGlass.rimWidth,
      bevel: liquidGlass.bevel,
      fresnel: liquidGlass.fresnel,
      inner: liquidGlass.inner,
      reflection: liquidGlass.reflection,
      caustic: liquidGlass.caustic,
      mirror: liquidGlass.mirror,
      cursorLight: liquidGlass.cursorLight,
      shadow: liquidGlass.shadow,
      shadowSoftness: liquidGlass.shadowSoftness,
      shadowOffset: liquidGlass.shadowOffset,
      shadowFlush: liquidGlass.shadowFlush,
      dark: {
        tint: liquidGlass.tint,
        tintColor: liquidGlass.tintColor,
        borderColor: liquidGlass.borderColor,
        borderAlpha: liquidGlass.borderAlpha,
        outlineColor: liquidGlass.outlineColor,
        outlineAlpha: liquidGlass.outlineAlpha,
      },
    }),
    [liquidGlass]
  );

  const applyAutoHide = useCallback((enabled: boolean, syncBackend = true) => {
    setAutoHideFullscreen(enabled);
    window.localStorage.setItem(AUTOHIDE_STORAGE_KEY, String(enabled));
    if (syncBackend) {
      invoke("set_auto_hide_fullscreen", { enabled }).catch(() => {});
    }
  }, []);

  const applyAutostart = useCallback((enabled: boolean) => {
    setAutostart(enabled);
    invoke<boolean>("set_autostart_enabled", { enabled })
      .then((ok) => {
        if (!ok) setAutostart(!enabled);
      })
      .catch(() => {});
  }, []);

  // Sync saved preferences to Rust backend on startup
  useEffect(() => {
    invoke("sync_theme_menu", { theme }).catch(() => {});
  }, [theme]);

  useEffect(() => {
    const savedLocale = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    const initialLocale: AppLocale = savedLocale === "en" ? "en" : "it";
    invoke("set_app_locale", { locale: initialLocale })
      .then(() =>
        invoke<MtaCapabilities>("mta_get_capabilities")
          .then((caps) => setMtaCaps(caps))
          .catch(() => {})
      )
      .catch(() => {});

    const savedPos = window.localStorage.getItem(POSITION_STORAGE_KEY);
    const initialPos: PillPosition =
      savedPos === "left" || savedPos === "right" ? savedPos : "center";
    invoke("set_island_position", { position: initialPos, animate: false }).catch(
      () => {}
    );

    const savedAutoHide = window.localStorage.getItem(AUTOHIDE_STORAGE_KEY);
    const initialAutoHide = savedAutoHide === "false" ? false : true;
    invoke("set_auto_hide_fullscreen", { enabled: initialAutoHide }).catch(
      () => {}
    );

    const savedSuppress = window.localStorage.getItem(SUPPRESS_BANNERS_STORAGE_KEY);
    const initialSuppress = savedSuppress === "false" ? false : true;
    invoke("set_suppress_windows_banners", { enabled: initialSuppress }).catch(
      () => {}
    );

    invoke<boolean>("get_autostart_enabled")
      .then((v) => setAutostart(v))
      .catch(() => {});

    invoke<PrivacyStatus>("get_privacy_status")
      .then((p) => setPrivacy(p))
      .catch(() => {});
  }, []);

  // Close open panels with Escape
  useEffect(() => {
    if (!settingsOpen && !clipboardOpen && !timerOpen && !shelfOpen && !portsOpen && !mtaOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setSettingsOpen(false);
        setClipboardOpen(false);
        setTimerOpen(false);
        setShelfOpen(false);
        setPortsOpen(false);
        setMtaOpen(false);
        setMtaTargetShelfId(null);
        setMtaDroppedFiles(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [settingsOpen, clipboardOpen, timerOpen, shelfOpen, portsOpen, mtaOpen]);

  const handlePillPointerDown = useCallback(
    (e: React.PointerEvent<HTMLDivElement>) => {
      if (
        e.button !== 0 ||
        settingsOpen ||
        clipboardOpen ||
        timerOpen ||
        shelfOpen ||
        portsOpen ||
        mtaOpen
      )
        return;
      const target = e.target as HTMLElement | null;
      if (target?.closest("button, input, .progress-track")) return;

      const startX = e.clientX;
      let started = false;

      const onMove = (ev: PointerEvent) => {
        if (!started && Math.abs(ev.clientX - startX) > 10) {
          started = true;
          cleanup();
          invoke("begin_pill_drag").catch(() => {});
        }
      };

      const cleanup = () => {
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", cleanup);
        window.removeEventListener("pointercancel", cleanup);
      };

      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", cleanup);
      window.addEventListener("pointercancel", cleanup);
    },
    [settingsOpen, clipboardOpen, timerOpen, shelfOpen, portsOpen, mtaOpen]
  );

  // Dismiss current notification and return to next queued one or initial pill
  const dismissNotification = useCallback(() => {
    if (notifTimerRef.current) {
      window.clearTimeout(notifTimerRef.current);
      notifTimerRef.current = null;
    }
    const next = notifQueueRef.current.shift() ?? null;
    activeNotifRef.current = next;
    setActiveNotif(next);
  }, []);

  // Enqueue a deduplicated notification safely outside React state updaters
  const enqueueNotification = useCallback((notif: AppNotification) => {
    if (seenNotifIdsRef.current.has(notif.id)) return;
    seenNotifIdsRef.current.add(notif.id);
    if (seenNotifIdsRef.current.size > 40) {
      const first = seenNotifIdsRef.current.values().next().value;
      if (first !== undefined) seenNotifIdsRef.current.delete(first);
    }

    const item = { ...notif, seq: ++notifSeqRef.current };
    setShimmerKey((k) => k + 1);

    if (!activeNotifRef.current) {
      activeNotifRef.current = item;
      setActiveNotif(item);
    } else if (notifQueueRef.current.length < 4) {
      notifQueueRef.current.push(item);
    }
  }, []);

  // Always auto-dismiss notifications after configured duration
  useEffect(() => {
    if (!activeNotif) return;
    if (notifTimerRef.current) {
      window.clearTimeout(notifTimerRef.current);
      notifTimerRef.current = null;
    }
    const durationMs = notifDurationSecs * 1000;
    notifTimerRef.current = window.setTimeout(() => {
      dismissNotification();
    }, durationMs);
    return () => {
      if (notifTimerRef.current) {
        window.clearTimeout(notifTimerRef.current);
        notifTimerRef.current = null;
      }
    };
  }, [activeNotif?.seq, notifDurationSecs, dismissNotification]);

  // Drift-free Pomodoro countdown ticker anchored to wall-clock target timestamp
  useEffect(() => {
    if (!timerRunning) return;
    const endAt = Date.now() + timerRemainingRef.current * 1000;
    const id = window.setInterval(() => {
      const next = Math.max(0, Math.ceil((endAt - Date.now()) / 1000));
      if (next <= 0) {
        window.clearInterval(id);
        setTimerRemainingSecs(0);
        setTimerRunning(false);
        playTimerChime();
        const tr = TRANSLATIONS[localeRef.current].timer;
        enqueueNotification({
          id: Date.now(),
          appName: tr.title,
          appKey: "timer",
          appId: "timer",
          title: tr.finishedTitle,
          body: tr.finishedBody,
          accentColor: [251, 146, 60],
          arrivalMs: Date.now(),
        });
        return;
      }
      setTimerRemainingSecs((prev) => (prev === next ? prev : next));
    }, 250);
    return () => window.clearInterval(id);
  }, [timerRunning, enqueueNotification]);

  const showVolumeOsd = useCallback((vol: VolumeState) => {
    setVolumeOsd(vol);
    if (volumeTimerRef.current) {
      window.clearTimeout(volumeTimerRef.current);
    }
    volumeTimerRef.current = window.setTimeout(() => {
      setVolumeOsd(null);
    }, 1650);
  }, []);

  const triggerAnnouncement = useCallback(() => {
    setAnnouncing(true);
    setShimmerKey((k) => k + 1);
    if (announceTimerRef.current) {
      window.clearTimeout(announceTimerRef.current);
    }
    announceTimerRef.current = window.setTimeout(() => {
      setAnnouncing(false);
    }, 3000);
  }, []);

  // Subscribe to Rust backend events (with StrictMode-safe async cleanup)
  useEffect(() => {
    let disposed = false;
    const unlisteners: Array<() => void> = [];

    const register = <T,>(
      event: string,
      handler: (payload: T) => void
    ) => {
      listen<T>(event, (e) => {
        if (!disposed) handler(e.payload);
      })
        .then((unlisten) => {
          if (disposed) {
            unlisten();
          } else {
            unlisteners.push(unlisten);
          }
        })
        .catch(() => {});
    };

    const handleState = (next: MediaState) => {
      setMedia(next);

      const trackChanged =
        next.hasSession &&
        next.trackId.length > 0 &&
        next.trackId !== prevTrackRef.current;
      const justStartedPlaying =
        next.hasSession && next.isPlaying && !prevPlayingRef.current;

      if (trackChanged || justStartedPlaying) {
        triggerAnnouncement();
      }

      prevTrackRef.current = next.trackId;
      prevPlayingRef.current = next.isPlaying;
    };

    invoke<MediaState>("get_media_state")
      .then((st) => {
        if (!disposed) handleState(st);
      })
      .catch(() => {});

    invoke<ClipboardEntry[]>("get_clipboard_history")
      .then((items) => {
        if (!disposed) setClipboardItems(items);
      })
      .catch(() => {});

    invoke<ShelfItem[]>("get_shelf_items")
      .then((items) => {
        if (!disposed) setShelfItems(items);
      })
      .catch(() => {});

    invoke<DevPortEntry[]>("get_dev_ports")
      .then((ports) => {
        if (!disposed) setDevPorts(ports);
      })
      .catch(() => {});

    invoke<MtaCapabilities>("mta_get_capabilities")
      .then((caps) => {
        if (!disposed) setMtaCaps(caps);
      })
      .catch(() => {});

    register<MediaState>("media-state", handleState);
    register<number[]>("audio-levels", (lvls) => setLevels(lvls));
    register<boolean>("fullscreen-changed", (fs) => setFullscreenHidden(fs));
    register<boolean>("user-hidden-changed", (h) => setUserHidden(h));
    register<string>("theme-changed", (t) => {
      applyTheme(t === "solid" ? "solid" : "glass", false);
    });
    register<AppNotification>("app-notification", enqueueNotification);
    register<QuickShareDragPayload>("quickshare-drag", (payload) => {
      if (quickShareTimerRef.current) {
        window.clearTimeout(quickShareTimerRef.current);
        quickShareTimerRef.current = null;
      }

      if (payload.state === "leave") {
        setQuickShare((prev) => (prev?.state === "enter" ? null : prev));
        return;
      }

      setQuickShare(payload);
      if (payload.state === "sent" || payload.state === "parked") {
        quickShareTimerRef.current = window.setTimeout(() => {
          setQuickShare(null);
        }, payload.state === "parked" ? 1700 : 2600);
      } else if (payload.state === "error") {
        quickShareTimerRef.current = window.setTimeout(() => {
          setQuickShare(null);
        }, 5500);
      }
    });
    register<void>("cursor-left-pill", () => {
      if (leaveTimerRef.current) {
        window.clearTimeout(leaveTimerRef.current);
        leaveTimerRef.current = null;
      }
      setHovered(false);
    });
    register<string>("position-changed", (p) => {
      const next: PillPosition =
        p === "left" || p === "right" ? p : "center";
      applyPosition(next, false, false);
    });
    register<string | null>("pill-drag-preview", (val) => {
      if (val === "left" || val === "center" || val === "right") {
        setDragPreviewZone(val);
      } else {
        setDragPreviewZone(null);
      }
    });
    register<void>("open-settings", () => {
      setClipboardOpen(false);
      setTimerOpen(false);
      setShelfOpen(false);
      setPortsOpen(false);
      setMtaOpen(false);
      setSettingsOpen(true);
    });
    register<void>("open-clipboard", () => {
      setSettingsOpen(false);
      setTimerOpen(false);
      setShelfOpen(false);
      setPortsOpen(false);
      setMtaOpen(false);
      setClipboardOpen(true);
    });
    register<void>("toggle-clipboard", () => {
      setSettingsOpen(false);
      setTimerOpen(false);
      setShelfOpen(false);
      setPortsOpen(false);
      setMtaOpen(false);
      setClipboardOpen((prev) => !prev);
    });
    register<void>("open-timer", () => {
      setSettingsOpen(false);
      setClipboardOpen(false);
      setShelfOpen(false);
      setPortsOpen(false);
      setMtaOpen(false);
      setTimerOpen(true);
    });
    register<void>("open-shelf", () => {
      setSettingsOpen(false);
      setClipboardOpen(false);
      setTimerOpen(false);
      setPortsOpen(false);
      setMtaOpen(false);
      setShelfOpen(true);
      invoke<ShelfItem[]>("get_shelf_items")
        .then((items) => setShelfItems(items))
        .catch(() => {});
    });
    register<void>("open-mta", () => {
      setSettingsOpen(false);
      setClipboardOpen(false);
      setTimerOpen(false);
      setShelfOpen(false);
      setPortsOpen(false);
      setMtaTargetShelfId(null);
      setMtaOpen(true);
    });
    register<void>("open-ports", () => {
      setSettingsOpen(false);
      setClipboardOpen(false);
      setTimerOpen(false);
      setShelfOpen(false);
      setMtaOpen(false);
      setPortsOpen(true);
      invoke<DevPortEntry[]>("get_dev_ports")
        .then((p) => setDevPorts(p))
        .catch(() => {});
    });
    register<ClipboardEntry[]>("clipboard-history", (items) => {
      setClipboardItems(items);
    });
    register<ShelfItem[]>("shelf-items", (items) => {
      setShelfItems(items);
    });
    register<DevPortEntry[]>("dev-ports", (ports) => {
      setDevPorts(ports);
    });
    register<MtaDevice[]>("mta-devices", (devs) => {
      setMtaDevices(devs);
    });
    register<MtaTransferState>("mta-transfer-state", (st) => {
      setMtaTransfer(st);
    });
    register<MtaDropFilesPayload>("mta-drop-files", (payload) => {
      setQuickShare(null);
      setSettingsOpen(false);
      setClipboardOpen(false);
      setTimerOpen(false);
      setShelfOpen(false);
      setPortsOpen(false);
      setMtaTargetShelfId(null);
      setMtaDroppedFiles(payload);
      setMtaOpen(true);
    });
    register<VolumeState>("volume-changed", showVolumeOsd);
    register<PrivacyStatus>("privacy-status", (p) => setPrivacy(p));
    register<boolean>("autohide-changed", (enabled) => {
      applyAutoHide(enabled, false);
    });

    return () => {
      disposed = true;
      for (const fn of unlisteners) fn();
      if (announceTimerRef.current) window.clearTimeout(announceTimerRef.current);
      if (leaveTimerRef.current) window.clearTimeout(leaveTimerRef.current);
      if (notifTimerRef.current) window.clearTimeout(notifTimerRef.current);
      if (quickShareTimerRef.current) window.clearTimeout(quickShareTimerRef.current);
      if (volumeTimerRef.current) window.clearTimeout(volumeTimerRef.current);
    };
  }, [
    triggerAnnouncement,
    applyTheme,
    applyPosition,
    applyAutoHide,
    enqueueNotification,
    showVolumeOsd,
  ]);

  // Live 1-second precision clock tick for animated seconds
  useEffect(() => {
    let intervalId: number | undefined;
    const msToNextSecond = 1000 - (Date.now() % 1000);
    const timeoutId = window.setTimeout(() => {
      setNow(new Date());
      intervalId = window.setInterval(() => setNow(new Date()), 1000);
    }, msToNextSecond);
    return () => {
      window.clearTimeout(timeoutId);
      if (intervalId) window.clearInterval(intervalId);
    };
  }, []);

  // Client-side timeline interpolation
  useEffect(() => {
    const computeElapsed = () => {
      if (!media.hasSession) return 0;
      if (!media.isPlaying) return media.positionSecs;
      const delta = Math.max(0, (Date.now() - media.updatedAtMs) / 1000);
      const interpolated = media.positionSecs + delta;
      return media.durationSecs > 0
        ? Math.min(interpolated, media.durationSecs)
        : interpolated;
    };

    setElapsedSecs(computeElapsed());
    if (!media.isPlaying || !media.hasSession) return;

    const id = window.setInterval(() => {
      setElapsedSecs(computeElapsed());
    }, 250);
    return () => window.clearInterval(id);
  }, [media]);

  // Priority order: Drop Zone > MTA > Shelf > Dev Ports > Clipboard > Timer > Settings > Volume OSD > Notification > Media > Idle
  const mode: IslandMode = useMemo(() => {
    if (quickShare) return "quickshare";
    if (mtaOpen) return "mta";
    if (shelfOpen) return "shelf";
    if (portsOpen) return "ports";
    if (clipboardOpen) return "clipboard";
    if (timerOpen) return "timer";
    if (settingsOpen) return "settings";
    if (volumeOsd) return "volume";
    if (activeNotif) return "notification";
    if (!media.hasSession) {
      return hovered ? "idle-hover" : "idle";
    }
    if (hovered) return "expanded";
    if (announcing) return "announce";
    return "compact";
  }, [
    quickShare,
    mtaOpen,
    shelfOpen,
    portsOpen,
    clipboardOpen,
    timerOpen,
    settingsOpen,
    volumeOsd,
    activeNotif,
    media.hasSession,
    hovered,
    announcing,
  ]);

  const baseDims = DIMENSIONS[mode];
  const hasPrivacyDot = privacy.micActive || privacy.camActive;
  const hasRunningMiniTimer = timerRunning && timerRemainingSecs > 0;
  const activeFontStack = UI_FONT_STACKS[uiFont];
  const miniClockW =
    (MINI_CLOCK_WIDTH[clockStyle] ?? 78) + (locale === "en" ? 18 : 0);

  let computedBaseWidth = baseDims.width;
  if (mode === "compact") {
    const titleW = measureTextWidth(media.title, activeFontStack, 12, 600);
    // padL(8) + art(24) + gap(8) + gap(8) + viz(26) + gap(9) + div(1) + gap(9) + clock + padR(12) + buf(6)
    const chromeW = 111 + miniClockW;
    computedBaseWidth = Math.max(198, Math.min(356, chromeW + titleW));
  } else if (mode === "announce") {
    const titleW = measureTextWidth(media.title, activeFontStack, 12.5, 650);
    const artistW = measureTextWidth(media.artist, activeFontStack, 11, 400);
    const metaW = Math.max(titleW, artistW);
    // padL(9) + art(32) + gap(10) + gap(10) + viz(31) + gap(10) + div(1) + gap(10) + clock + padR(14) + buf(8)
    const chromeW = 135 + miniClockW;
    computedBaseWidth = Math.max(248, Math.min(414, chromeW + metaW));
  }

  let extraWidth = 0;
  if (locale === "en" && (mode === "idle" || mode === "idle-hover")) {
    extraWidth += 18;
  }
  if (mode === "idle" && hasRunningMiniTimer) {
    extraWidth += 76;
  }
  if (mode === "compact" && hasRunningMiniTimer) {
    extraWidth += 66;
  }
  if ((mode === "idle" || mode === "compact") && hasPrivacyDot) {
    extraWidth += privacy.micActive && privacy.camActive ? 22 : 14;
  }
  const finalWidth = Math.min(444, computedBaseWidth + extraWidth);
  const dims =
    finalWidth !== baseDims.width
      ? { ...baseDims, width: finalWidth }
      : baseDims;
  const hidden = fullscreenHidden || userHidden;
  const t = TRANSLATIONS[locale];

  // Keep Rust click-through hitbox synced with current pill geometry
  const syncHitBox = useCallback(() => {
    const el = pillRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    invoke("update_hit_box", {
      x: rect.left,
      y: rect.top,
      width: rect.width,
      height: rect.height,
    }).catch(() => {});
  }, []);

  useEffect(() => {
    const targetX =
      position === "left"
        ? 8
        : position === "right"
          ? window.innerWidth - dims.width - 8
          : (window.innerWidth - dims.width) / 2;

    invoke("update_hit_box", {
      x: Math.max(0, targetX),
      y: 8,
      width: dims.width,
      height: dims.height,
    }).catch(() => {});

    const el = pillRef.current;
    if (!el) return;
    if (theme === "glass") {
      followGlass(el);
    }
    const ro = new ResizeObserver(() => {
      syncHitBox();
      if (theme === "glass") {
        el.dispatchEvent(new Event("glass-measure"));
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, [dims.width, dims.height, dims.radius, position, theme, mode, syncHitBox]);

  const handleMouseEnter = () => {
    if (leaveTimerRef.current) {
      window.clearTimeout(leaveTimerRef.current);
      leaveTimerRef.current = null;
    }
    setHovered(true);
  };

  const handleMouseLeave = () => {
    if (leaveTimerRef.current) window.clearTimeout(leaveTimerRef.current);
    leaveTimerRef.current = window.setTimeout(() => {
      setHovered(false);
    }, 240);
  };

  const handleProgressClick = (e: React.MouseEvent<HTMLDivElement>) => {
    e.stopPropagation();
    if (media.durationSecs <= 0) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const targetSecs = ratio * media.durationSecs;
    setElapsedSecs(targetSecs);
    invoke("media_seek", { positionSecs: targetSecs }).catch(() => {});
  };

  const handleVolumeTrackClick = (e: React.MouseEvent<HTMLDivElement>) => {
    e.stopPropagation();
    const rect = e.currentTarget.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    invoke<VolumeState | null>("set_system_volume", { level: ratio })
      .then((st) => {
        if (st) showVolumeOsd(st);
      })
      .catch(() => {});
  };

  const renderPrivacyDots = () => {
    if (!privacy.micActive && !privacy.camActive) return null;
    return (
      <span className="privacy-dots">
        {privacy.micActive && (
          <span
            className="privacy-dot dot-mic"
            title={t.privacy.micActive(privacy.micApp || "App")}
          />
        )}
        {privacy.camActive && (
          <span
            className="privacy-dot dot-cam"
            title={t.privacy.camActive(privacy.camApp || "App")}
          />
        )}
      </span>
    );
  };

  const [r, g, b] = media.accentColor;
  const [r2, g2, b2] = media.accentSecondary;
  const accentPalette = CLOCK_PALETTES[clockColor] ?? CLOCK_PALETTES.ice;
  const [ar, ag, ab] = accentPalette.rgb;
  const [ar2, ag2, ab2] = accentPalette.rgbSecondary;
  const progressPct =
    media.durationSecs > 0
      ? Math.max(0, Math.min(100, (elapsedSecs / media.durationSecs) * 100))
      : 0;

  return (
    <div className={`island-stage align-${position}`}>
      {/* Live Windows desktop / wallpaper texture for WebGL2 Liquid Glass refraction (0px visible on screen, 100% readable by dom-snapshot) */}
      <canvas
        ref={backdropCanvasRef}
        id="desktop-backdrop"
        className="desktop-backdrop-canvas"
        width={460}
        height={472}
        aria-hidden="true"
      />
      <motion.div
        ref={pillRef}
        data-glass-host={theme === "glass" ? "" : undefined}
        className={`pill-shell theme-${theme} mode-${mode} ${dragPreviewZone ? "is-dragging" : ""}`}
        onPointerDown={handlePillPointerDown}
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
        onClick={() => {
          if (mode === "notification" && activeNotif) {
            const clicked = activeNotif;
            dismissNotification();
            if (clicked.appId === "timer") {
              setTimerOpen(true);
            } else {
              invoke("open_notification_app", {
                appId: clicked.appId,
                appName: clicked.appName,
              }).catch(() => {});
            }
          }
        }}
        initial={{
          y: -44,
          opacity: 0,
          width: DIMENSIONS.idle.width,
          height: DIMENSIONS.idle.height,
        }}
        animate={{
          y: hidden ? -76 : 0,
          opacity: hidden ? 0 : 1,
          scale: mode === "notification" ? 1.055 : 1,
          width: dims.width,
          height: dims.height,
          borderRadius: dims.radius,
        }}
        transition={{
          ...SPRING_CONFIG,
          scale: {
            type: "spring",
            stiffness: 240,
            damping: 24,
            mass: 0.9,
          },
          width:
            mode === "notification"
              ? { type: "spring", stiffness: 260, damping: 26, mass: 0.9 }
              : SPRING_CONFIG,
          height:
            mode === "notification"
              ? { type: "spring", stiffness: 260, damping: 26, mass: 0.9 }
              : SPRING_CONFIG,
        }}
        style={
          {
            "--accent-rgb": `${r}, ${g}, ${b}`,
            "--accent2-rgb": `${r2}, ${g2}, ${b2}`,
            ...(theme === "glass"
              ? {
                  backgroundColor: liquidGlass.tintColor,
                  backgroundImage: "none",
                }
              : {}),
          } as React.CSSProperties
        }
      >
        {/* bilalgursen/liquid-glass real WebGL2 refracting glass layer (MUST be first child of data-glass-host) */}
        {theme === "glass" && (
          <GlassLayer
            material={liquidGlass.material}
            tint={liquidGlass.tint}
            blur={liquidGlass.blur}
            backdrop=".island-stage"
            restHeight={liquidGlass.edgeScale}
            swell={liquidGlass.swell}
            pull={false}
            optics={glassOptics}
          />
        )}

        <div className="pill-clip-inner">
          {/* Clean neutral light sweep on track change or notification */}
          <AnimatePresence>
            {shimmerKey > 0 && (
              <motion.div
                key={shimmerKey}
                className="pill-shimmer"
                initial={{ x: "-120%", opacity: 0.9 }}
                animate={{ x: "230%", opacity: 0 }}
                transition={{ duration: 0.95, ease: [0.22, 1, 0.36, 1] }}
              />
            )}
          </AnimatePresence>

          {/* Content layer */}
          <div className="island-content">
          {dragPreviewZone ? (
            <div className="view-drag-snap">
              <MoveHorizontal size={14} />
              <span>
                {t.misc.snapTo} <strong>{t.misc.zoneLabel(dragPreviewZone)}</strong>
              </span>
            </div>
          ) : (
            <>
              {/* 1. QUAD DROP ZONE (QUICK SHARE | MI/OPPO MTA | NEARBY PC | FILE SHELF) */}
              {mode === "quickshare" && quickShare && (
                quickShare.state === "enter" ? (
                  <motion.div
                    key="drop-dual"
                    className="view-dual-drop is-quad"
                    initial={{ opacity: 0, scale: 0.96 }}
                    animate={{ opacity: 1, scale: 1 }}
                    transition={{ duration: 0.16 }}
                  >
                    <div
                      className={`drop-half ${quickShare.target === "quickshare" || !quickShare.target ? "is-active" : ""}`}
                    >
                      <UploadCloud size={14} />
                      <div className="drop-half-text">
                        <span className="drop-half-title">
                          {t.quickshare.zoneQuickShareTitle}
                        </span>
                        <span className="drop-half-sub">
                          {t.quickshare.zoneQuickShareSub}
                        </span>
                      </div>
                    </div>

                    <div
                      className={`drop-half ${quickShare.target === "mta" ? "is-active" : ""}`}
                    >
                      <Radio size={14} />
                      <div className="drop-half-text">
                        <span className="drop-half-title">
                          {t.quickshare.zoneMtaTitle}
                        </span>
                        <span className="drop-half-sub">
                          {t.quickshare.zoneMtaSub}
                        </span>
                      </div>
                    </div>

                    <div
                      className={`drop-half ${quickShare.target === "nearby" ? "is-active" : ""}`}
                    >
                      <Laptop size={14} />
                      <div className="drop-half-text">
                        <span className="drop-half-title">
                          {t.quickshare.zoneNearbyTitle}
                        </span>
                        <span className="drop-half-sub">
                          {t.quickshare.zoneNearbySub}
                        </span>
                      </div>
                    </div>

                    <div
                      className={`drop-half ${quickShare.target === "shelf" ? "is-active" : ""}`}
                    >
                      <Archive size={15} />
                      <div className="drop-half-text">
                        <span className="drop-half-title">
                          {t.quickshare.zoneShelfTitle}
                        </span>
                        <span className="drop-half-sub">
                          {t.quickshare.zoneShelfSub}
                        </span>
                      </div>
                    </div>
                  </motion.div>
                ) : (
                  <motion.div
                    key={`qs-${quickShare.state}`}
                    className={`view-quickshare qs-${quickShare.state}`}
                    initial={{ opacity: 0, scale: 0.94 }}
                    animate={{ opacity: 1, scale: 1 }}
                    transition={{ duration: 0.18 }}
                  >
                    <div className="qs-icon-badge">
                      {quickShare.state === "sent" || quickShare.state === "parked" ? (
                        <CheckCircle2 size={20} color="#34d399" />
                      ) : quickShare.target === "nearby" ? (
                        <Laptop size={19} color="#60a5fa" />
                      ) : (
                        <Share2 size={19} color="#60a5fa" />
                      )}
                    </div>

                    <div className="qs-body">
                      <div className="qs-title">
                        {quickShare.state === "sending" &&
                          (quickShare.target === "nearby"
                            ? t.quickshare.nearbyOpening
                            : t.quickshare.opening)}
                        {quickShare.state === "sent" &&
                          (quickShare.message || t.quickshare.sentFallback)}
                        {quickShare.state === "parked" &&
                          t.quickshare.parkedTitle(quickShare.count)}
                        {quickShare.state === "error" && t.quickshare.notReady}
                      </div>

                      <div className="qs-sub">
                        {quickShare.state === "sending" &&
                          (quickShare.names[0] || t.quickshare.preparing)}
                        {quickShare.state === "sent" &&
                          (quickShare.target === "nearby"
                            ? t.quickshare.nearbySelectPc
                            : t.quickshare.selectPhone)}
                        {quickShare.state === "parked" && t.quickshare.parkedSub}
                        {quickShare.state === "error" &&
                          (quickShare.message || t.quickshare.installHint)}
                      </div>
                    </div>

                    {quickShare.state === "error" && !quickShare.installed && (
                      <button
                        type="button"
                        className="qs-install-btn"
                        onClick={(e) => {
                          e.stopPropagation();
                          invoke("open_quick_share_download").catch(() => {});
                        }}
                        title={t.quickshare.downloadTitle}
                      >
                        <Download size={13} />
                        <span>{t.quickshare.download}</span>
                      </button>
                    )}
                  </motion.div>
                )
              )}

              {/* 1.5 FILE SHELF PANEL */}
              {mode === "shelf" && (
                <motion.div
                  key="shelf"
                  style={{ width: "100%", height: "100%" }}
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.18 }}
                >
                  <ShelfPanel
                    locale={locale}
                    items={shelfItems}
                    onCopyFile={async (id) => {
                      await invoke("shelf_copy_file", { id }).catch(() => {});
                    }}
                    onCopyAll={async () => {
                      await invoke("shelf_copy_all").catch(() => {});
                    }}
                    onStartDrag={(id) => {
                      invoke("shelf_start_drag", { id }).catch(() => {});
                    }}
                    onOpenFile={(id) => {
                      invoke("shelf_open_file", { id }).catch(() => {});
                    }}
                    onSendQuickShare={(id) => {
                      invoke("shelf_send_quickshare", { id }).catch(() => {});
                    }}
                    onSendAllQuickShare={() => {
                      invoke("shelf_send_all_quickshare").catch(() => {});
                    }}
                    onShareNearby={(id) => {
                      invoke("shelf_share_nearby", { id }).catch(() => {});
                    }}
                    onShareAllNearby={() => {
                      invoke("shelf_share_all_nearby").catch(() => {});
                    }}
                    onShareMta={(id) => {
                      setShelfOpen(false);
                      setMtaDroppedFiles(null);
                      setMtaTargetShelfId(id);
                      setMtaOpen(true);
                    }}
                    onShareAllMta={() => {
                      setShelfOpen(false);
                      setMtaDroppedFiles(null);
                      setMtaTargetShelfId(null);
                      setMtaOpen(true);
                    }}
                    onRevealFile={(id) => {
                      invoke("shelf_reveal_file", { id }).catch(() => {});
                    }}
                    onRemove={(id) => {
                      invoke("shelf_remove_item", { id }).catch(() => {});
                    }}
                    onClear={() => {
                      invoke("shelf_clear").catch(() => {});
                    }}
                    onClose={() => {
                      setShelfOpen(false);
                      setHovered(false);
                    }}
                  />
                </motion.div>
              )}

              {/* 1.6 MTA CHINESE ROM SHARE PANEL (Xiaomi / OPPO / vivo / OnePlus / Realme) */}
              {mode === "mta" && (
                <motion.div
                  key="mta"
                  style={{ width: "100%", height: "100%" }}
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.18 }}
                >
                  <MtaSharePanel
                    locale={locale}
                    devices={mtaDevices}
                    transfer={mtaTransfer}
                    capabilities={mtaCaps}
                    shelfItems={shelfItems}
                    targetShelfId={mtaTargetShelfId}
                    droppedFiles={mtaDroppedFiles}
                    onClearDropped={() => setMtaDroppedFiles(null)}
                    onStartScan={handleMtaStartScan}
                    onRestartScan={handleMtaRestartScan}
                    onStopScan={handleMtaStopScan}
                    onSendToDevice={(bleAddress) => {
                      if (mtaDroppedFiles && mtaDroppedFiles.paths.length > 0) {
                        invoke("mta_send_paths", {
                          bleAddress,
                          paths: mtaDroppedFiles.paths,
                        }).catch(() => {});
                      } else {
                        invoke("mta_send_shelf", {
                          bleAddress,
                          shelfId: mtaTargetShelfId,
                        }).catch(() => {});
                      }
                    }}
                    onCancelTransfer={handleMtaCancelTransfer}
                    onDismissTransfer={handleMtaDismissTransfer}
                    onOpenShelf={() => {
                      setMtaOpen(false);
                      setShelfOpen(true);
                    }}
                    onClose={() => {
                      setMtaOpen(false);
                      setMtaTargetShelfId(null);
                      setMtaDroppedFiles(null);
                      setHovered(false);
                    }}
                  />
                </motion.div>
              )}

              {/* 1.8 DEV PORTS PANEL */}
              {mode === "ports" && (
                <motion.div
                  key="ports"
                  style={{ width: "100%", height: "100%" }}
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.18 }}
                >
                  <DevPortsPanel
                    locale={locale}
                    ports={devPorts}
                    onOpenPort={(port) => {
                      invoke("open_dev_port", { port }).catch(() => {});
                    }}
                    onKillPort={async (pid) => {
                      await invoke("kill_dev_port", { pid }).catch(() => {});
                    }}
                    onRefresh={() => {
                      invoke<DevPortEntry[]>("get_dev_ports")
                        .then((p) => setDevPorts(p))
                        .catch(() => {});
                    }}
                    onClose={() => {
                      setPortsOpen(false);
                      setHovered(false);
                    }}
                  />
                </motion.div>
              )}

              {/* 2. CLIPBOARD HISTORY PANEL VIEW */}
              {mode === "clipboard" && (
                <motion.div
                  key="clipboard"
                  style={{ width: "100%", height: "100%" }}
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.18 }}
                >
                  <ClipboardPanel
                    locale={locale}
                    items={clipboardItems}
                    onCopy={async (id, text) => {
                      const ok = await invoke<boolean>("clipboard_copy_item", {
                        id,
                      }).catch(() => false);
                      if (!ok && navigator.clipboard?.writeText) {
                        await navigator.clipboard.writeText(text).catch(() => {});
                      }
                    }}
                    onDelete={(id) => {
                      invoke("clipboard_delete_item", { id }).catch(() => {});
                    }}
                    onClear={() => {
                      invoke("clipboard_clear_history").catch(() => {});
                    }}
                    onClose={() => {
                      setClipboardOpen(false);
                      setHovered(false);
                    }}
                  />
                </motion.div>
              )}

              {/* 2.5 TIMER / POMODORO PANEL VIEW */}
              {mode === "timer" && (
                <motion.div
                  key="timer"
                  style={{ width: "100%", height: "100%" }}
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.18 }}
                >
                  <PomodoroPanel
                    locale={locale}
                    clockColor={clockColor}
                    clockStyle={clockStyle}
                    remainingSecs={timerRemainingSecs}
                    totalSecs={timerTotalSecs}
                    running={timerRunning}
                    onSelectPreset={(mins) => {
                      setTimerRunning(false);
                      setTimerTotalSecs(mins * 60);
                      setTimerRemainingSecs(mins * 60);
                    }}
                    onAdjustMinutes={(delta) => {
                      if (timerRunning) return;
                      const next = Math.max(
                        60,
                        Math.min(99 * 60, timerRemainingSecs + delta * 60)
                      );
                      setTimerTotalSecs(next);
                      setTimerRemainingSecs(next);
                    }}
                    onToggleRun={() => {
                      if (timerRemainingSecs <= 0) {
                        timerRemainingRef.current = timerTotalSecs;
                        setTimerRemainingSecs(timerTotalSecs);
                      }
                      setTimerRunning((prev) => !prev);
                    }}
                    onReset={() => {
                      setTimerRunning(false);
                      setTimerRemainingSecs(timerTotalSecs);
                    }}
                    onClose={() => {
                      setTimerOpen(false);
                      setHovered(false);
                    }}
                  />
                </motion.div>
              )}

              {/* 2.8 VOLUME OSD VIEW */}
              {mode === "volume" && volumeOsd && (
                <motion.div
                  key="volume"
                  className="view-volume"
                  initial={{ opacity: 0, scale: 0.95 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.14 }}
                  onClick={(e) => e.stopPropagation()}
                >
                  <button
                    type="button"
                    className="cb-icon-btn"
                    onClick={() => {
                      invoke<VolumeState | null>("toggle_system_mute")
                        .then((st) => {
                          if (st) showVolumeOsd(st);
                        })
                        .catch(() => {});
                    }}
                    title={t.volume.toggleMute}
                  >
                    {volumeOsd.muted || volumeOsd.level <= 0.005 ? (
                      <VolumeX size={15} color="#f87171" />
                    ) : volumeOsd.level < 0.5 ? (
                      <Volume1 size={15} />
                    ) : (
                      <Volume2 size={15} />
                    )}
                  </button>

                  <div
                    className="volume-track"
                    onClick={handleVolumeTrackClick}
                    role="slider"
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-valuenow={Math.round(volumeOsd.level * 100)}
                    tabIndex={0}
                  >
                    <div
                      className={`volume-fill ${volumeOsd.muted ? "is-muted" : ""}`}
                      style={{
                        width: `${volumeOsd.muted ? 0 : Math.round(volumeOsd.level * 100)}%`,
                      }}
                    />
                  </div>

                  <span className="volume-pct">
                    {volumeOsd.muted
                      ? t.volume.muted
                      : `${Math.round(volumeOsd.level * 100)}%`}
                  </span>
                </motion.div>
              )}

              {/* 3. SETTINGS PANEL VIEW */}
              {mode === "settings" && (
                <motion.div
                  key="settings"
                  style={{ width: "100%", height: "100%" }}
                  initial={{ opacity: 0, scale: 0.96 }}
                  animate={{ opacity: 1, scale: 1 }}
                  exit={{ opacity: 0, scale: 0.96 }}
                  transition={{ duration: 0.18 }}
                >
                  <SettingsPanel
                    locale={locale}
                    platform={mtaCaps.platform}
                    theme={theme}
                    clockStyle={clockStyle}
                    uiFont={uiFont}
                    clockColor={clockColor}
                    position={position}
                    notifDurationSecs={notifDurationSecs}
                    suppressWindowsBanners={suppressWindowsBanners}
                    autoHideFullscreen={autoHideFullscreen}
                    autostart={autostart}
                    liquidGlass={liquidGlass}
                    onLocaleChange={applyLocale}
                    onThemeChange={(t) => applyTheme(t, true)}
                    onClockStyleChange={applyClockStyle}
                    onUiFontChange={applyUiFont}
                    onClockColorChange={applyClockColor}
                    onPositionChange={(p) => applyPosition(p, true, true)}
                    onNotifDurationChange={applyNotifDuration}
                    onSuppressWindowsBannersChange={applySuppressBanners}
                    onAutoHideChange={(v) => applyAutoHide(v, true)}
                    onAutostartChange={applyAutostart}
                    onLiquidGlassChange={updateLiquidGlass}
                    onLiquidGlassReset={resetLiquidGlass}
                    onTestNotification={() => {
                      setSettingsOpen(false);
                      setHovered(false);
                      invoke("trigger_test_notification").catch(() => {});
                    }}
                    onClose={() => setSettingsOpen(false)}
                  />
                </motion.div>
              )}

              {/* 4. WINDOWS APP NOTIFICATION VIEW (FLUID ZOOM) */}
              {mode === "notification" && activeNotif && (
                <motion.div
                  key={`notif-${activeNotif.seq}`}
                  className="view-notification"
                  initial={{ opacity: 0, scale: 0.94 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{
                    duration: 0.28,
                    ease: [0.22, 1, 0.36, 1],
                  }}
                >
                  {activeNotif.contactImageDataUrl ? (
                    <div className="notif-avatar notif-avatar-native">
                      <img
                        src={activeNotif.contactImageDataUrl}
                        alt={activeNotif.appName}
                        className="notif-avatar-img"
                      />
                      <span className="notif-corner-badge">
                        {activeNotif.appIconDataUrl ? (
                          <img
                            src={activeNotif.appIconDataUrl}
                            alt=""
                            className="notif-corner-img"
                          />
                        ) : (
                          <AppIcon
                            appKey={activeNotif.appKey}
                            appName={activeNotif.appName}
                            size={10}
                          />
                        )}
                      </span>
                    </div>
                  ) : activeNotif.appIconDataUrl ? (
                    <div className="notif-avatar notif-avatar-native">
                      <img
                        src={activeNotif.appIconDataUrl}
                        alt={activeNotif.appName}
                        className="notif-app-icon-img"
                      />
                    </div>
                  ) : (
                    <div
                      className="notif-avatar"
                      style={{
                        background: `rgba(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]}, 0.2)`,
                        borderColor: `rgba(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]}, 0.45)`,
                        color: `rgb(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]})`,
                      }}
                    >
                      <AppIcon
                        appKey={activeNotif.appKey}
                        appName={activeNotif.appName}
                        size={19}
                      />
                    </div>
                  )}

                  <div className="notif-content">
                    <div className="notif-top-row">
                      <span className="notif-app">{activeNotif.appName}</span>
                      <span className="notif-sep">·</span>
                      <span className="notif-now">{t.misc.now}</span>
                    </div>
                    <div className="notif-title">{activeNotif.title}</div>
                    {activeNotif.body && (
                      <div className="notif-body">{activeNotif.body}</div>
                    )}
                  </div>

                  <motion.div
                    key={`notif-bar-${activeNotif.seq}-${notifDurationSecs}`}
                    className="notif-countdown"
                    initial={{ scaleX: 1 }}
                    animate={{ scaleX: 0 }}
                    transition={{
                      duration: notifDurationSecs,
                      ease: "linear",
                    }}
                  />
                </motion.div>
              )}

              {/* 5. IDLE PIXEL CLOCK PILL (HH:MM:SS + DATE + OPTIONAL TIMER & PRIVACY DOTS) */}
              {mode === "idle" && (
                <motion.div
                  key="idle"
                  className="view-idle"
                  initial={{ opacity: 0, scale: 0.95 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.16 }}
                >
                  <PixelClock
                    date={now}
                    locale={locale}
                    colorPreset={clockColor}
                    clockStyle={clockStyle}
                  />
                  {hasRunningMiniTimer && (
                    <>
                      <span className="pixel-divider" aria-hidden="true" />
                      <span className="mini-timer-chip">
                        <PixelCountdown
                          seconds={timerRemainingSecs}
                          colorPreset={clockColor}
                          clockStyle={clockStyle}
                          running={timerRunning}
                          size="mini"
                        />
                      </span>
                    </>
                  )}
                  {renderPrivacyDots()}
                </motion.div>
              )}

              {/* 6. IDLE HOVER (PIXEL CLOCK + TIMER, CLIPBOARD & SETTINGS BUTTONS) */}
              {mode === "idle-hover" && (
                <motion.div
                  key="idle-hover"
                  className="view-idle-hover"
                  initial={{ opacity: 0, y: 3 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{ duration: 0.16 }}
                >
                  <PixelClock
                    date={now}
                    locale={locale}
                    colorPreset={clockColor}
                    clockStyle={clockStyle}
                    stacked
                  />

                  <div className="idle-hover-actions">
                    <button
                      type="button"
                      className="pill-action-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        setSettingsOpen(false);
                        setClipboardOpen(false);
                        setTimerOpen(false);
                        setPortsOpen(false);
                        setShelfOpen(false);
                        setMtaTargetShelfId(null);
                        setMtaOpen(true);
                      }}
                      title={t.mta.openTitle}
                    >
                      <Radio size={13} />
                    </button>

                    <button
                      type="button"
                      className="pill-action-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        setSettingsOpen(false);
                        setClipboardOpen(false);
                        setTimerOpen(false);
                        setPortsOpen(false);
                        setMtaOpen(false);
                        setShelfOpen(true);
                        invoke<ShelfItem[]>("get_shelf_items")
                          .then((items) => setShelfItems(items))
                          .catch(() => {});
                      }}
                      title={t.shelf.openTitle}
                    >
                      <Archive size={13} />
                      {shelfItems.length > 0 && (
                        <span className="action-badge">{shelfItems.length}</span>
                      )}
                    </button>

                    <button
                      type="button"
                      className="pill-action-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        setSettingsOpen(false);
                        setClipboardOpen(false);
                        setTimerOpen(false);
                        setShelfOpen(false);
                        setMtaOpen(false);
                        setPortsOpen(true);
                        invoke<DevPortEntry[]>("get_dev_ports")
                          .then((p) => setDevPorts(p))
                          .catch(() => {});
                      }}
                      title={t.ports.openTitle}
                    >
                      <Terminal size={13} />
                      {devPorts.length > 0 && (
                        <span className="action-badge badge-live">{devPorts.length}</span>
                      )}
                    </button>

                    <button
                      type="button"
                      className={`pill-action-btn ${timerRunning ? "is-timer-active" : ""}`}
                      onClick={(e) => {
                        e.stopPropagation();
                        setSettingsOpen(false);
                        setClipboardOpen(false);
                        setShelfOpen(false);
                        setPortsOpen(false);
                        setMtaOpen(false);
                        setTimerOpen(true);
                      }}
                      title={t.timer.openTitle}
                    >
                      <Timer size={13} />
                    </button>

                    <button
                      type="button"
                      className="pill-action-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        setSettingsOpen(false);
                        setTimerOpen(false);
                        setShelfOpen(false);
                        setPortsOpen(false);
                        setMtaOpen(false);
                        setClipboardOpen(true);
                      }}
                      title={`${t.clipboard.openTitle} (Alt+V)`}
                    >
                      <ClipboardList size={13} />
                      {clipboardItems.length > 0 && (
                        <span className="action-badge">{clipboardItems.length}</span>
                      )}
                    </button>

                    <button
                      type="button"
                      className="settings-trigger-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        setClipboardOpen(false);
                        setTimerOpen(false);
                        setShelfOpen(false);
                        setPortsOpen(false);
                        setMtaOpen(false);
                        setSettingsOpen(true);
                      }}
                      title={t.misc.openSettings}
                    >
                      <Settings size={13} />
                    </button>
                  </div>
                </motion.div>
              )}

              {/* 7. COMPACT SPOTIFY + SIDE-BY-SIDE MINI PIXEL CLOCK + PRIVACY DOTS */}
              {mode === "compact" && (
                <motion.div
                  key="compact"
                  className="view-compact"
                  initial={{ opacity: 0, scale: 0.94 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.16 }}
                >
                  <div className="compact-media-side">
                    <div className="compact-art-wrap">
                      {media.artworkDataUrl ? (
                        <motion.img
                          key={media.trackId}
                          src={media.artworkDataUrl}
                          alt={media.title}
                          className="compact-art"
                          initial={{ scale: 0.78, opacity: 0 }}
                          animate={{
                            scale: media.isPlaying ? 1 : 0.9,
                            opacity: media.isPlaying ? 1 : 0.72,
                          }}
                          transition={{ duration: 0.25 }}
                        />
                      ) : (
                        <div className="compact-art-fallback">
                          <Music2 size={13} />
                        </div>
                      )}
                      {media.isSpotify && <span className="compact-spotify-dot" />}
                    </div>

                    <span className="compact-title">{media.title}</span>

                    <AudioVisualizer
                      levels={levels}
                      isPlaying={media.isPlaying}
                      color={accentPalette.rgb}
                      secondaryColor={accentPalette.rgbSecondary}
                      size="sm"
                    />
                  </div>

                  <span className="compact-clock-divider" aria-hidden="true" />

                  <PixelClock
                    date={now}
                    locale={locale}
                    colorPreset={clockColor}
                    clockStyle={clockStyle}
                    mini
                  />
                  {hasRunningMiniTimer && (
                    <>
                      <span className="compact-clock-divider" aria-hidden="true" />
                      <span className="mini-timer-chip">
                        <PixelCountdown
                          seconds={timerRemainingSecs}
                          colorPreset={clockColor}
                          clockStyle={clockStyle}
                          running={timerRunning}
                          size="mini"
                        />
                      </span>
                    </>
                  )}
                  {renderPrivacyDots()}
                </motion.div>
              )}

              {/* 8. TRACK CHANGE ANNOUNCE + SIDE-BY-SIDE MINI PIXEL CLOCK */}
              {mode === "announce" && (
                <motion.div
                  key="announce"
                  className="view-announce"
                  initial={{ opacity: 0, scale: 0.94 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.2 }}
                >
                  <div className="announce-media-side">
                    <div className="announce-art-wrap">
                      {media.artworkDataUrl ? (
                        <motion.img
                          key={media.trackId}
                          src={media.artworkDataUrl}
                          alt={media.title}
                          className="announce-art"
                          initial={{ scale: 0.7, opacity: 0 }}
                          animate={{ scale: 1, opacity: 1 }}
                          transition={{ type: "spring", stiffness: 420, damping: 24 }}
                        />
                      ) : (
                        <div className="announce-art-fallback">
                          <Disc3 size={17} />
                        </div>
                      )}
                      {media.isSpotify && <span className="compact-spotify-dot" />}
                    </div>

                    <div className="announce-meta">
                      <div className="announce-title">{media.title}</div>
                      {media.artist && (
                        <div className="announce-artist">{media.artist}</div>
                      )}
                    </div>

                    <AudioVisualizer
                      levels={levels}
                      isPlaying={media.isPlaying}
                      color={accentPalette.rgb}
                      secondaryColor={accentPalette.rgbSecondary}
                      size="md"
                    />
                  </div>

                  <span className="compact-clock-divider" aria-hidden="true" />

                  <PixelClock
                    date={now}
                    locale={locale}
                    colorPreset={clockColor}
                    clockStyle={clockStyle}
                    mini
                  />
                </motion.div>
              )}

              {/* 8. EXPANDED MEDIA CARD */}
              {mode === "expanded" && (
                <motion.div
                  key="expanded"
                  className="view-expanded"
                  initial={{ opacity: 0, y: 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -4 }}
                  transition={{ duration: 0.18 }}
                >
                  <div className="expanded-header">
                    <motion.div
                      className="expanded-art-frame"
                      animate={{ scale: media.isPlaying ? 1 : 0.93 }}
                      transition={{ type: "spring", stiffness: 360, damping: 26 }}
                    >
                      {media.artworkDataUrl ? (
                        <motion.img
                          key={media.trackId}
                          src={media.artworkDataUrl}
                          alt={media.title}
                          className="expanded-art"
                          initial={{ opacity: 0, scale: 0.9 }}
                          animate={{ opacity: 1, scale: 1 }}
                          transition={{ duration: 0.22 }}
                        />
                      ) : (
                        <div className="expanded-art-fallback">
                          <Disc3 size={28} />
                        </div>
                      )}
                    </motion.div>

                    <div className="expanded-info">
                      <div className="expanded-source-row">
                        {media.isSpotify ? (
                          <SpotifyBadge size={12} />
                        ) : (
                          <Music2 size={12} className="source-generic-icon" />
                        )}
                        <span className="expanded-source-name">
                          {media.sourceApp || "Media"}
                        </span>
                      </div>

                      <div className="expanded-title" title={media.title}>
                        {media.title}
                      </div>
                      <div className="expanded-artist" title={media.artist}>
                        {media.artist || media.album || t.media.unknownArtist}
                      </div>
                    </div>

                    <div className="expanded-right-col">
                      <div className="expanded-mini-actions">
                        <button
                          type="button"
                          className="pill-action-btn"
                          onClick={(e) => {
                            e.stopPropagation();
                            setSettingsOpen(false);
                            setClipboardOpen(false);
                            setTimerOpen(false);
                            setPortsOpen(false);
                            setShelfOpen(false);
                            setMtaTargetShelfId(null);
                            setMtaOpen(true);
                          }}
                          title={t.mta.openTitle}
                        >
                          <Radio size={12} />
                        </button>
                        <button
                          type="button"
                          className="pill-action-btn"
                          onClick={(e) => {
                            e.stopPropagation();
                            setSettingsOpen(false);
                            setClipboardOpen(false);
                            setTimerOpen(false);
                            setPortsOpen(false);
                            setMtaOpen(false);
                            setShelfOpen(true);
                            invoke<ShelfItem[]>("get_shelf_items")
                              .then((items) => setShelfItems(items))
                              .catch(() => {});
                          }}
                          title={t.shelf.openTitle}
                        >
                          <Archive size={12} />
                          {shelfItems.length > 0 && (
                            <span className="action-badge">{shelfItems.length}</span>
                          )}
                        </button>
                        <button
                          type="button"
                          className="pill-action-btn"
                          onClick={(e) => {
                            e.stopPropagation();
                            setSettingsOpen(false);
                            setClipboardOpen(false);
                            setTimerOpen(false);
                            setShelfOpen(false);
                            setMtaOpen(false);
                            setPortsOpen(true);
                            invoke<DevPortEntry[]>("get_dev_ports")
                              .then((p) => setDevPorts(p))
                              .catch(() => {});
                          }}
                          title={t.ports.openTitle}
                        >
                          <Terminal size={12} />
                          {devPorts.length > 0 && (
                            <span className="action-badge badge-live">{devPorts.length}</span>
                          )}
                        </button>
                        <button
                          type="button"
                          className={`pill-action-btn ${timerRunning ? "is-timer-active" : ""}`}
                          onClick={(e) => {
                            e.stopPropagation();
                            setSettingsOpen(false);
                            setClipboardOpen(false);
                            setShelfOpen(false);
                            setPortsOpen(false);
                            setMtaOpen(false);
                            setTimerOpen(true);
                          }}
                          title={t.timer.openTitle}
                        >
                          <Timer size={12} />
                        </button>
                        <button
                          type="button"
                          className="pill-action-btn"
                          onClick={(e) => {
                            e.stopPropagation();
                            setSettingsOpen(false);
                            setTimerOpen(false);
                            setShelfOpen(false);
                            setPortsOpen(false);
                            setMtaOpen(false);
                            setClipboardOpen(true);
                          }}
                          title={`${t.clipboard.openTitle} (Alt+V)`}
                        >
                          <ClipboardList size={12} />
                          {clipboardItems.length > 0 && (
                            <span className="action-badge">{clipboardItems.length}</span>
                          )}
                        </button>
                        <button
                          type="button"
                          className="settings-trigger-btn"
                          onClick={(e) => {
                            e.stopPropagation();
                            setClipboardOpen(false);
                            setTimerOpen(false);
                            setShelfOpen(false);
                            setPortsOpen(false);
                            setMtaOpen(false);
                            setSettingsOpen(true);
                          }}
                          title={t.misc.openSettings}
                        >
                          <Settings size={13} />
                        </button>
                      </div>
                      <AudioVisualizer
                        levels={levels}
                        isPlaying={media.isPlaying}
                        color={accentPalette.rgb}
                        secondaryColor={accentPalette.rgbSecondary}
                        size="md"
                      />
                    </div>
                  </div>

                  {/* Progress bar */}
                  <div className="expanded-progress-wrap">
                    <span className="time-label">{formatTime(elapsedSecs)}</span>
                    <div
                      className="progress-track"
                      onClick={handleProgressClick}
                      role="slider"
                      aria-valuemin={0}
                      aria-valuemax={Math.round(media.durationSecs)}
                      aria-valuenow={Math.round(elapsedSecs)}
                      tabIndex={0}
                    >
                      <div
                        className="progress-fill"
                        style={{
                          width: `${progressPct}%`,
                          background: `linear-gradient(90deg, rgba(${ar}, ${ag}, ${ab}, 0.95), rgba(${ar2}, ${ag2}, ${ab2}, 1))`,
                        }}
                      />
                    </div>
                    <span className="time-label">
                      {media.durationSecs > 0 ? formatTime(media.durationSecs) : "--:--"}
                    </span>
                  </div>

                  {/* Controls */}
                  <MediaControls
                    locale={locale}
                    isPlaying={media.isPlaying}
                    canPlayPause={media.canPlayPause}
                    canNext={media.canNext}
                    canPrevious={media.canPrevious}
                    accentColor={accentPalette.rgb}
                    onPlayPause={() => invoke("media_play_pause").catch(() => {})}
                    onNext={() => invoke("media_next").catch(() => {})}
                    onPrevious={() => invoke("media_previous").catch(() => {})}
                  />
                </motion.div>
              )}
            </>
          )}
          </div>
        </div>
      </motion.div>
    </div>
  );
};
