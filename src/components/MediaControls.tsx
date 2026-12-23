import React from "react";
import { Pause, Play, SkipBack, SkipForward } from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import { AppLocale } from "../types/media";

interface MediaControlsProps {
  locale: AppLocale;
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
  locale,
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
  const t = TRANSLATIONS[locale].media;

  return (
    <div className="media-controls">
      <button
        type="button"
        className="ctrl-btn ctrl-secondary ctrl-prev"
        disabled={!canPrevious}
        onClick={(e) => {
          e.stopPropagation();
          onPrevious();
        }}
        title={t.prevTrack}
      >
        <SkipBack size={17} fill="currentColor" strokeWidth={1.8} />
      </button>

      <button
        type="button"
        className="ctrl-btn ctrl-primary"
        disabled={!canPlayPause}
        style={{
          background: `rgb(${r}, ${g}, ${b})`,
        }}
        onClick={(e) => {
          e.stopPropagation();
          onPlayPause();
        }}
        title={isPlaying ? t.pause : t.play}
      >
        {isPlaying ? (
          <Pause size={16} fill="currentColor" strokeWidth={2} />
        ) : (
          <Play
            size={16}
            fill="currentColor"
            strokeWidth={2}
            style={{ marginLeft: "2px" }}
          />
        )}
      </button>

      <button
        type="button"
        className="ctrl-btn ctrl-secondary ctrl-next"
        disabled={!canNext}
        onClick={(e) => {
          e.stopPropagation();
          onNext();
        }}
        title={t.nextTrack}
      >
        <SkipForward size={17} fill="currentColor" strokeWidth={1.8} />
      </button>
    </div>
  );
};
