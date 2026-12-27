import React from "react";

interface AudioVisualizerProps {
  levels: number[];
  isPlaying: boolean;
  color: [number, number, number];
  secondaryColor: [number, number, number];
  size?: "sm" | "md";
}

// Gentle resting wave contour when paused
const PAUSED_SCALES = [0.18, 0.25, 0.32, 0.32, 0.25, 0.18];

function mixChannel(a: number, b: number, t: number): number {
  return Math.round(a + (b - a) * t);
}

export const AudioVisualizer: React.FC<AudioVisualizerProps> = ({
  levels,
  isPlaying,
  color,
  secondaryColor,
  size = "sm",
}) => {
  const maxHeight = size === "sm" ? 16 : 22;
  const barWidth = size === "sm" ? 2.4 : 3.0;
  const gap = size === "sm" ? 2.2 : 2.6;

  const hasLiveSignal = levels.some((v) => v > 0.04);

  // Map 5 WASAPI frequency bands into a 6-bar center-weighted acoustic wave profile
  const b0 = levels[0] ?? 0;
  const b1 = levels[1] ?? 0;
  const b2 = levels[2] ?? 0;
  const b3 = levels[3] ?? 0;
  const b4 = levels[4] ?? 0;

  const barLevels = [
    b0 * 0.74,
    (b0 * 0.35 + b1 * 0.65) * 0.94,
    (b1 * 0.38 + b2 * 0.62) * 1.06,
    (b2 * 0.52 + b3 * 0.48) * 1.04,
    (b3 * 0.64 + b4 * 0.36) * 0.92,
    b4 * 0.74,
  ];

  return (
    <div
      className={`visualizer ${isPlaying ? "is-playing" : "is-paused"}`}
      style={{
        height: `${maxHeight}px`,
        gap: `${gap}px`,
      }}
      aria-hidden="true"
    >
      {barLevels.map((rawLevel, idx) => {
        const t = idx / (barLevels.length - 1);
        const r = mixChannel(color[0], secondaryColor[0], t);
        const g = mixChannel(color[1], secondaryColor[1], t);
        const b = mixChannel(color[2], secondaryColor[2], t);
        const hiR = Math.min(255, r + 38);
        const hiG = Math.min(255, g + 38);
        const hiB = Math.min(255, b + 38);

        const clamped = Math.max(0.16, Math.min(1, rawLevel));
        const scaleY = isPlaying
          ? hasLiveSignal
            ? clamped
            : 0.45
          : PAUSED_SCALES[idx];

        const glowAlpha = isPlaying
          ? (hasLiveSignal ? 0.26 + clamped * 0.42 : 0.42).toFixed(2)
          : "0";
        const glowRadius = hasLiveSignal ? Math.round(4 + clamped * 5) : 6;

        return (
          <span
            key={idx}
            className={`visualizer-bar ${
              isPlaying && !hasLiveSignal ? `visualizer-fallback-${idx}` : ""
            }`}
            style={{
              width: `${barWidth}px`,
              transform:
                hasLiveSignal || !isPlaying ? `scaleY(${scaleY.toFixed(3)})` : undefined,
              background: `linear-gradient(180deg, rgb(${r}, ${g}, ${b}) 0%, rgb(${hiR}, ${hiG}, ${hiB}) 50%, rgb(${r}, ${g}, ${b}) 100%)`,
              boxShadow: isPlaying
                ? `0 0 ${glowRadius}px rgba(${r}, ${g}, ${b}, ${glowAlpha})`
                : "none",
              opacity: isPlaying ? 0.96 : 0.42,
            }}
          />
        );
      })}
    </div>
  );
};
