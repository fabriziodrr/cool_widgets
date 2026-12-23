import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  CheckCircle2,
  ClipboardList,
  Disc3,
  Download,
  MoveHorizontal,
  Music2,
  Settings,
  Share2,
  UploadCloud,
} from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import {
  AppLocale,
  AppNotification,
  ClipboardEntry,
  ClockColorPreset,
  DEFAULT_MEDIA_STATE,
  IslandMode,
  MediaState,
  PillPosition,
  PillTheme,
  QuickShareDragPayload,
} from "../types/media";
import { AppIcon } from "./AppIcon";
import { AudioVisualizer } from "./AudioVisualizer";
import { ClipboardPanel } from "./ClipboardPanel";
import { MediaControls } from "./MediaControls";
import { PixelClock } from "./PixelClock";
import { SettingsPanel } from "./SettingsPanel";

const THEME_STORAGE_KEY = "cool-widgets-theme";
const POSITION_STORAGE_KEY = "cool-widgets-position";
const NOTIF_DURATION_STORAGE_KEY = "cool-widgets-notif-duration";
const AUTOHIDE_STORAGE_KEY = "cool-widgets-autohide-fullscreen";
const SUPPRESS_BANNERS_STORAGE_KEY = "cool-widgets-suppress-win-banners";
const LOCALE_STORAGE_KEY = "cool-widgets-locale";
const CLOCK_COLOR_STORAGE_KEY = "cool-widgets-clock-color";

const DIMENSIONS: Record<IslandMode, { width: number; height: number; radius: number }> = {
  idle: { width: 256, height: 36, radius: 19 },
  "idle-hover": { width: 296, height: 56, radius: 22 },
  compact: { width: 348, height: 38, radius: 20 },
  announce: { width: 414, height: 50, radius: 25 },
  expanded: { width: 398, height: 172, radius: 28 },
  notification: { width: 366, height: 72, radius: 24 },
  quickshare: { width: 344, height: 86, radius: 26 },
  settings: { width: 404, height: 364, radius: 24 },
  clipboard: { width: 396, height: 256, radius: 24 },
};

const SPRING_CONFIG = {
  type: "spring" as const,
  stiffness: 430,
  damping: 33,
  mass: 0.84,
};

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

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [clipboardOpen, setClipboardOpen] = useState(false);
  const [clipboardItems, setClipboardItems] = useState<ClipboardEntry[]>([]);
  const [dragPreviewZone, setDragPreviewZone] = useState<PillPosition | null>(null);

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
  }, []);

  const applyTheme = useCallback((next: PillTheme, syncBackend = true) => {
    setTheme(next);
    window.localStorage.setItem(THEME_STORAGE_KEY, next);
    if (syncBackend) {
      invoke("sync_theme_menu", { theme: next }).catch(() => {});
    }
  }, []);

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

  const applyAutoHide = useCallback((enabled: boolean, syncBackend = true) => {
    setAutoHideFullscreen(enabled);
    window.localStorage.setItem(AUTOHIDE_STORAGE_KEY, String(enabled));
    if (syncBackend) {
      invoke("set_auto_hide_fullscreen", { enabled }).catch(() => {});
    }
  }, []);

  // Sync saved preferences to Rust backend on startup
  useEffect(() => {
    invoke("sync_theme_menu", { theme }).catch(() => {});
  }, [theme]);

  useEffect(() => {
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
  }, []);

  // Close settings or clipboard panel with Escape
  useEffect(() => {
    if (!settingsOpen && !clipboardOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setSettingsOpen(false);
        setClipboardOpen(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [settingsOpen, clipboardOpen]);

  const handlePillPointerDown = useCallback(
    (e: React.PointerEvent<HTMLDivElement>) => {
      if (e.button !== 0 || settingsOpen || clipboardOpen) return;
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
    [settingsOpen, clipboardOpen]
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
      }).then((unlisten) => {
        if (disposed) {
          unlisten();
        } else {
          unlisteners.push(unlisten);
        }
      });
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
      if (payload.state === "sent") {
        quickShareTimerRef.current = window.setTimeout(() => {
          setQuickShare(null);
        }, 2600);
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
      setSettingsOpen(true);
    });
    register<void>("open-clipboard", () => {
      setSettingsOpen(false);
      setClipboardOpen(true);
    });
    register<ClipboardEntry[]>("clipboard-history", (items) => {
      setClipboardItems(items);
    });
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
    };
  }, [
    triggerAnnouncement,
    applyTheme,
    applyPosition,
    applyAutoHide,
    enqueueNotification,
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

  // Priority order: Quick Share > Clipboard > Settings > Notification > Expanded > Announce > Compact > Idle
  const mode: IslandMode = useMemo(() => {
    if (quickShare) return "quickshare";
    if (clipboardOpen) return "clipboard";
    if (settingsOpen) return "settings";
    if (activeNotif) return "notification";
    if (!media.hasSession) {
      return hovered ? "idle-hover" : "idle";
    }
    if (hovered) return "expanded";
    if (announcing) return "announce";
    return "compact";
  }, [
    quickShare,
    clipboardOpen,
    settingsOpen,
    activeNotif,
    media.hasSession,
    hovered,
    announcing,
  ]);

  const baseDims = DIMENSIONS[mode];
  // Give a bit of extra horizontal room for AM/PM in English clock views
  const dims =
    locale === "en" &&
    (mode === "idle" ||
      mode === "idle-hover" ||
      mode === "compact" ||
      mode === "announce")
      ? { ...baseDims, width: Math.min(444, baseDims.width + 18) }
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
    const ro = new ResizeObserver(() => syncHitBox());
    ro.observe(el);
    return () => ro.disconnect();
  }, [dims.width, dims.height, position, syncHitBox]);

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

  const [r, g, b] = media.accentColor;
  const [r2, g2, b2] = media.accentSecondary;
  const progressPct =
    media.durationSecs > 0
      ? Math.max(0, Math.min(100, (elapsedSecs / media.durationSecs) * 100))
      : 0;

  const notifAccent = activeNotif?.accentColor ?? [56, 189, 248];

  return (
    <div className={`island-stage align-${position}`}>
      <motion.div
        ref={pillRef}
        className={`pill-shell theme-${theme} mode-${mode} ${dragPreviewZone ? "is-dragging" : ""}`}
        onPointerDown={handlePillPointerDown}
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
        onClick={() => {
          if (mode === "notification") {
            dismissNotification();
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
          width: dims.width,
          height: dims.height,
          borderRadius: dims.radius,
        }}
        transition={SPRING_CONFIG}
        style={
          {
            "--accent-rgb": `${r}, ${g}, ${b}`,
            "--accent2-rgb": `${r2}, ${g2}, ${b2}`,
            "--notif-rgb": `${notifAccent[0]}, ${notifAccent[1]}, ${notifAccent[2]}`,
          } as React.CSSProperties
        }
      >
        {/* Frosted glass crystal sheen + micro-grain (only visible in glass theme) */}
        {theme === "glass" && (
          <>
            <div className="glass-crystal-sheen" aria-hidden="true" />
            <div className="glass-frost-grain" aria-hidden="true" />
            <div className="glass-rim" aria-hidden="true" />
          </>
        )}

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
              {/* 1. QUICK SHARE DRAG & DROP VIEW */}
              {mode === "quickshare" && quickShare && (
                <motion.div
                  key={`qs-${quickShare.state}`}
                  className={`view-quickshare qs-${quickShare.state}`}
                  initial={{ opacity: 0, scale: 0.94 }}
                  animate={{ opacity: 1, scale: 1 }}
                  exit={{ opacity: 0, scale: 0.94 }}
                  transition={{ duration: 0.18 }}
                >
                  <div className="qs-icon-badge">
                    {quickShare.state === "sent" ? (
                      <CheckCircle2 size={20} color="#34d399" />
                    ) : quickShare.state === "enter" ? (
                      <UploadCloud size={20} color="#60a5fa" />
                    ) : (
                      <Share2 size={19} color="#60a5fa" />
                    )}
                  </div>

                  <div className="qs-body">
                    <div className="qs-title">
                      {quickShare.state === "enter" &&
                        (quickShare.count > 1
                          ? t.quickshare.dropMultiple(quickShare.count)
                          : t.quickshare.dropSingle)}
                      {quickShare.state === "sending" && t.quickshare.opening}
                      {quickShare.state === "sent" &&
                        (quickShare.message || t.quickshare.sentFallback)}
                      {quickShare.state === "error" && t.quickshare.notReady}
                    </div>

                    <div className="qs-sub">
                      {quickShare.state === "enter" &&
                        (quickShare.names.length > 0
                          ? quickShare.names.join(", ")
                          : t.quickshare.androidSub)}
                      {quickShare.state === "sending" &&
                        (quickShare.names[0] || t.quickshare.preparing)}
                      {quickShare.state === "sent" && t.quickshare.selectPhone}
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
                    theme={theme}
                    clockColor={clockColor}
                    position={position}
                    notifDurationSecs={notifDurationSecs}
                    suppressWindowsBanners={suppressWindowsBanners}
                    autoHideFullscreen={autoHideFullscreen}
                    onLocaleChange={applyLocale}
                    onThemeChange={(t) => applyTheme(t, true)}
                    onClockColorChange={applyClockColor}
                    onPositionChange={(p) => applyPosition(p, true, true)}
                    onNotifDurationChange={applyNotifDuration}
                    onSuppressWindowsBannersChange={applySuppressBanners}
                    onAutoHideChange={(v) => applyAutoHide(v, true)}
                    onTestNotification={() => {
                      setSettingsOpen(false);
                      setHovered(false);
                      invoke("trigger_test_notification").catch(() => {});
                    }}
                    onClose={() => setSettingsOpen(false)}
                  />
                </motion.div>
              )}

              {/* 4. WINDOWS APP NOTIFICATION VIEW (ILLUMINATED + ATTENTION SHAKE) */}
              {mode === "notification" && activeNotif && (
                <motion.div
                  key={`notif-${activeNotif.seq}`}
                  className="view-notification"
                  initial={{ opacity: 0, scale: 0.94, x: 0 }}
                  animate={{
                    opacity: 1,
                    scale: [0.94, 1.025, 1],
                    x: [0, -7, 7, -5, 5, -2.5, 2.5, 0],
                  }}
                  transition={{
                    duration: 0.52,
                    ease: "easeOut",
                  }}
                >
                  <div className="notif-flash-aura" aria-hidden="true" />
                  {activeNotif.contactImageDataUrl ? (
                    <motion.div
                      className="notif-avatar notif-avatar-native"
                      animate={{ rotate: [0, -8, 8, -4, 0] }}
                      transition={{ duration: 0.5 }}
                    >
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
                    </motion.div>
                  ) : activeNotif.appIconDataUrl ? (
                    <motion.div
                      className="notif-avatar notif-avatar-native"
                      animate={{ rotate: [0, -8, 8, -4, 0] }}
                      transition={{ duration: 0.5 }}
                    >
                      <img
                        src={activeNotif.appIconDataUrl}
                        alt={activeNotif.appName}
                        className="notif-app-icon-img"
                      />
                    </motion.div>
                  ) : (
                    <motion.div
                      className="notif-avatar"
                      animate={{ rotate: [0, -8, 8, -4, 0] }}
                      transition={{ duration: 0.5 }}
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
                    </motion.div>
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
                    style={{
                      background: `rgba(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]}, 0.78)`,
                    }}
                  />
                </motion.div>
              )}

              {/* 5. IDLE PIXEL CLOCK PILL (HH:MM:SS + DATE) */}
              {mode === "idle" && (
                <motion.div
                  key="idle"
                  className="view-idle"
                  initial={{ opacity: 0, scale: 0.95 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.16 }}
                >
                  <PixelClock date={now} locale={locale} colorPreset={clockColor} />
                </motion.div>
              )}

              {/* 6. IDLE HOVER (PIXEL CLOCK + CLIPBOARD & SETTINGS BUTTONS) */}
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
                    stacked
                  />

                  <div className="idle-hover-actions">
                    <button
                      type="button"
                      className="pill-action-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        setSettingsOpen(false);
                        setClipboardOpen(true);
                      }}
                      title={t.clipboard.openTitle}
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
                        setSettingsOpen(true);
                      }}
                      title={t.misc.openSettings}
                    >
                      <Settings size={13} />
                    </button>
                  </div>
                </motion.div>
              )}

              {/* 7. COMPACT SPOTIFY + SIDE-BY-SIDE MINI PIXEL CLOCK */}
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
                      color={media.accentColor}
                      secondaryColor={media.accentSecondary}
                      size="sm"
                    />
                  </div>

                  <span className="compact-clock-divider" aria-hidden="true" />

                  <PixelClock
                    date={now}
                    locale={locale}
                    colorPreset={clockColor}
                    mini
                  />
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
                    color={media.accentColor}
                    secondaryColor={media.accentSecondary}
                    size="md"
                  />

                  <span className="compact-clock-divider" aria-hidden="true" />

                  <PixelClock
                    date={now}
                    locale={locale}
                    colorPreset={clockColor}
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
                            setClipboardOpen(true);
                          }}
                          title={t.clipboard.openTitle}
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
                        color={media.accentColor}
                        secondaryColor={media.accentSecondary}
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
                          background: `linear-gradient(90deg, rgba(${r}, ${g}, ${b}, 0.95), rgba(${r2}, ${g2}, ${b2}, 1))`,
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
                    accentColor={media.accentColor}
                    onPlayPause={() => invoke("media_play_pause").catch(() => {})}
                    onNext={() => invoke("media_next").catch(() => {})}
                    onPrevious={() => invoke("media_previous").catch(() => {})}
                  />
                </motion.div>
              )}
            </>
          )}
        </div>
      </motion.div>
    </div>
  );
};
