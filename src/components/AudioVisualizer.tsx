import React from "react";

interface AudioVisualizerProps {
  levels: number[];
  isPlaying: boolean;
  color: [number, number, number];
  secondaryColor: [number, number, number];
  size?: "sm" | "md";
}

export const AudioVisualizer: React.FC<AudioVisualizerProps> = ({
  levels,
  isPlaying,
  color,
  secondaryColor,
  size = "sm",
}) => {
  const barCount = 5;
  const maxHeight = size === "sm" ? 15 : 22;
  const barWidth = size === "sm" ? 2.6 : 3.2;
  const gap = size === "sm" ? 2.2 : 2.8;

  const hasLiveSignal = levels.some((v) => v > 0.04);
  const c1 = `rgb(${color[0]}, ${color[1]}, ${color[2]})`;
  const c2 = `rgb(${secondaryColor[0]}, ${secondaryColor[1]}, ${secondaryColor[2]})`;

  return (
    <div
      className="visualizer"
      style={{
        height: `${maxHeight}px`,
        gap: `${gap}px`,
      }}
      aria-hidden="true"
    >
      {Array.from({ length: barCount }).map((_, idx) => {
        const rawLevel = levels[idx] ?? 0;
        const heightPct = isPlaying
          ? hasLiveSignal
            ? Math.max(18, Math.min(100, rawLevel * 100))
            : 32
          : 18;

        return (
          <span
            key={idx}
            className={`visualizer-bar ${
              isPlaying && !hasLiveSignal ? `visualizer-fallback-${idx}` : ""
            }`}
            style={{
              width: `${barWidth}px`,
              height: hasLiveSignal || !isPlaying ? `${heightPct}%` : undefined,
              background: `linear-gradient(180deg, ${c1} 0%, ${c2} 100%)`,
              boxShadow: isPlaying
                ? `0 0 8px rgba(${color[0]}, ${color[1]}, ${color[2]}, 0.55)`
                : "none",
              opacity: isPlaying ? 0.98 : 0.4,
            }}
          />
        );
      })}
    </div>
  );
};
