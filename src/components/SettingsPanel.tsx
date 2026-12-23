import React from "react";
import {
  Bell,
  BellOff,
  Check,
  Clock,
  Globe,
  Layers,
  MonitorOff,
  MoveHorizontal,
  Palette,
  Power,
  Sparkles,
} from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import {
  AppLocale,
  ClockColorPreset,
  ClockStyle,
  PillPosition,
  PillTheme,
} from "../types/media";
import { CLOCK_PALETTE_LIST } from "./PixelClock";

interface SettingsPanelProps {
  locale: AppLocale;
  theme: PillTheme;
  clockStyle: ClockStyle;
  clockColor: ClockColorPreset;
  position: PillPosition;
  notifDurationSecs: number;
  suppressWindowsBanners: boolean;
  autoHideFullscreen: boolean;
  autostart: boolean;
  onLocaleChange: (next: AppLocale) => void;
  onThemeChange: (next: PillTheme) => void;
  onClockStyleChange: (next: ClockStyle) => void;
  onClockColorChange: (next: ClockColorPreset) => void;
  onPositionChange: (next: PillPosition) => void;
  onNotifDurationChange: (secs: number) => void;
  onSuppressWindowsBannersChange: (enabled: boolean) => void;
  onAutoHideChange: (enabled: boolean) => void;
  onAutostartChange: (enabled: boolean) => void;
  onTestNotification: () => void;
  onClose: () => void;
}

export const SettingsPanel: React.FC<SettingsPanelProps> = ({
  locale,
  theme,
  clockStyle,
  clockColor,
  position,
  notifDurationSecs,
  suppressWindowsBanners,
  autoHideFullscreen,
  autostart,
  onLocaleChange,
  onThemeChange,
  onClockStyleChange,
  onClockColorChange,
  onPositionChange,
  onNotifDurationChange,
  onSuppressWindowsBannersChange,
  onAutoHideChange,
  onAutostartChange,
  onTestNotification,
  onClose,
}) => {
  const t = TRANSLATIONS[locale].settings;

  return (
    <div
      className="view-settings"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div className="settings-header">
        <span className="settings-heading">{t.title}</span>
        <button
          type="button"
          className="settings-close-btn"
          onClick={onClose}
          title={t.closeTitle}
        >
          <Check size={12} strokeWidth={2.6} />
          <span>{t.done}</span>
        </button>
      </div>

      <div className="settings-body">
        {/* Appearance group */}
        <div className="settings-group">
          <div className="settings-group-title">{t.sectionAppearance}</div>
          <div className="settings-card">
            <div className="settings-row">
              <div className="settings-label-wrap">
                <Globe size={12} className="settings-row-ico" />
                <span className="settings-label">{t.language}</span>
              </div>
              <div className="segmented-control">
                <button
                  type="button"
                  className={`seg-btn ${locale === "it" ? "active" : ""}`}
                  onClick={() => onLocaleChange("it")}
                >
                  Italiano
                </button>
                <button
                  type="button"
                  className={`seg-btn ${locale === "en" ? "active" : ""}`}
                  onClick={() => onLocaleChange("en")}
                >
                  English
                </button>
              </div>
            </div>

            <div className="settings-row">
              <div className="settings-label-wrap">
                <Sparkles size={12} className="settings-row-ico" />
                <span className="settings-label">{t.theme}</span>
              </div>
              <div className="segmented-control">
                <button
                  type="button"
                  className={`seg-btn ${theme === "glass" ? "active" : ""}`}
                  onClick={() => onThemeChange("glass")}
                >
                  <Sparkles size={10} />
                  <span>{t.themeGlass}</span>
                </button>
                <button
                  type="button"
                  className={`seg-btn ${theme === "solid" ? "active" : ""}`}
                  onClick={() => onThemeChange("solid")}
                >
                  <Layers size={10} />
                  <span>{t.themeSolid}</span>
                </button>
              </div>
            </div>

            <div className="settings-row">
              <div className="settings-label-wrap">
                <Clock size={12} className="settings-row-ico" />
                <span className="settings-label">{t.clockStyle}</span>
              </div>
              <div className="segmented-control">
                <button
                  type="button"
                  className={`seg-btn ${clockStyle === "pixel" ? "active" : ""}`}
                  onClick={() => onClockStyleChange("pixel")}
                >
                  {t.clockStylePixel}
                </button>
                <button
                  type="button"
                  className={`seg-btn ${clockStyle === "minimal" ? "active" : ""}`}
                  onClick={() => onClockStyleChange("minimal")}
                >
                  {t.clockStyleMinimal}
                </button>
                <button
                  type="button"
                  className={`seg-btn ${clockStyle === "mono" ? "active" : ""}`}
                  onClick={() => onClockStyleChange("mono")}
                >
                  {t.clockStyleMono}
                </button>
              </div>
            </div>

            <div className="settings-row">
              <div className="settings-label-wrap">
                <Palette size={12} className="settings-row-ico" />
                <span className="settings-label">{t.clockColor}</span>
              </div>
              <div className="color-swatch-row">
                {CLOCK_PALETTE_LIST.map((p) => (
                  <button
                    key={p.id}
                    type="button"
                    className={`color-swatch ${clockColor === p.id ? "active" : ""}`}
                    style={{ background: p.swatch }}
                    onClick={() => onClockColorChange(p.id)}
                    title={p.id}
                    aria-label={p.id}
                  />
                ))}
              </div>
            </div>

            <div className="settings-row">
              <div className="settings-label-wrap">
                <MoveHorizontal size={12} className="settings-row-ico" />
                <span className="settings-label">{t.position}</span>
              </div>
              <div className="segmented-control">
                <button
                  type="button"
                  className={`seg-btn ${position === "left" ? "active" : ""}`}
                  onClick={() => onPositionChange("left")}
                >
                  {t.posLeft}
                </button>
                <button
                  type="button"
                  className={`seg-btn ${position === "center" ? "active" : ""}`}
                  onClick={() => onPositionChange("center")}
                >
                  {t.posCenter}
                </button>
                <button
                  type="button"
                  className={`seg-btn ${position === "right" ? "active" : ""}`}
                  onClick={() => onPositionChange("right")}
                >
                  {t.posRight}
                </button>
              </div>
            </div>
          </div>
        </div>

        {/* Behavior group */}
        <div className="settings-group">
          <div className="settings-group-title">{t.sectionBehavior}</div>
          <div className="settings-card">
            <div className="settings-row">
              <div className="settings-label-wrap">
                <Bell size={12} className="settings-row-ico" />
                <span className="settings-label">{t.notifDuration}</span>
              </div>
              <div className="settings-slider-group">
                <input
                  type="range"
                  min={2}
                  max={12}
                  step={1}
                  value={notifDurationSecs}
                  onChange={(e) => onNotifDurationChange(Number(e.target.value))}
                  className="settings-slider"
                  aria-label={t.notifDuration}
                />
                <span className="settings-value-badge">{notifDurationSecs}s</span>
                <button
                  type="button"
                  className="settings-test-link"
                  onClick={onTestNotification}
                  title={t.testNotifTitle}
                >
                  {t.testNotif}
                </button>
              </div>
            </div>

            <div className="settings-row">
              <div className="settings-label-wrap">
                <BellOff size={12} className="settings-row-ico" />
                <span className="settings-label">{t.suppressWinBanners}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={suppressWindowsBanners}
                className={`toggle-switch ${suppressWindowsBanners ? "on" : ""}`}
                onClick={() =>
                  onSuppressWindowsBannersChange(!suppressWindowsBanners)
                }
              >
                <span className="toggle-thumb" />
              </button>
            </div>

            <div className="settings-row">
              <div className="settings-label-wrap">
                <MonitorOff size={12} className="settings-row-ico" />
                <span className="settings-label">{t.autoHideFullscreen}</span>
              </div>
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

            <div className="settings-row">
              <div className="settings-label-wrap">
                <Power size={12} className="settings-row-ico" />
                <span className="settings-label">{t.autostart}</span>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={autostart}
                className={`toggle-switch ${autostart ? "on" : ""}`}
                onClick={() => onAutostartChange(!autostart)}
              >
                <span className="toggle-thumb" />
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
