import React from "react";
import { motion } from "framer-motion";
import { Pause, Play, SkipBack, SkipForward } from "lucide-react";

interface MediaControlsProps {
  isPlaying: boolean;
  canPlayPause: boolean;
  canNext: boolean;
  canPrevious: boolean;
  accentColor: [number, number, number];
  onPlayPause: () => void;
  onNext: () => void;
  onPrevious: () => void;
}

export const MediaControls: React.FC<MediaControlsProps> = ({
  isPlaying,
  canPlayPause,
  canNext,
  canPrevious,
  accentColor,
  onPlayPause,
  onNext,
  onPrevious,
}) => {
  const [r, g, b] = accentColor;

  return (
    <div className="media-controls">
      <motion.button
        type="button"
        className="ctrl-btn ctrl-secondary"
        disabled={!canPrevious}
        whileHover={{ scale: 1.1 }}
        whileTap={{ scale: 0.9 }}
        onClick={(e) => {
          e.stopPropagation();
          onPrevious();
        }}
        title="Traccia precedente"
      >
        <SkipBack size={16} fill="currentColor" strokeWidth={1.8} />
      </motion.button>

      <motion.button
        type="button"
        className="ctrl-btn ctrl-primary"
        disabled={!canPlayPause}
        whileHover={{ scale: 1.08 }}
        whileTap={{ scale: 0.92 }}
        style={{
          background: `linear-gradient(135deg, rgba(${r}, ${g}, ${b}, 0.95), rgba(${r}, ${g}, ${b}, 0.78))`,
          boxShadow: `0 3px 10px rgba(0, 0, 0, 0.3), inset 0 1px 0 rgba(255,255,255,0.4)`,
        }}
        onClick={(e) => {
          e.stopPropagation();
          onPlayPause();
        }}
        title={isPlaying ? "Pausa" : "Riproduci"}
      >
        {isPlaying ? (
          <Pause size={17} fill="currentColor" strokeWidth={2} />
        ) : (
          <Play
            size={17}
            fill="currentColor"
            strokeWidth={2}
            style={{ marginLeft: "2px" }}
          />
        )}
      </motion.button>

      <motion.button
        type="button"
        className="ctrl-btn ctrl-secondary"
        disabled={!canNext}
        whileHover={{ scale: 1.1 }}
        whileTap={{ scale: 0.9 }}
        onClick={(e) => {
          e.stopPropagation();
          onNext();
        }}
        title="Traccia successiva"
      >
        <SkipForward size={16} fill="currentColor" strokeWidth={1.8} />
      </motion.button>
    </div>
  );
};
