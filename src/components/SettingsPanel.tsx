import React from "react";
import { Bell, Check, Layers, Settings, Sparkles } from "lucide-react";
import { PillPosition, PillTheme } from "../types/media";

interface SettingsPanelProps {
  theme: PillTheme;
  position: PillPosition;
  notifDurationSecs: number;
  autoHideFullscreen: boolean;
  onThemeChange: (next: PillTheme) => void;
  onPositionChange: (next: PillPosition) => void;
  onNotifDurationChange: (secs: number) => void;
  onAutoHideChange: (enabled: boolean) => void;
  onTestNotification: () => void;
  onClose: () => void;
}

export const SettingsPanel: React.FC<SettingsPanelProps> = ({
  theme,
  position,
  notifDurationSecs,
  autoHideFullscreen,
  onThemeChange,
  onPositionChange,
  onNotifDurationChange,
  onAutoHideChange,
  onTestNotification,
  onClose,
}) => {
  return (
    <div
      className="view-settings"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div className="settings-header">
        <div className="settings-title-wrap">
          <Settings size={14} />
          <span>Impostazioni</span>
        </div>
        <button
          type="button"
          className="settings-close-btn"
          onClick={onClose}
          title="Chiudi impostazioni (Esc)"
        >
          <Check size={12} strokeWidth={2.6} />
          <span>Fatto</span>
        </button>
      </div>

      <div className="settings-rows">
        {/* Theme */}
        <div className="settings-row">
          <span className="settings-label">Tema</span>
          <div className="segmented-control">
            <button
              type="button"
              className={`seg-btn ${theme === "glass" ? "active" : ""}`}
              onClick={() => onThemeChange("glass")}
            >
              <Sparkles size={11} />
              <span>Glass</span>
            </button>
            <button
              type="button"
              className={`seg-btn ${theme === "solid" ? "active" : ""}`}
              onClick={() => onThemeChange("solid")}
            >
              <Layers size={11} />
              <span>Solido</span>
            </button>
          </div>
        </div>

        {/* Base Position */}
        <div className="settings-row">
          <span className="settings-label">Posizione base</span>
          <div className="segmented-control">
            <button
              type="button"
              className={`seg-btn ${position === "left" ? "active" : ""}`}
              onClick={() => onPositionChange("left")}
            >
              Sinistra
            </button>
            <button
              type="button"
              className={`seg-btn ${position === "center" ? "active" : ""}`}
              onClick={() => onPositionChange("center")}
            >
              Centro
            </button>
            <button
              type="button"
              className={`seg-btn ${position === "right" ? "active" : ""}`}
              onClick={() => onPositionChange("right")}
            >
              Destra
            </button>
          </div>
        </div>

        {/* Notification Auto-Dismiss Duration */}
        <div className="settings-row">
          <span className="settings-label">Durata notifiche</span>
          <div className="settings-slider-group">
            <input
              type="range"
              min={2}
              max={12}
              step={1}
              value={notifDurationSecs}
              onChange={(e) => onNotifDurationChange(Number(e.target.value))}
              className="settings-slider"
              aria-label="Durata notifiche in secondi"
            />
            <span className="settings-value-badge">{notifDurationSecs}s</span>
            <button
              type="button"
              className="settings-test-btn"
              onClick={onTestNotification}
              title="Invia notifica di prova"
            >
              <Bell size={11} />
              <span>Prova</span>
            </button>
          </div>
        </div>

        {/* Fullscreen Auto-Hide */}
        <div className="settings-row">
          <span className="settings-label">Nascondi in Fullscreen</span>
          <button
            type="button"
            role="switch"
            aria-checked={autoHideFullscreen}
            className={`toggle-switch ${autoHideFullscreen ? "on" : ""}`}
            onClick={() => onAutoHideChange(!autoHideFullscreen)}
          >
            <span className="toggle-thumb" />
          </button>
        </div>
      </div>
    </div>
  );
};
