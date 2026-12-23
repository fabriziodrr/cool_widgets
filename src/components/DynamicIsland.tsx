import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  AlignCenterHorizontal,
  AlignHorizontalJustifyEnd,
  AlignHorizontalJustifyStart,
  CheckCircle2,
  Disc3,
  Download,
  Layers,
  MoveHorizontal,
  Music2,
  Share2,
  Sparkles,
  UploadCloud,
} from "lucide-react";
import {
  AppNotification,
  DEFAULT_MEDIA_STATE,
  IslandMode,
  MediaState,
  PillPosition,
  PillTheme,
  QuickShareDragPayload,
} from "../types/media";
import { AppIcon } from "./AppIcon";
import { AudioVisualizer } from "./AudioVisualizer";
import { MediaControls } from "./MediaControls";

const THEME_STORAGE_KEY = "cool-widgets-theme";
const POSITION_STORAGE_KEY = "cool-widgets-position";
const NOTIFICATION_DURATION_MS = 4200;

const DIMENSIONS: Record<IslandMode, { width: number; height: number; radius: number }> = {
  idle: { width: 124, height: 32, radius: 18 },
  "idle-hover": { width: 280, height: 54, radius: 22 },
  compact: { width: 236, height: 38, radius: 20 },
  announce: { width: 320, height: 48, radius: 24 },
  expanded: { width: 398, height: 172, radius: 28 },
  notification: { width: 356, height: 68, radius: 24 },
  quickshare: { width: 344, height: 86, radius: 26 },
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

function formatClock(date: Date): string {
  return date.toLocaleTimeString("it-IT", {
    hour: "2-digit",
    minute: "2-digit",
  });
}

function formatShortDate(date: Date): string {
  return date.toLocaleDateString("it-IT", {
    weekday: "short",
    day: "numeric",
    month: "short",
  });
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
  const [theme, setTheme] = useState<PillTheme>(() => {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    return saved === "solid" ? "solid" : "glass";
  });

  const [position, setPosition] = useState<PillPosition>(() => {
    const saved = window.localStorage.getItem(POSITION_STORAGE_KEY);
    if (saved === "left" || saved === "right") return saved;
    return "center";
  });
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

  // Notifications queue
  const [activeNotif, setActiveNotif] = useState<AppNotification | null>(null);
  const notifQueueRef = useRef<AppNotification[]>([]);
  const notifTimerRef = useRef<number | null>(null);

  // Quick Share Drag & Drop state
  const [quickShare, setQuickShare] = useState<QuickShareDragPayload | null>(null);
  const quickShareTimerRef = useRef<number | null>(null);

  const pillRef = useRef<HTMLDivElement>(null);
  const leaveTimerRef = useRef<number | null>(null);
  const announceTimerRef = useRef<number | null>(null);
  const prevTrackRef = useRef<string>("");
  const prevPlayingRef = useRef<boolean>(false);

  const applyTheme = useCallback((next: PillTheme, syncBackend = true) => {
    setTheme(next);
    window.localStorage.setItem(THEME_STORAGE_KEY, next);
    if (syncBackend) {
      invoke("sync_theme_menu", { theme: next }).catch(() => {});
    }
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

  // Sync saved theme & position on initial mount
  useEffect(() => {
    invoke("sync_theme_menu", { theme }).catch(() => {});
  }, [theme]);

  useEffect(() => {
    const saved = window.localStorage.getItem(POSITION_STORAGE_KEY);
    const initial: PillPosition =
      saved === "left" || saved === "right" ? saved : "center";
    invoke("set_island_position", { position: initial, animate: false }).catch(
      () => {}
    );
  }, []);

  const cyclePosition = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      const order: PillPosition[] = ["left", "center", "right"];
      const next = order[(order.indexOf(position) + 1) % order.length];
      applyPosition(next, true, true);
    },
    [position, applyPosition]
  );

  const handlePillPointerDown = useCallback(
    (e: React.PointerEvent<HTMLDivElement>) => {
      if (e.button !== 0) return;
      const target = e.target as HTMLElement | null;
      if (target?.closest("button, .progress-track")) return;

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
    []
  );

  const toggleTheme = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      applyTheme(theme === "glass" ? "solid" : "glass");
    },
    [theme, applyTheme]
  );

  // Dismiss current notification and show next queued one if any
  const dismissNotification = useCallback(() => {
    if (notifTimerRef.current) {
      window.clearTimeout(notifTimerRef.current);
      notifTimerRef.current = null;
    }
    const next = notifQueueRef.current.shift() ?? null;
    setActiveNotif(next);
  }, []);

  // Always auto-dismiss notifications automatically after a few seconds
  useEffect(() => {
    if (!activeNotif) return;
    if (notifTimerRef.current) {
      window.clearTimeout(notifTimerRef.current);
      notifTimerRef.current = null;
    }
    notifTimerRef.current = window.setTimeout(() => {
      dismissNotification();
    }, NOTIFICATION_DURATION_MS);
    return () => {
      if (notifTimerRef.current) {
        window.clearTimeout(notifTimerRef.current);
        notifTimerRef.current = null;
      }
    };
  }, [activeNotif, dismissNotification]);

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

  // Subscribe to Rust backend events
  useEffect(() => {
    let unlistenMedia: (() => void) | undefined;
    let unlistenAudio: (() => void) | undefined;
    let unlistenFs: (() => void) | undefined;
    let unlistenHidden: (() => void) | undefined;
    let unlistenTheme: (() => void) | undefined;
    let unlistenNotif: (() => void) | undefined;
    let unlistenQuickShare: (() => void) | undefined;
    let unlistenCursorLeft: (() => void) | undefined;
    let unlistenPosition: (() => void) | undefined;
    let unlistenDragPreview: (() => void) | undefined;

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
      .then(handleState)
      .catch(() => {});

    listen<MediaState>("media-state", (e) => handleState(e.payload)).then(
      (fn) => (unlistenMedia = fn)
    );
    listen<number[]>("audio-levels", (e) => setLevels(e.payload)).then(
      (fn) => (unlistenAudio = fn)
    );
    listen<boolean>("fullscreen-changed", (e) => setFullscreenHidden(e.payload)).then(
      (fn) => (unlistenFs = fn)
    );
    listen<boolean>("user-hidden-changed", (e) => setUserHidden(e.payload)).then(
      (fn) => (unlistenHidden = fn)
    );
    listen<string>("theme-changed", (e) => {
      const next: PillTheme = e.payload === "solid" ? "solid" : "glass";
      applyTheme(next, false);
    }).then((fn) => (unlistenTheme = fn));

    listen<AppNotification>("app-notification", (e) => {
      const notif = e.payload;
      setShimmerKey((k) => k + 1);
      setActiveNotif((curr) => {
        if (!curr) return notif;
        // Queue up to 4 notifications
        if (notifQueueRef.current.length < 4) {
          notifQueueRef.current.push(notif);
        }
        return curr;
      });
    }).then((fn) => (unlistenNotif = fn));

    listen<QuickShareDragPayload>("quickshare-drag", (e) => {
      const payload = e.payload;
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
    }).then((fn) => (unlistenQuickShare = fn));

    listen("cursor-left-pill", () => {
      if (leaveTimerRef.current) {
        window.clearTimeout(leaveTimerRef.current);
        leaveTimerRef.current = null;
      }
      setHovered(false);
    }).then((fn) => (unlistenCursorLeft = fn));

    listen<string>("position-changed", (e) => {
      const next: PillPosition =
        e.payload === "left" || e.payload === "right" ? e.payload : "center";
      applyPosition(next, false, false);
    }).then((fn) => (unlistenPosition = fn));

    listen<string | null>("pill-drag-preview", (e) => {
      const val = e.payload;
      if (val === "left" || val === "center" || val === "right") {
        setDragPreviewZone(val);
      } else {
        setDragPreviewZone(null);
      }
    }).then((fn) => (unlistenDragPreview = fn));

    return () => {
      unlistenMedia?.();
      unlistenAudio?.();
      unlistenFs?.();
      unlistenHidden?.();
      unlistenTheme?.();
      unlistenNotif?.();
      unlistenQuickShare?.();
      unlistenCursorLeft?.();
      unlistenPosition?.();
      unlistenDragPreview?.();
      if (announceTimerRef.current) window.clearTimeout(announceTimerRef.current);
      if (leaveTimerRef.current) window.clearTimeout(leaveTimerRef.current);
      if (notifTimerRef.current) window.clearTimeout(notifTimerRef.current);
      if (quickShareTimerRef.current) window.clearTimeout(quickShareTimerRef.current);
    };
  }, [triggerAnnouncement, applyTheme, applyPosition]);

  // Live clock tick
  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 10000);
    return () => window.clearInterval(id);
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

  // Priority order: Quick Share Drop > Live Notification > Expanded Media > Track Announce > Compact Media > Idle
  const mode: IslandMode = useMemo(() => {
    if (quickShare) {
      return "quickshare";
    }
    if (activeNotif) {
      return "notification";
    }
    if (!media.hasSession) {
      return hovered ? "idle-hover" : "idle";
    }
    if (hovered) {
      return "expanded";
    }
    if (announcing) {
      return "announce";
    }
    return "compact";
  }, [quickShare, activeNotif, media.hasSession, hovered, announcing]);

  const dims = DIMENSIONS[mode];
  const hidden = fullscreenHidden || userHidden;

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

  const PositionIcon =
    position === "left"
      ? AlignHorizontalJustifyStart
      : position === "right"
        ? AlignHorizontalJustifyEnd
        : AlignCenterHorizontal;

  const zoneLabel = (z: PillPosition) =>
    z === "left" ? "Sinistra" : z === "right" ? "Destra" : "Centro";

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
              <span>Aggancia: <strong>{zoneLabel(dragPreviewZone)}</strong></span>
            </div>
          ) : (
          <AnimatePresence mode="wait" initial={false}>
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
                        ? `Rilascia ${quickShare.count} file su Quick Share`
                        : "Rilascia per inviare ad Android")}
                    {quickShare.state === "sending" && "Apertura Quick Share..."}
                    {quickShare.state === "sent" &&
                      (quickShare.message || "Quick Share aperto sull'invio")}
                    {quickShare.state === "error" && "Quick Share non pronto"}
                  </div>

                  <div className="qs-sub">
                    {quickShare.state === "enter" &&
                      (quickShare.names.length > 0
                        ? quickShare.names.join(", ")
                        : "Quick Share per Android")}
                    {quickShare.state === "sending" &&
                      (quickShare.names[0] || "Preparazione file...")}
                    {quickShare.state === "sent" &&
                      "Seleziona il tuo telefono Android nella finestra"}
                    {quickShare.state === "error" &&
                      (quickShare.message || "Installa Google Quick Share")}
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
                    title="Scarica Google Quick Share per Windows"
                  >
                    <Download size={13} />
                    <span>Scarica</span>
                  </button>
                )}
              </motion.div>
            )}

            {/* 2. WINDOWS APP NOTIFICATION VIEW */}
            {mode === "notification" && activeNotif && (
              <motion.div
                key={`notif-${activeNotif.id}`}
                className="view-notification"
                initial={{ opacity: 0, y: -6, scale: 0.96 }}
                animate={{ opacity: 1, y: 0, scale: 1 }}
                exit={{ opacity: 0, y: -6, scale: 0.96 }}
                transition={{ duration: 0.2 }}
              >
                <div
                  className="notif-avatar"
                  style={{
                    background: `rgba(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]}, 0.2)`,
                    borderColor: `rgba(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]}, 0.45)`,
                    color: `rgb(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]})`,
                  }}
                >
                  {activeNotif.iconDataUrl ? (
                    <>
                      <img
                        src={activeNotif.iconDataUrl}
                        alt={activeNotif.appName}
                        className="notif-avatar-img"
                      />
                      <span
                        className="notif-corner-badge"
                        style={{
                          background: `rgb(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]})`,
                        }}
                      >
                        <AppIcon
                          appKey={activeNotif.appKey}
                          appName={activeNotif.appName}
                          size={9}
                        />
                      </span>
                    </>
                  ) : (
                    <AppIcon
                      appKey={activeNotif.appKey}
                      appName={activeNotif.appName}
                      size={19}
                    />
                  )}
                </div>

                <div className="notif-content">
                  <div className="notif-top-row">
                    <span className="notif-app">{activeNotif.appName}</span>
                    <span className="notif-sep">·</span>
                    <span className="notif-now">ora</span>
                  </div>
                  <div className="notif-title">{activeNotif.title}</div>
                  {activeNotif.body && (
                    <div className="notif-body">{activeNotif.body}</div>
                  )}
                </div>

                <motion.div
                  key={`notif-bar-${activeNotif.id}`}
                  className="notif-countdown"
                  initial={{ scaleX: 1 }}
                  animate={{ scaleX: 0 }}
                  transition={{
                    duration: NOTIFICATION_DURATION_MS / 1000,
                    ease: "linear",
                  }}
                  style={{
                    background: `rgba(${activeNotif.accentColor[0]}, ${activeNotif.accentColor[1]}, ${activeNotif.accentColor[2]}, 0.72)`,
                  }}
                />
              </motion.div>
            )}

            {/* 3. IDLE MINIMAL PILL */}
            {mode === "idle" && (
              <motion.div
                key="idle"
                className="view-idle"
                initial={{ opacity: 0, scale: 0.92 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.92 }}
                transition={{ duration: 0.16 }}
              >
                <span className="idle-dot" />
                <span className="idle-clock">{formatClock(now)}</span>
              </motion.div>
            )}

            {/* 4. IDLE HOVER (CLOCK + QUICK SHARE HINT + THEME TOGGLE) */}
            {mode === "idle-hover" && (
              <motion.div
                key="idle-hover"
                className="view-idle-hover"
                initial={{ opacity: 0, y: 4 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -4 }}
                transition={{ duration: 0.16 }}
              >
                <div className="idle-hover-left">
                  <Share2 size={14} className="idle-share-icon" />
                  <div className="idle-hover-text">
                    <span className="idle-hover-title">Trascina qui per Quick Share</span>
                    <span className="idle-hover-sub">
                      {formatShortDate(now)} · {formatClock(now)}
                    </span>
                  </div>
                </div>

                <div className="idle-hover-actions">
                  <button
                    type="button"
                    className="theme-icon-btn"
                    onClick={cyclePosition}
                    title={`Posizione: ${zoneLabel(position)} (clicca o trascina la pillola per spostare)`}
                  >
                    <PositionIcon size={12} />
                  </button>
                  <button
                    type="button"
                    className="theme-pill-btn"
                    onClick={toggleTheme}
                    title={
                      theme === "glass"
                        ? "Passa al tema Solido"
                        : "Passa al tema Glass"
                    }
                  >
                    {theme === "glass" ? <Sparkles size={12} /> : <Layers size={12} />}
                    <span>{theme === "glass" ? "Glass" : "Solido"}</span>
                  </button>
                </div>
              </motion.div>
            )}

            {/* 5. COMPACT SPOTIFY / MEDIA PILL */}
            {mode === "compact" && (
              <motion.div
                key="compact"
                className="view-compact"
                initial={{ opacity: 0, scale: 0.94 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.94 }}
                transition={{ duration: 0.16 }}
              >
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
              </motion.div>
            )}

            {/* 6. TRACK CHANGE ANNOUNCE (CLEAN — NO "IN RIPRODUZIONE" TEXT) */}
            {mode === "announce" && (
              <motion.div
                key="announce"
                className="view-announce"
                initial={{ opacity: 0, scale: 0.94 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.94 }}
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
              </motion.div>
            )}

            {/* 7. EXPANDED MEDIA CARD */}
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
                      {media.artist || media.album || "Artista sconosciuto"}
                    </div>
                  </div>

                  <div className="expanded-right-col">
                    <div className="expanded-mini-actions">
                      <button
                        type="button"
                        className="theme-icon-btn"
                        onClick={cyclePosition}
                        title={`Posizione: ${zoneLabel(position)} (clicca o trascina per spostare)`}
                      >
                        <PositionIcon size={12} />
                      </button>
                      <button
                        type="button"
                        className="theme-icon-btn"
                        onClick={toggleTheme}
                        title={
                          theme === "glass"
                            ? "Tema Glass attivo (clicca per Solido)"
                            : "Tema Solido attivo (clicca per Glass)"
                        }
                      >
                        {theme === "glass" ? <Sparkles size={12} /> : <Layers size={12} />}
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
          </AnimatePresence>
          )}
        </div>
      </motion.div>
    </div>
  );
};
