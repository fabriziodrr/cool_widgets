import React from "react";
import { AnimatePresence, motion } from "framer-motion";
import { AppLocale, ClockColorPreset, ClockStyle } from "../types/media";

export interface ClockPalette {
  id: ClockColorPreset;
  main: string;
  accent: string;
  glow: string;
  swatch: string;
}

export const CLOCK_PALETTES: Record<ClockColorPreset, ClockPalette> = {
  ice: {
    id: "ice",
    main: "rgba(255, 255, 255, 0.96)",
    accent: "#7dd3fc",
    glow: "rgba(125, 211, 252, 0.55)",
    swatch: "#7dd3fc",
  },
  emerald: {
    id: "emerald",
    main: "rgba(240, 253, 244, 0.96)",
    accent: "#34d399",
    glow: "rgba(52, 211, 153, 0.55)",
    swatch: "#34d399",
  },
  amber: {
    id: "amber",
    main: "#fef3c7",
    accent: "#fb923c",
    glow: "rgba(251, 146, 60, 0.55)",
    swatch: "#fb923c",
  },
  rose: {
    id: "rose",
    main: "rgba(255, 241, 242, 0.96)",
    accent: "#fb7185",
    glow: "rgba(251, 113, 133, 0.55)",
    swatch: "#fb7185",
  },
  violet: {
    id: "violet",
    main: "rgba(245, 243, 255, 0.96)",
    accent: "#c084fc",
    glow: "rgba(192, 132, 252, 0.55)",
    swatch: "#c084fc",
  },
  mono: {
    id: "mono",
    main: "rgba(255, 255, 255, 0.96)",
    accent: "rgba(255, 255, 255, 0.72)",
    glow: "rgba(255, 255, 255, 0.35)",
    swatch: "#e5e7eb",
  },
};

export const CLOCK_PALETTE_LIST: ClockPalette[] = [
  CLOCK_PALETTES.ice,
  CLOCK_PALETTES.emerald,
  CLOCK_PALETTES.amber,
  CLOCK_PALETTES.rose,
  CLOCK_PALETTES.violet,
  CLOCK_PALETTES.mono,
];

// Authentic 5x7 dot-matrix bitmap font for digits 0-9
const DIGIT_5X7: Record<string, string[]> = {
  "0": ["01110", "10001", "10011", "10101", "11001", "10001", "01110"],
  "1": ["00100", "01100", "00100", "00100", "00100", "00100", "01110"],
  "2": ["01110", "10001", "00001", "00110", "01000", "10000", "11111"],
  "3": ["01110", "10001", "00001", "00110", "00001", "10001", "01110"],
  "4": ["00010", "00110", "01010", "10010", "11111", "00010", "00010"],
  "5": ["11111", "10000", "11110", "00001", "00001", "10001", "01110"],
  "6": ["00110", "01000", "10000", "11110", "10001", "10001", "01110"],
  "7": ["11111", "00001", "00010", "00100", "01000", "01000", "01000"],
  "8": ["01110", "10001", "10001", "01110", "10001", "10001", "01110"],
  "9": ["01110", "10001", "10001", "01111", "00001", "00010", "01100"],
};

// Complete 3x5 micro-pixel font (0-9, A-Z) for Italian & English dates + AM/PM
const MINI_3X5: Record<string, string[]> = {
  "0": ["111", "101", "101", "101", "111"],
  "1": ["010", "110", "010", "010", "111"],
  "2": ["111", "001", "111", "100", "111"],
  "3": ["111", "001", "111", "001", "111"],
  "4": ["101", "101", "111", "001", "001"],
  "5": ["111", "100", "111", "001", "111"],
  "6": ["111", "100", "111", "101", "111"],
  "7": ["111", "001", "001", "010", "010"],
  "8": ["111", "101", "111", "101", "111"],
  "9": ["111", "101", "111", "001", "111"],
  A: ["010", "101", "111", "101", "101"],
  B: ["110", "101", "110", "101", "110"],
  C: ["011", "100", "100", "100", "011"],
  D: ["110", "101", "101", "101", "110"],
  E: ["111", "100", "110", "100", "111"],
  F: ["111", "100", "110", "100", "100"],
  G: ["011", "100", "101", "101", "011"],
  H: ["101", "101", "111", "101", "101"],
  I: ["111", "010", "010", "010", "111"],
  J: ["001", "001", "001", "101", "010"],
  K: ["101", "101", "110", "101", "101"],
  L: ["100", "100", "100", "100", "111"],
  M: ["101", "111", "111", "101", "101"],
  N: ["110", "101", "101", "101", "101"],
  O: ["010", "101", "101", "101", "010"],
  P: ["110", "101", "110", "100", "100"],
  Q: ["010", "101", "101", "110", "011"],
  R: ["110", "101", "110", "101", "101"],
  S: ["011", "100", "010", "001", "110"],
  T: ["111", "010", "010", "010", "010"],
  U: ["101", "101", "101", "101", "111"],
  V: ["101", "101", "101", "101", "010"],
  W: ["101", "101", "111", "111", "101"],
  X: ["101", "101", "010", "101", "101"],
  Y: ["101", "101", "010", "010", "010"],
  Z: ["111", "001", "010", "100", "111"],
  " ": ["00", "00", "00", "00", "00"],
};

const DAYS: Record<AppLocale, string[]> = {
  it: ["DOM", "LUN", "MAR", "MER", "GIO", "VEN", "SAB"],
  en: ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"],
};

const MONTHS: Record<AppLocale, string[]> = {
  it: ["GEN", "FEB", "MAR", "APR", "MAG", "GIU", "LUG", "AGO", "SET", "OTT", "NOV", "DIC"],
  en: ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"],
};

interface PixelDigitProps {
  value: string;
  accent?: boolean;
  pixelSize?: number;
  gap?: number;
}

const PixelDigit: React.FC<PixelDigitProps> = ({
  value,
  accent = false,
  pixelSize = 2.0,
  gap = 0.5,
}) => {
  const step = pixelSize + gap;
  const rawW = 5 * pixelSize + 4 * gap;
  const rawH = 7 * pixelSize + 6 * gap;
  const pad = pixelSize >= 3 ? 3 : 2;
  const boxW = Math.ceil(rawW + pad * 2);
  const boxH = Math.ceil(rawH + pad * 2);
  const matrix = DIGIT_5X7[value] ?? DIGIT_5X7["0"];

  return (
    <div
      className={`pixel-digit-slot ${accent ? "is-accent" : ""}`}
      style={{
        width: `${boxW}px`,
        height: `${boxH}px`,
        margin: `${-pad}px ${-pad + 0.5}px`,
      }}
    >
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.svg
          key={value}
          width={boxW}
          height={boxH}
          viewBox={`${-pad} ${-pad} ${boxW} ${boxH}`}
          className="pixel-digit-svg"
          initial={{ y: 6, opacity: 0 }}
          animate={{ y: 0, opacity: 1 }}
          exit={{ y: -6, opacity: 0 }}
          transition={{ type: "spring", stiffness: 500, damping: 34, mass: 0.65 }}
        >
          {matrix.map((row, rIdx) =>
            row.split("").map((cell, cIdx) => {
              const lit = cell === "1";
              return (
                <rect
                  key={`${rIdx}-${cIdx}`}
                  x={cIdx * step}
                  y={rIdx * step}
                  width={pixelSize}
                  height={pixelSize}
                  rx={pixelSize * 0.2}
                  className={
                    lit ? (accent ? "px-lit-accent" : "px-lit") : "px-dim"
                  }
                />
              );
            })
          )}
        </motion.svg>
      </AnimatePresence>
    </div>
  );
};

const PixelColon: React.FC<{ pulse: boolean; pixelSize?: number; gap?: number }> = ({
  pulse,
  pixelSize = 2.0,
  gap = 0.5,
}) => {
  const step = pixelSize + gap;
  const rawH = 7 * pixelSize + 6 * gap;
  const pad = pixelSize >= 3 ? 3 : 2;
  const boxW = Math.ceil(pixelSize + pad * 2);
  const boxH = Math.ceil(rawH + pad * 2);

  return (
    <motion.svg
      width={boxW}
      height={boxH}
      viewBox={`${-pad} ${-pad} ${boxW} ${boxH}`}
      className="pixel-colon-svg"
      style={{ margin: `${-pad}px ${-pad + 1}px` }}
      animate={{ opacity: pulse ? 0.95 : 0.34 }}
      transition={{ duration: 0.25, ease: "easeInOut" }}
    >
      <rect x={0} y={2 * step} width={pixelSize} height={pixelSize} rx={pixelSize * 0.2} className="px-lit" />
      <rect x={0} y={4 * step} width={pixelSize} height={pixelSize} rx={pixelSize * 0.2} className="px-lit" />
    </motion.svg>
  );
};

const PixelMiniText: React.FC<{
  text: string;
  pixelSize?: number;
  className?: string;
}> = ({ text, pixelSize = 1.5, className = "px-date-lit" }) => {
  const gap = 0.5;
  const step = pixelSize + gap;
  const charGap = Math.max(1.5, pixelSize * 1.2);
  const rawH = 5 * pixelSize + 4 * gap;

  const chars = text.toUpperCase().split("");
  let cursorX = 0;
  const rects: Array<{ x: number; y: number; key: string }> = [];

  chars.forEach((ch, idx) => {
    const grid = MINI_3X5[ch] ?? MINI_3X5[" "];
    const cols = grid[0].length;
    grid.forEach((row, r) => {
      for (let c = 0; c < cols; c++) {
        if (row[c] === "1") {
          rects.push({
            x: cursorX + c * step,
            y: r * step,
            key: `${idx}-${r}-${c}`,
          });
        }
      }
    });
    cursorX += cols * step - gap + charGap;
  });

  const rawW = Math.max(1, cursorX - charGap);
  const pad = 1;
  const boxW = Math.ceil(rawW + pad * 2);
  const boxH = Math.ceil(rawH + pad * 2);

  return (
    <svg
      width={boxW}
      height={boxH}
      viewBox={`${-pad} ${-pad} ${boxW} ${boxH}`}
      className="pixel-date-svg"
      aria-label={text}
    >
      {rects.map((r) => (
        <rect
          key={r.key}
          x={r.x}
          y={r.y}
          width={pixelSize}
          height={pixelSize}
          rx={0.25}
          className={className}
        />
      ))}
    </svg>
  );
};

interface TextFlipDigitProps {
  value: string;
  accent?: boolean;
}

const TextFlipDigit: React.FC<TextFlipDigitProps> = ({ value, accent = false }) => (
  <span className={`text-digit-slot ${accent ? "is-accent" : ""}`}>
    <AnimatePresence mode="popLayout" initial={false}>
      <motion.span
        key={value}
        className="text-digit-char"
        initial={{ y: 6, opacity: 0 }}
        animate={{ y: 0, opacity: 1 }}
        exit={{ y: -6, opacity: 0 }}
        transition={{ duration: 0.18, ease: [0.22, 1, 0.36, 1] }}
      >
        {value}
      </motion.span>
    </AnimatePresence>
  </span>
);

interface PixelClockProps {
  date: Date;
  locale: AppLocale;
  colorPreset: ClockColorPreset;
  clockStyle?: ClockStyle;
  stacked?: boolean;
  /** Ultra-compact time-only mode designed to sit cleanly beside Spotify */
  mini?: boolean;
}

export const PixelClock: React.FC<PixelClockProps> = ({
  date,
  locale,
  colorPreset,
  clockStyle = "pixel",
  stacked = false,
  mini = false,
}) => {
  const palette = CLOCK_PALETTES[colorPreset] ?? CLOCK_PALETTES.ice;
  const rawHours = date.getHours();
  const is12h = locale === "en";
  const displayHour = is12h ? rawHours % 12 || 12 : rawHours;
  const ampm = rawHours >= 12 ? "PM" : "AM";

  const hh = displayHour.toString().padStart(2, "0");
  const mm = date.getMinutes().toString().padStart(2, "0");
  const ss = date.getSeconds().toString().padStart(2, "0");
  const pulse = date.getSeconds() % 2 === 0;

  const dayStr = DAYS[locale][date.getDay()];
  const monthStr = MONTHS[locale][date.getMonth()];
  const dateLabel =
    locale === "en"
      ? `${dayStr} ${monthStr} ${date.getDate()}`
      : `${dayStr} ${date.getDate()} ${monthStr}`;

  const pxSize = mini ? 1.5 : 2.0;
  const pxGap = mini ? 0.5 : 0.5;

  if (clockStyle !== "pixel") {
    return (
      <div
        className={`text-clock-wrap style-${clockStyle} ${stacked ? "is-stacked" : ""} ${mini ? "is-mini" : ""}`}
        style={
          {
            "--clock-main": palette.main,
            "--clock-accent": palette.accent,
            "--clock-glow": palette.glow,
          } as React.CSSProperties
        }
      >
        <div
          className="text-time-row"
          aria-label={`${hh}:${mm}:${ss}${is12h ? ` ${ampm}` : ""}`}
        >
          <TextFlipDigit value={hh[0]} />
          <TextFlipDigit value={hh[1]} />
          <span className={`text-colon ${pulse ? "is-lit" : ""}`}>:</span>
          <TextFlipDigit value={mm[0]} />
          <TextFlipDigit value={mm[1]} />
          <span className={`text-colon ${pulse ? "is-lit" : ""}`}>:</span>
          <TextFlipDigit value={ss[0]} accent />
          <TextFlipDigit value={ss[1]} accent />
          {is12h && <span className="text-ampm">{ampm}</span>}
        </div>

        {!mini && (
          <>
            {!stacked && <span className="pixel-divider" aria-hidden="true" />}
            <span className="text-date-label">{dateLabel}</span>
          </>
        )}
      </div>
    );
  }

  return (
    <div
      className={`pixel-clock-wrap ${stacked ? "is-stacked" : ""} ${mini ? "is-mini" : ""}`}
      style={
        {
          "--clock-main": palette.main,
          "--clock-accent": palette.accent,
          "--clock-glow": palette.glow,
        } as React.CSSProperties
      }
    >
      <div
        className="pixel-time-row"
        aria-label={`${hh}:${mm}:${ss}${is12h ? ` ${ampm}` : ""}`}
      >
        <PixelDigit value={hh[0]} pixelSize={pxSize} gap={pxGap} />
        <PixelDigit value={hh[1]} pixelSize={pxSize} gap={pxGap} />
        <PixelColon pulse={pulse} pixelSize={pxSize} gap={pxGap} />
        <PixelDigit value={mm[0]} pixelSize={pxSize} gap={pxGap} />
        <PixelDigit value={mm[1]} pixelSize={pxSize} gap={pxGap} />
        <PixelColon pulse={pulse} pixelSize={pxSize} gap={pxGap} />
        <PixelDigit value={ss[0]} accent pixelSize={pxSize} gap={pxGap} />
        <PixelDigit value={ss[1]} accent pixelSize={pxSize} gap={pxGap} />
        {is12h && (
          <span className="pixel-ampm">
            <PixelMiniText
              text={ampm}
              pixelSize={mini ? 1.0 : 1.25}
              className="px-ampm-lit"
            />
          </span>
        )}
      </div>

      {!mini && (
        <>
          {!stacked && <span className="pixel-divider" aria-hidden="true" />}
          <div className="pixel-date-wrap">
            <PixelMiniText text={dateLabel} pixelSize={stacked ? 1.4 : 1.45} />
          </div>
        </>
      )}
    </div>
  );
};

interface PixelCountdownProps {
  seconds: number;
  colorPreset: ClockColorPreset;
  clockStyle?: ClockStyle;
  running: boolean;
  size?: "hero" | "mini";
}

export const PixelCountdown: React.FC<PixelCountdownProps> = ({
  seconds,
  colorPreset,
  clockStyle = "pixel",
  running,
  size = "hero",
}) => {
  const palette = CLOCK_PALETTES[colorPreset] ?? CLOCK_PALETTES.ice;
  const safe = Math.max(0, Math.floor(seconds));
  const mm = Math.floor(safe / 60).toString().padStart(2, "0");
  const ss = (safe % 60).toString().padStart(2, "0");
  const pulse = running ? safe % 2 === 0 : true;
  const pxSize = size === "hero" ? 4.0 : 1.5;
  const pxGap = size === "hero" ? 1.0 : 0.5;

  if (clockStyle !== "pixel") {
    return (
      <div
        className={`text-clock-wrap text-countdown-wrap style-${clockStyle} ${size === "mini" ? "is-mini" : "is-hero"}`}
        style={
          {
            "--clock-main": palette.main,
            "--clock-accent": palette.accent,
            "--clock-glow": palette.glow,
          } as React.CSSProperties
        }
        aria-label={`${mm}:${ss}`}
      >
        <div className="text-time-row">
          <TextFlipDigit value={mm[0]} accent={size === "mini"} />
          <TextFlipDigit value={mm[1]} accent={size === "mini"} />
          <span className={`text-colon ${pulse ? "is-lit" : ""}`}>:</span>
          <TextFlipDigit value={ss[0]} accent />
          <TextFlipDigit value={ss[1]} accent />
        </div>
      </div>
    );
  }

  return (
    <div
      className={`pixel-clock-wrap pixel-countdown-wrap ${size === "mini" ? "is-mini" : "is-hero"}`}
      style={
        {
          "--clock-main": palette.main,
          "--clock-accent": palette.accent,
          "--clock-glow": palette.glow,
        } as React.CSSProperties
      }
      aria-label={`${mm}:${ss}`}
    >
      <div className="pixel-time-row">
        <PixelDigit value={mm[0]} pixelSize={pxSize} gap={pxGap} accent={size === "mini"} />
        <PixelDigit value={mm[1]} pixelSize={pxSize} gap={pxGap} accent={size === "mini"} />
        <PixelColon pulse={pulse} pixelSize={pxSize} gap={pxGap} />
        <PixelDigit value={ss[0]} pixelSize={pxSize} gap={pxGap} accent />
        <PixelDigit value={ss[1]} pixelSize={pxSize} gap={pxGap} accent />
      </div>
    </div>
  );
};
