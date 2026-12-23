import React from "react";
import { Minus, Pause, Play, Plus, RotateCcw, X } from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import { AppLocale, ClockColorPreset, ClockStyle } from "../types/media";
import { CLOCK_PALETTES, PixelCountdown } from "./PixelClock";

interface PomodoroPanelProps {
  locale: AppLocale;
  clockColor: ClockColorPreset;
  clockStyle: ClockStyle;
  remainingSecs: number;
  totalSecs: number;
  running: boolean;
  onSelectPreset: (minutes: number) => void;
  onAdjustMinutes: (delta: number) => void;
  onToggleRun: () => void;
  onReset: () => void;
  onClose: () => void;
}

const PRESETS = [5, 15, 25, 45];

export const PomodoroPanel: React.FC<PomodoroPanelProps> = ({
  locale,
  clockColor,
  clockStyle,
  remainingSecs,
  totalSecs,
  running,
  onSelectPreset,
  onAdjustMinutes,
  onToggleRun,
  onReset,
  onClose,
}) => {
  const t = TRANSLATIONS[locale].timer;
  const palette = CLOCK_PALETTES[clockColor] ?? CLOCK_PALETTES.ice;
  const progressPct =
    totalSecs > 0
      ? Math.max(0, Math.min(100, ((totalSecs - remainingSecs) / totalSecs) * 100))
      : 0;
  const canReset = running || remainingSecs !== totalSecs;

  return (
    <div
      className="view-timer"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      {/* Top bar matching Clipboard header grammar */}
      <div className="cb-topbar">
        <div className="cb-heading">
          <span className="cb-title">{t.title}</span>
          {running && (
            <span
              className="timer-live-dot"
              style={{ background: palette.accent }}
            />
          )}
        </div>

        <div className="timer-top-right">
          <div className="timer-presets">
            {PRESETS.map((mins) => {
              const active = totalSecs === mins * 60 && remainingSecs === mins * 60;
              return (
                <button
                  key={mins}
                  type="button"
                  className={`timer-preset-btn ${active ? "active" : ""}`}
                  style={active ? { color: palette.accent } : undefined}
                  onClick={() => onSelectPreset(mins)}
                >
                  {mins}m
                </button>
              );
            })}
          </div>

          <button
            type="button"
            className="cb-icon-btn"
            disabled={!canReset}
            onClick={onReset}
            title={t.reset}
          >
            <RotateCcw size={12} />
          </button>

          <button
            type="button"
            className="cb-icon-btn"
            onClick={onClose}
            title={t.closeTitle}
          >
            <X size={13} />
          </button>
        </div>
      </div>

      {/* Centered countdown */}
      <div className="timer-hero-row">
        <PixelCountdown
          seconds={remainingSecs}
          colorPreset={clockColor}
          clockStyle={clockStyle}
          running={running}
          size="hero"
        />
      </div>

      {/* Progress hairline */}
      <div className="timer-progress-track">
        <div
          className="timer-progress-fill"
          style={{
            width: `${progressPct}%`,
            background: palette.accent,
          }}
        />
      </div>

      {/* Centered transport controls matching Spotify MediaControls */}
      <div className="media-controls timer-transport">
        <button
          type="button"
          className="ctrl-btn ctrl-secondary"
          disabled={running || remainingSecs <= 60}
          onClick={() => onAdjustMinutes(-1)}
          title="-1 min"
        >
          <Minus size={16} strokeWidth={2.2} />
        </button>

        <button
          type="button"
          className="ctrl-btn ctrl-secondary"
          style={{ color: palette.accent }}
          onClick={onToggleRun}
          title={running ? t.pause : t.start}
        >
          {running ? (
            <Pause size={19} fill="currentColor" strokeWidth={2} />
          ) : (
            <Play
              size={19}
              fill="currentColor"
              strokeWidth={2}
              style={{ marginLeft: "2px" }}
            />
          )}
        </button>

        <button
          type="button"
          className="ctrl-btn ctrl-secondary"
          disabled={running || remainingSecs >= 99 * 60}
          onClick={() => onAdjustMinutes(1)}
          title="+1 min"
        >
          <Plus size={16} strokeWidth={2.2} />
        </button>
      </div>
    </div>
  );
};
