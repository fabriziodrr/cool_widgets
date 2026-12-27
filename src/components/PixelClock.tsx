import React from "react";
import { AnimatePresence, motion } from "framer-motion";
import { AppLocale, ClockColorPreset, ClockStyle } from "../types/media";

export interface ClockPalette {
  id: ClockColorPreset;
  main: string;
  accent: string;
  glow: string;
  swatch: string;
  rgb: [number, number, number];
  rgbSecondary: [number, number, number];
}

export const CLOCK_PALETTES: Record<ClockColorPreset, ClockPalette> = {
  ice: {
    id: "ice",
    main: "rgba(255, 255, 255, 0.96)",
    accent: "#7dd3fc",
    glow: "rgba(125, 211, 252, 0.55)",
    swatch: "#7dd3fc",
    rgb: [125, 211, 252],
    rgbSecondary: [56, 189, 248],
  },
  emerald: {
    id: "emerald",
    main: "rgba(240, 253, 244, 0.96)",
    accent: "#34d399",
    glow: "rgba(52, 211, 153, 0.55)",
    swatch: "#34d399",
    rgb: [52, 211, 153],
    rgbSecondary: [16, 185, 129],
  },
  amber: {
    id: "amber",
    main: "#fef3c7",
    accent: "#fb923c",
    glow: "rgba(251, 146, 60, 0.55)",
    swatch: "#fb923c",
    rgb: [251, 146, 60],
    rgbSecondary: [245, 158, 11],
  },
  rose: {
    id: "rose",
    main: "rgba(255, 241, 242, 0.96)",
    accent: "#fb7185",
    glow: "rgba(251, 113, 133, 0.55)",
    swatch: "#fb7185",
    rgb: [251, 113, 133],
    rgbSecondary: [244, 63, 94],
  },
  violet: {
    id: "violet",
    main: "rgba(245, 243, 255, 0.96)",
    accent: "#c084fc",
    glow: "rgba(192, 132, 252, 0.55)",
    swatch: "#c084fc",
    rgb: [192, 132, 252],
    rgbSecondary: [168, 85, 247],
  },
  mono: {
    id: "mono",
    main: "rgba(255, 255, 255, 0.96)",
    accent: "rgba(255, 255, 255, 0.72)",
    glow: "rgba(255, 255, 255, 0.35)",
    swatch: "#e5e7eb",
    rgb: [229, 231, 235],
    rgbSecondary: [186, 192, 204],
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
  round?: boolean;
}

const PixelDigit: React.FC<PixelDigitProps> = ({
  value,
  accent = false,
  pixelSize = 2.0,
  gap = 0.5,
  round = false,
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
              const cls = lit ? (accent ? "px-lit-accent" : "px-lit") : "px-dim";
              if (round) {
                return (
                  <circle
                    key={`${rIdx}-${cIdx}`}
                    cx={cIdx * step + pixelSize / 2}
                    cy={rIdx * step + pixelSize / 2}
                    r={pixelSize * 0.48}
                    className={cls}
                  />
                );
              }
              return (
                <rect
                  key={`${rIdx}-${cIdx}`}
                  x={cIdx * step}
                  y={rIdx * step}
                  width={pixelSize}
                  height={pixelSize}
                  rx={pixelSize * 0.2}
                  className={cls}
                />
              );
            })
          )}
        </motion.svg>
      </AnimatePresence>
    </div>
  );
};

const PixelColon: React.FC<{
  pulse: boolean;
  pixelSize?: number;
  gap?: number;
  round?: boolean;
}> = ({ pulse, pixelSize = 2.0, gap = 0.5, round = false }) => {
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
      {round ? (
        <>
          <circle cx={pixelSize / 2} cy={2 * step + pixelSize / 2} r={pixelSize * 0.48} className="px-lit" />
          <circle cx={pixelSize / 2} cy={4 * step + pixelSize / 2} r={pixelSize * 0.48} className="px-lit" />
        </>
      ) : (
        <>
          <rect x={0} y={2 * step} width={pixelSize} height={pixelSize} rx={pixelSize * 0.2} className="px-lit" />
          <rect x={0} y={4 * step} width={pixelSize} height={pixelSize} rx={pixelSize * 0.2} className="px-lit" />
        </>
      )}
    </motion.svg>
  );
};

// Authentic 7-segment display bitmask: [A(top), B(tr), C(br), D(bot), E(bl), F(tl), G(mid)]
const SEGMENTS_7: Record<string, [number, number, number, number, number, number, number]> = {
  "0": [1, 1, 1, 1, 1, 1, 0],
  "1": [0, 1, 1, 0, 0, 0, 0],
  "2": [1, 1, 0, 1, 1, 0, 1],
  "3": [1, 1, 1, 1, 0, 0, 1],
  "4": [0, 1, 1, 0, 0, 1, 1],
  "5": [1, 0, 1, 1, 0, 1, 1],
  "6": [1, 0, 1, 1, 1, 1, 1],
  "7": [1, 1, 1, 0, 0, 0, 0],
  "8": [1, 1, 1, 1, 1, 1, 1],
  "9": [1, 1, 1, 1, 0, 1, 1],
};

// Chamfered polygon paths in a 12x20 coordinate space
const SEG_PATHS = [
  "M 2.3 1 L 9.7 1 L 8.5 2.6 L 3.5 2.6 Z", // A (top)
  "M 10.6 1.8 L 10.6 9.1 L 9.1 8.1 L 9.1 3.1 Z", // B (top-right)
  "M 10.6 10.9 L 10.6 18.2 L 9.1 16.9 L 9.1 11.9 Z", // C (bottom-right)
  "M 2.3 19 L 9.7 19 L 8.5 17.4 L 3.5 17.4 Z", // D (bottom)
  "M 1.4 10.9 L 1.4 18.2 L 2.9 16.9 L 2.9 11.9 Z", // E (bottom-left)
  "M 1.4 1.8 L 1.4 9.1 L 2.9 8.1 L 2.9 3.1 Z", // F (top-left)
  "M 2.3 10 L 3.5 9.1 L 8.5 9.1 L 9.7 10 L 8.5 10.9 L 3.5 10.9 Z", // G (middle)
];

const SegmentDigit: React.FC<{ value: string; accent?: boolean; height?: number }> = ({
  value,
  accent = false,
  height = 17,
}) => {
  const width = Math.round(height * 0.62);
  const mask = SEGMENTS_7[value] ?? SEGMENTS_7["0"];

  return (
    <svg
      width={width}
      height={height}
      viewBox="0 0 12 20"
      className={`seg-digit-svg ${accent ? "is-accent" : ""}`}
      aria-hidden="true"
    >
      {SEG_PATHS.map((d, i) => (
        <path
          key={i}
          d={d}
          className={mask[i] ? (accent ? "px-lit-accent" : "px-lit") : "px-dim"}
        />
      ))}
    </svg>
  );
};

const SegmentColon: React.FC<{ pulse: boolean; height?: number }> = ({
  pulse,
  height = 17,
}) => {
  const width = Math.max(4, Math.round(height * 0.24));
  return (
    <motion.svg
      width={width}
      height={height}
      viewBox="0 0 4 20"
      className="seg-colon-svg"
      animate={{ opacity: pulse ? 0.95 : 0.3 }}
      transition={{ duration: 0.25, ease: "easeInOut" }}
    >
      <rect x="1.1" y="5.8" width="1.8" height="2.2" rx="0.5" className="px-lit" />
      <rect x="1.1" y="12" width="1.8" height="2.2" rx="0.5" className="px-lit" />
    </motion.svg>
  );
};

const PixelMiniText: React.FC<{
  text: string;
  pixelSize?: number;
  className?: string;
  round?: boolean;
}> = ({ text, pixelSize = 1.5, className = "px-date-lit", round = false }) => {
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
      {rects.map((r) =>
        round ? (
          <circle
            key={r.key}
            cx={r.x + pixelSize / 2}
            cy={r.y + pixelSize / 2}
            r={pixelSize * 0.48}
            className={className}
          />
        ) : (
          <rect
            key={r.key}
            x={r.x}
            y={r.y}
            width={pixelSize}
            height={pixelSize}
            rx={0.25}
            className={className}
          />
        )
      )}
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
  const isMatrix = clockStyle === "pixel" || clockStyle === "dots";
  const roundDots = clockStyle === "dots";

  if (clockStyle === "segment") {
    const segH = mini ? 13 : 18;
    return (
      <div
        className={`pixel-clock-wrap seg-clock-wrap ${stacked ? "is-stacked" : ""} ${mini ? "is-mini" : ""}`}
        style={
          {
            "--clock-main": palette.main,
            "--clock-accent": palette.accent,
            "--clock-glow": palette.glow,
          } as React.CSSProperties
        }
      >
        <div
          className="seg-time-row"
          aria-label={`${hh}:${mm}:${ss}${is12h ? ` ${ampm}` : ""}`}
        >
          <SegmentDigit value={hh[0]} height={segH} />
          <SegmentDigit value={hh[1]} height={segH} />
          <SegmentColon pulse={pulse} height={segH} />
          <SegmentDigit value={mm[0]} height={segH} />
          <SegmentDigit value={mm[1]} height={segH} />
          <SegmentColon pulse={pulse} height={segH} />
          <SegmentDigit value={ss[0]} accent height={segH} />
          <SegmentDigit value={ss[1]} accent height={segH} />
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

  if (!isMatrix) {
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
        <PixelDigit value={hh[0]} pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelDigit value={hh[1]} pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelColon pulse={pulse} pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelDigit value={mm[0]} pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelDigit value={mm[1]} pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelColon pulse={pulse} pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelDigit value={ss[0]} accent pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelDigit value={ss[1]} accent pixelSize={pxSize} gap={pxGap} round={roundDots} />
        {is12h && (
          <span className="pixel-ampm">
            <PixelMiniText
              text={ampm}
              pixelSize={mini ? 1.0 : 1.25}
              className="px-ampm-lit"
              round={roundDots}
            />
          </span>
        )}
      </div>

      {!mini && (
        <>
          {!stacked && <span className="pixel-divider" aria-hidden="true" />}
          <div className="pixel-date-wrap">
            <PixelMiniText text={dateLabel} pixelSize={stacked ? 1.4 : 1.45} round={roundDots} />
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
  const isMatrix = clockStyle === "pixel" || clockStyle === "dots";
  const roundDots = clockStyle === "dots";

  if (clockStyle === "segment") {
    const segH = size === "hero" ? 36 : 13;
    return (
      <div
        className={`pixel-clock-wrap seg-clock-wrap pixel-countdown-wrap ${size === "mini" ? "is-mini" : "is-hero"}`}
        style={
          {
            "--clock-main": palette.main,
            "--clock-accent": palette.accent,
            "--clock-glow": palette.glow,
          } as React.CSSProperties
        }
        aria-label={`${mm}:${ss}`}
      >
        <div className="seg-time-row">
          <SegmentDigit value={mm[0]} height={segH} accent={size === "mini"} />
          <SegmentDigit value={mm[1]} height={segH} accent={size === "mini"} />
          <SegmentColon pulse={pulse} height={segH} />
          <SegmentDigit value={ss[0]} height={segH} accent />
          <SegmentDigit value={ss[1]} height={segH} accent />
        </div>
      </div>
    );
  }

  if (!isMatrix) {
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
        <PixelDigit value={mm[0]} pixelSize={pxSize} gap={pxGap} accent={size === "mini"} round={roundDots} />
        <PixelDigit value={mm[1]} pixelSize={pxSize} gap={pxGap} accent={size === "mini"} round={roundDots} />
        <PixelColon pulse={pulse} pixelSize={pxSize} gap={pxGap} round={roundDots} />
        <PixelDigit value={ss[0]} pixelSize={pxSize} gap={pxGap} accent round={roundDots} />
        <PixelDigit value={ss[1]} pixelSize={pxSize} gap={pxGap} accent round={roundDots} />
      </div>
    </div>
  );
};
