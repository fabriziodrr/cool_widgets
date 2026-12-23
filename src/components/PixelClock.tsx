import React from "react";
import { AnimatePresence, motion } from "framer-motion";

// Authentic 5x7 dot-matrix bitmap font for digits 0-9
const DIGIT_5X7: Record<string, string[]> = {
  "0": [
    "01110",
    "10001",
    "10011",
    "10101",
    "11001",
    "10001",
    "01110",
  ],
  "1": [
    "00100",
    "01100",
    "00100",
    "00100",
    "00100",
    "00100",
    "01110",
  ],
  "2": [
    "01110",
    "10001",
    "00001",
    "00110",
    "01000",
    "10000",
    "11111",
  ],
  "3": [
    "01110",
    "10001",
    "00001",
    "00110",
    "00001",
    "10001",
    "01110",
  ],
  "4": [
    "00010",
    "00110",
    "01010",
    "10010",
    "11111",
    "00010",
    "00010",
  ],
  "5": [
    "11111",
    "10000",
    "11110",
    "00001",
    "00001",
    "10001",
    "01110",
  ],
  "6": [
    "00110",
    "01000",
    "10000",
    "11110",
    "10001",
    "10001",
    "01110",
  ],
  "7": [
    "11111",
    "00001",
    "00010",
    "00100",
    "01000",
    "01000",
    "01000",
  ],
  "8": [
    "01110",
    "10001",
    "10001",
    "01110",
    "10001",
    "10001",
    "01110",
  ],
  "9": [
    "01110",
    "10001",
    "10001",
    "01111",
    "00001",
    "00010",
    "01100",
  ],
};

// Crisp 3x5 micro-pixel font for retro date display (e.g. "MER 23 DIC")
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
  I: ["111", "010", "010", "010", "111"],
  L: ["100", "100", "100", "100", "111"],
  M: ["101", "111", "111", "101", "101"],
  N: ["110", "101", "101", "101", "101"],
  O: ["010", "101", "101", "101", "010"],
  P: ["110", "101", "110", "100", "100"],
  R: ["110", "101", "110", "101", "101"],
  S: ["011", "100", "010", "001", "110"],
  T: ["111", "010", "010", "010", "010"],
  U: ["101", "101", "101", "101", "111"],
  V: ["101", "101", "101", "101", "010"],
  " ": ["00", "00", "00", "00", "00"],
};

const DAYS_IT = ["DOM", "LUN", "MAR", "MER", "GIO", "VEN", "SAB"];
const MONTHS_IT = [
  "GEN",
  "FEB",
  "MAR",
  "APR",
  "MAG",
  "GIU",
  "LUG",
  "AGO",
  "SET",
  "OTT",
  "NOV",
  "DIC",
];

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
  const gap = 0.65;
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
          initial={{ y: 7, opacity: 0, filter: "blur(1.2px)" }}
          animate={{ y: 0, opacity: 1, filter: "blur(0px)" }}
          exit={{ y: -7, opacity: 0, filter: "blur(1.2px)" }}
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
                  rx={0.45}
                  className={
                    lit
                      ? accent
                        ? "px-lit-accent"
                        : "px-lit"
                      : "px-dim"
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
  const gap = 0.65;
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
      <rect x={0} y={2 * step} width={pixelSize} height={pixelSize} rx={0.45} className="px-lit" />
      <rect x={0} y={4 * step} width={pixelSize} height={pixelSize} rx={0.45} className="px-lit" />
    </motion.svg>
  );
};

const PixelMiniText: React.FC<{ text: string; pixelSize?: number }> = ({
  text,
  pixelSize = 1.55,
}) => {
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
          className="px-date-lit"
        />
      ))}
    </svg>
  );
};

interface PixelClockProps {
  date: Date;
  stacked?: boolean;
}

export const PixelClock: React.FC<PixelClockProps> = ({ date, stacked = false }) => {
  const hh = date.getHours().toString().padStart(2, "0");
  const mm = date.getMinutes().toString().padStart(2, "0");
  const ss = date.getSeconds().toString().padStart(2, "0");
  const pulse = date.getSeconds() % 2 === 0;

  const dateLabel = `${DAYS_IT[date.getDay()]} ${date.getDate()} ${MONTHS_IT[date.getMonth()]}`;

  return (
    <div className={`pixel-clock-wrap ${stacked ? "is-stacked" : ""}`}>
      <div className="pixel-time-row" aria-label={`${hh}:${mm}:${ss}`}>
        <PixelDigit value={hh[0]} />
        <PixelDigit value={hh[1]} />
        <PixelColon pulse={pulse} />
        <PixelDigit value={mm[0]} />
        <PixelDigit value={mm[1]} />
        <PixelColon pulse={pulse} />
        <PixelDigit value={ss[0]} accent />
        <PixelDigit value={ss[1]} accent />
      </div>

      {!stacked && <span className="pixel-divider" aria-hidden="true" />}

      <div className="pixel-date-wrap">
        <PixelMiniText text={dateLabel} pixelSize={stacked ? 1.45 : 1.5} />
      </div>
    </div>
  );
};
