import React from "react";
import { AnimatePresence, motion } from "framer-motion";
import { AppLocale, ClockColorPreset } from "../types/media";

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
}

const PixelDigit: React.FC<PixelDigitProps> = ({
  value,
  accent = false,
  pixelSize = 2.0,
}) => {
  const gap = pixelSize * 0.32;
  const step = pixelSize + gap;
  const width = 5 * pixelSize + 4 * gap;
  const height = 7 * pixelSize + 6 * gap;
  const matrix = DIGIT_5X7[value] ?? DIGIT_5X7["0"];

  return (
    <div
      className={`pixel-digit-slot ${accent ? "is-accent" : ""}`}
      style={{ width: `${width}px`, height: `${height}px` }}
    >
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.svg
          key={value}
          width={width}
          height={height}
          viewBox={`0 0 ${width} ${height}`}
          className="pixel-digit-svg"
          initial={{ y: 6, opacity: 0, filter: "blur(1px)" }}
          animate={{ y: 0, opacity: 1, filter: "blur(0px)" }}
          exit={{ y: -6, opacity: 0, filter: "blur(1px)" }}
          transition={{ type: "spring", stiffness: 520, damping: 32, mass: 0.65 }}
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
                  rx={pixelSize * 0.22}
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

const PixelColon: React.FC<{ pulse: boolean; pixelSize?: number }> = ({
  pulse,
  pixelSize = 2.0,
}) => {
  const gap = pixelSize * 0.32;
  const step = pixelSize + gap;
  const height = 7 * pixelSize + 6 * gap;

  return (
    <motion.svg
      width={pixelSize}
      height={height}
      viewBox={`0 0 ${pixelSize} ${height}`}
      className="pixel-colon-svg"
      animate={{ opacity: pulse ? 0.95 : 0.34 }}
      transition={{ duration: 0.25, ease: "easeInOut" }}
    >
      <rect x={0} y={2 * step} width={pixelSize} height={pixelSize} rx={pixelSize * 0.22} className="px-lit" />
      <rect x={0} y={4 * step} width={pixelSize} height={pixelSize} rx={pixelSize * 0.22} className="px-lit" />
    </motion.svg>
  );
};

const PixelMiniText: React.FC<{
  text: string;
  pixelSize?: number;
  className?: string;
}> = ({ text, pixelSize = 1.5, className = "px-date-lit" }) => {
  const gap = 0.45;
  const step = pixelSize + gap;
  const charGap = pixelSize * 1.15;
  const height = 5 * pixelSize + 4 * gap;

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

  const totalWidth = Math.max(1, cursorX - charGap);

  return (
    <svg
      width={totalWidth}
      height={height}
      viewBox={`0 0 ${totalWidth} ${height}`}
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
          rx={0.3}
          className={className}
        />
      ))}
    </svg>
  );
};

interface PixelClockProps {
  date: Date;
  locale: AppLocale;
  colorPreset: ClockColorPreset;
  stacked?: boolean;
  /** Ultra-compact time-only mode designed to sit cleanly beside Spotify */
  mini?: boolean;
}

export const PixelClock: React.FC<PixelClockProps> = ({
  date,
  locale,
  colorPreset,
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

  const pxSize = mini ? 1.45 : 2.0;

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
        <PixelDigit value={hh[0]} pixelSize={pxSize} />
        <PixelDigit value={hh[1]} pixelSize={pxSize} />
        <PixelColon pulse={pulse} pixelSize={pxSize} />
        <PixelDigit value={mm[0]} pixelSize={pxSize} />
        <PixelDigit value={mm[1]} pixelSize={pxSize} />
        <PixelColon pulse={pulse} pixelSize={pxSize} />
        <PixelDigit value={ss[0]} accent pixelSize={pxSize} />
        <PixelDigit value={ss[1]} accent pixelSize={pxSize} />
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
