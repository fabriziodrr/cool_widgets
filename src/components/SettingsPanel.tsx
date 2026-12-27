import React, { useCallback, useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Bell,
  BellOff,
  Check,
  Clock,
  Droplets,
  Globe,
  Layers,
  MonitorOff,
  MoveHorizontal,
  Palette,
  Play,
  Power,
  RotateCcw,
  Sparkles,
  Type,
} from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import {
  AppLocale,
  ClockColorPreset,
  ClockStyle,
  LIQUID_GLASS_PRESETS,
  LiquidGlassBendMode,
  LiquidGlassMaterial,
  LiquidGlassSettings,
  PillPosition,
  PillTheme,
  UI_FONT_STACKS,
  UiFontPreset,
} from "../types/media";
import { AudioVisualizer } from "./AudioVisualizer";
import { CLOCK_PALETTES, CLOCK_PALETTE_LIST, PixelClock } from "./PixelClock";

const GLASS_TINT_SWATCHES = [
  "#141822",
  "#ffffff",
  "#0f1d38",
  "#0c261f",
  "#2a1020",
  "#281c0c",
];

interface SettingsPanelProps {
  locale: AppLocale;
  platform?: string;
  theme: PillTheme;
  clockStyle: ClockStyle;
  uiFont: UiFontPreset;
  clockColor: ClockColorPreset;
  position: PillPosition;
  notifDurationSecs: number;
  suppressWindowsBanners: boolean;
  autoHideFullscreen: boolean;
  autostart: boolean;
  liquidGlass: LiquidGlassSettings;
  onLocaleChange: (next: AppLocale) => void;
  onThemeChange: (next: PillTheme) => void;
  onClockStyleChange: (next: ClockStyle) => void;
  onUiFontChange: (next: UiFontPreset) => void;
  onClockColorChange: (next: ClockColorPreset) => void;
  onPositionChange: (next: PillPosition) => void;
  onNotifDurationChange: (secs: number) => void;
  onSuppressWindowsBannersChange: (enabled: boolean) => void;
  onAutoHideChange: (enabled: boolean) => void;
  onAutostartChange: (enabled: boolean) => void;
  onLiquidGlassChange: (patch: Partial<LiquidGlassSettings>) => void;
  onLiquidGlassReset: () => void;
  onTestNotification: () => void;
  onClose: () => void;
}

interface SliderRowProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  format?: (v: number) => string;
  onChange: (v: number) => void;
}

const SliderRow: React.FC<SliderRowProps> = ({
  label,
  value,
  min,
  max,
  step,
  format,
  onChange,
}) => (
  <div className="settings-row">
    <span className="settings-label">{label}</span>
    <div className="settings-slider-group">
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
        className="settings-slider"
        aria-label={label}
      />
      <span className="settings-value-badge is-wide">
        {format ? format(value) : value.toFixed(2)}
      </span>
    </div>
  </div>
);

interface ToggleRowProps {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}

const ToggleRow: React.FC<ToggleRowProps> = ({ label, hint, checked, onChange }) => (
  <div className="settings-row">
    <div className="lg-label-stack">
      <span className="settings-label">{label}</span>
      {hint && <span className="lg-sub-hint">{hint}</span>}
    </div>
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      className={`toggle-switch ${checked ? "on" : ""}`}
      onClick={() => onChange(!checked)}
    >
      <span className="toggle-thumb" />
    </button>
  </div>
);

export const SettingsPanel: React.FC<SettingsPanelProps> = ({
  locale,
  platform = "windows",
  theme,
  clockStyle,
  uiFont,
  clockColor,
  position,
  notifDurationSecs,
  suppressWindowsBanners,
  autoHideFullscreen,
  autostart,
  liquidGlass,
  onLocaleChange,
  onThemeChange,
  onClockStyleChange,
  onUiFontChange,
  onClockColorChange,
  onPositionChange,
  onNotifDurationChange,
  onSuppressWindowsBannersChange,
  onAutoHideChange,
  onAutostartChange,
  onLiquidGlassChange,
  onLiquidGlassReset,
  onTestNotification,
  onClose,
}) => {
  const t = TRANSLATIONS[locale].settings;
  const activePalette = CLOCK_PALETTES[clockColor] ?? CLOCK_PALETTES.ice;
  const [ar, ag, ab] = activePalette.rgb;
  const [tab, setTab] = useState<"general" | "glass">("general");
  const [previewNow, setPreviewNow] = useState(() => new Date());
  const [activePreview, setActivePreview] = useState<
    "clockStyle" | "uiFont" | "clockColor" | null
  >(null);
  const previewTimerRef = useRef<number | null>(null);

  const showPreview = useCallback(
    (kind: "clockStyle" | "uiFont" | "clockColor") => {
      setPreviewNow(new Date());
      setActivePreview(kind);
      if (previewTimerRef.current) {
        window.clearTimeout(previewTimerRef.current);
      }
      previewTimerRef.current = window.setTimeout(() => {
        setActivePreview(null);
        previewTimerRef.current = null;
      }, 3600);
    },
    []
  );

  useEffect(() => {
    return () => {
      if (previewTimerRef.current) {
        window.clearTimeout(previewTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    if (tab !== "general") {
      setActivePreview(null);
      if (previewTimerRef.current) {
        window.clearTimeout(previewTimerRef.current);
        previewTimerRef.current = null;
      }
    }
  }, [tab]);

  useEffect(() => {
    if (activePreview !== "clockStyle" && activePreview !== "clockColor") return;
    const id = window.setInterval(() => setPreviewNow(new Date()), 1000);
    return () => window.clearInterval(id);
  }, [activePreview]);

  const pct = (v: number) => `${Math.round(v * 100)}%`;
  const px1 = (v: number) => `${v.toFixed(1)}px`;
  const mult = (v: number) => `${v.toFixed(2)}×`;

  return (
    <div
      className="view-settings"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div className="settings-header">
        <div className="settings-header-left">
          <div className="settings-tabs">
            <button
              type="button"
              className={`settings-tab-btn ${tab === "general" ? "active" : ""}`}
              onClick={() => setTab("general")}
            >
              <span>{t.tabGeneral}</span>
            </button>
            <button
              type="button"
              className={`settings-tab-btn ${tab === "glass" ? "active" : ""}`}
              onClick={() => setTab("glass")}
            >
              <Droplets size={11} />
              <span>{t.tabLiquidGlass}</span>
            </button>
          </div>
        </div>

        <div className="settings-header-right">
          {tab === "glass" && (
            <button
              type="button"
              className="settings-reset-btn"
              onClick={onLiquidGlassReset}
              title={t.lgReset}
            >
              <RotateCcw size={10} />
              <span>{t.lgReset}</span>
            </button>
          )}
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
      </div>

      {tab === "general" ? (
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

              <div className="settings-row settings-row-stacked">
                <div className="settings-label-wrap">
                  <Clock size={12} className="settings-row-ico" />
                  <span className="settings-label">{t.clockStyle}</span>
                </div>
                <div className="settings-chip-grid">
                  {(
                    [
                      ["pixel", t.clockStylePixel],
                      ["dots", t.clockStyleDots],
                      ["segment", t.clockStyleSegment],
                      ["minimal", t.clockStyleMinimal],
                      ["mono", t.clockStyleMono],
                      ["serif", t.clockStyleSerif],
                      ["thin", t.clockStyleThin],
                    ] as [ClockStyle, string][]
                  ).map(([id, label]) => (
                    <button
                      key={id}
                      type="button"
                      className={`settings-chip ${clockStyle === id ? "active" : ""}`}
                      onClick={() => {
                        onClockStyleChange(id);
                        showPreview("clockStyle");
                      }}
                    >
                      {label}
                    </button>
                  ))}
                </div>
                <AnimatePresence initial={false}>
                  {activePreview === "clockStyle" && (
                    <motion.div
                      key="preview-clock-style"
                      className="settings-inline-preview"
                      initial={{ opacity: 0, height: 0 }}
                      animate={{ opacity: 1, height: "auto" }}
                      exit={{ opacity: 0, height: 0 }}
                      transition={{ duration: 0.2, ease: [0.22, 1, 0.36, 1] }}
                    >
                      <div className="settings-preview-pill">
                        <div className="settings-preview-clock">
                          <PixelClock
                            date={previewNow}
                            locale={locale}
                            colorPreset={clockColor}
                            clockStyle={clockStyle}
                          />
                        </div>
                      </div>
                    </motion.div>
                  )}
                </AnimatePresence>
              </div>

              <div className="settings-row settings-row-stacked">
                <div className="settings-label-wrap">
                  <Type size={12} className="settings-row-ico" />
                  <span className="settings-label">{t.uiFont}</span>
                </div>
                <div className="settings-chip-grid">
                  {(
                    [
                      ["system", t.fontSystem],
                      ["inter", t.fontInter],
                      ["grotesk", t.fontGrotesk],
                      ["rounded", t.fontRounded],
                      ["mono", t.fontMono],
                      ["serif", t.fontSerif],
                      ["condensed", t.fontCondensed],
                    ] as [UiFontPreset, string][]
                  ).map(([id, label]) => (
                    <button
                      key={id}
                      type="button"
                      className={`settings-chip ${uiFont === id ? "active" : ""}`}
                      style={{ fontFamily: UI_FONT_STACKS[id] }}
                      onClick={() => {
                        onUiFontChange(id);
                        showPreview("uiFont");
                      }}
                    >
                      {label}
                    </button>
                  ))}
                </div>
                <AnimatePresence initial={false}>
                  {activePreview === "uiFont" && (
                    <motion.div
                      key="preview-ui-font"
                      className="settings-inline-preview"
                      initial={{ opacity: 0, height: 0 }}
                      animate={{ opacity: 1, height: "auto" }}
                      exit={{ opacity: 0, height: 0 }}
                      transition={{ duration: 0.2, ease: [0.22, 1, 0.36, 1] }}
                    >
                      <div className="settings-preview-pill">
                        <div
                          className="settings-preview-text is-standalone"
                          style={{ fontFamily: UI_FONT_STACKS[uiFont] }}
                        >
                          <span className="settings-preview-title">
                            {t.previewSampleTitle}
                          </span>
                          <span className="settings-preview-sub">
                            {t.previewSampleSub}
                          </span>
                        </div>
                      </div>
                    </motion.div>
                  )}
                </AnimatePresence>
              </div>

              <div className="settings-row settings-row-stacked settings-row-compact-stack">
                <div className="settings-row-top">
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
                        onClick={() => {
                          onClockColorChange(p.id);
                          showPreview("clockColor");
                        }}
                        title={p.id}
                        aria-label={p.id}
                      />
                    ))}
                  </div>
                </div>
                <AnimatePresence initial={false}>
                  {activePreview === "clockColor" && (
                    <motion.div
                      key="preview-clock-color"
                      className="settings-inline-preview"
                      initial={{ opacity: 0, height: 0 }}
                      animate={{ opacity: 1, height: "auto" }}
                      exit={{ opacity: 0, height: 0 }}
                      transition={{ duration: 0.2, ease: [0.22, 1, 0.36, 1] }}
                    >
                      <div className="settings-preview-pill">
                        <div className="settings-preview-accent-row">
                          <PixelClock
                            date={previewNow}
                            locale={locale}
                            colorPreset={clockColor}
                            clockStyle={clockStyle}
                            mini
                          />
                          <span className="settings-preview-divider" aria-hidden="true" />
                          <AudioVisualizer
                            levels={[]}
                            isPlaying
                            color={activePalette.rgb}
                            secondaryColor={activePalette.rgbSecondary}
                            size="sm"
                          />
                          <span
                            className="settings-preview-play-btn"
                            style={{ background: `rgb(${ar}, ${ag}, ${ab})` }}
                            aria-hidden="true"
                          >
                            <Play size={10} fill="currentColor" strokeWidth={2.2} style={{ marginLeft: "1px" }} />
                          </span>
                        </div>
                      </div>
                    </motion.div>
                  )}
                </AnimatePresence>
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

              {platform === "windows" && (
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
              )}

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
                  <span className="settings-label">{t.autostartFor(platform)}</span>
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
      ) : (
        <div className="settings-body">
          {theme !== "glass" && (
            <div className="lg-hint-banner">
              <span>{t.lgSwitchToGlassHint}</span>
              <button
                type="button"
                className="lg-hint-btn"
                onClick={() => onThemeChange("glass")}
              >
                {t.themeGlass}
              </button>
            </div>
          )}

          {/* Presets & Desktop Source */}
          <div className="settings-group">
            <div className="settings-group-title">{t.lgSectionPresets}</div>
            <div className="settings-card">
              <div className="lg-preset-grid">
                {(
                  [
                    ["liquid", t.lgPresetLiquid],
                    ["crystal", t.lgPresetCrystal],
                    ["frosted", t.lgPresetFrosted],
                    ["tinted", t.lgPresetTinted],
                  ] as const
                ).map(([key, label]) => (
                  <button
                    key={key}
                    type="button"
                    className="lg-preset-btn"
                    onClick={() => {
                      if (theme !== "glass") onThemeChange("glass");
                      onLiquidGlassChange(LIQUID_GLASS_PRESETS[key]);
                    }}
                  >
                    {label}
                  </button>
                ))}
              </div>
              <ToggleRow
                label={t.lgLiveDesktop}
                hint={t.lgLiveDesktopHint}
                checked={liquidGlass.liveDesktop}
                onChange={(v) => onLiquidGlassChange({ liveDesktop: v })}
              />
            </div>
          </div>

          {/* Surface & Tint */}
          <div className="settings-group">
            <div className="settings-group-title">{t.lgSectionSurface}</div>
            <div className="settings-card">
              <div className="settings-row">
                <span className="settings-label">{t.lgMaterial}</span>
                <div className="segmented-control">
                  {(
                    [
                      ["clear", t.lgMaterialClear],
                      ["tinted", t.lgMaterialTinted],
                    ] as [LiquidGlassMaterial, string][]
                  ).map(([m, label]) => (
                    <button
                      key={m}
                      type="button"
                      className={`seg-btn ${liquidGlass.material === m ? "active" : ""}`}
                      onClick={() => onLiquidGlassChange({ material: m })}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="settings-row">
                <span className="settings-label">{t.lgTintColor}</span>
                <div className="lg-color-controls">
                  <div className="color-swatch-row">
                    {GLASS_TINT_SWATCHES.map((hex) => (
                      <button
                        key={hex}
                        type="button"
                        className={`color-swatch ${liquidGlass.tintColor.toLowerCase() === hex ? "active" : ""}`}
                        style={{ background: hex }}
                        onClick={() => onLiquidGlassChange({ tintColor: hex })}
                        aria-label={hex}
                      />
                    ))}
                  </div>
                  <input
                    type="color"
                    className="lg-color-picker"
                    value={liquidGlass.tintColor}
                    onChange={(e) => onLiquidGlassChange({ tintColor: e.target.value })}
                    aria-label={t.lgTintColor}
                  />
                </div>
              </div>

              <SliderRow
                label={t.lgTint}
                value={liquidGlass.tint}
                min={0}
                max={1}
                step={0.02}
                format={pct}
                onChange={(v) => onLiquidGlassChange({ tint: v })}
              />
              <SliderRow
                label={t.lgBlur}
                value={liquidGlass.blur}
                min={0}
                max={24}
                step={0.5}
                format={px1}
                onChange={(v) => onLiquidGlassChange({ blur: v })}
              />
              <SliderRow
                label={t.lgSaturation}
                value={liquidGlass.saturation}
                min={0}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ saturation: v })}
              />
              <SliderRow
                label={t.lgFrostMix}
                value={liquidGlass.frostMix}
                min={0}
                max={1}
                step={0.05}
                format={pct}
                onChange={(v) => onLiquidGlassChange({ frostMix: v })}
              />
              <SliderRow
                label={t.lgFrostEdge}
                value={liquidGlass.frostEdge}
                min={0}
                max={2}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ frostEdge: v })}
              />
            </div>
          </div>

          {/* Refraction & Lens Optics */}
          <div className="settings-group">
            <div className="settings-group-title">{t.lgSectionRefraction}</div>
            <div className="settings-card">
              <div className="settings-row">
                <span className="settings-label">{t.lgBendMode}</span>
                <div className="segmented-control">
                  {(
                    [
                      ["edge", t.lgBendEdge],
                      ["radial", t.lgBendRadial],
                      ["bezel", t.lgBendBezel],
                    ] as [LiquidGlassBendMode, string][]
                  ).map(([bm, label]) => (
                    <button
                      key={bm}
                      type="button"
                      className={`seg-btn ${liquidGlass.bendMode === bm ? "active" : ""}`}
                      onClick={() => onLiquidGlassChange({ bendMode: bm })}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>

              <SliderRow
                label={t.lgBendDepth}
                value={liquidGlass.bendDepth}
                min={0.05}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ bendDepth: v })}
              />
              <SliderRow
                label={t.lgBendCurve}
                value={liquidGlass.bendCurve}
                min={0.5}
                max={16}
                step={0.25}
                format={(v) => v.toFixed(1)}
                onChange={(v) => onLiquidGlassChange({ bendCurve: v })}
              />
              <SliderRow
                label={t.lgRefraction}
                value={liquidGlass.refraction}
                min={0}
                max={3.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ refraction: v })}
              />
              <SliderRow
                label={t.lgEdgeScale}
                value={liquidGlass.edgeScale}
                min={24}
                max={96}
                step={2}
                format={(v) => `${Math.round(v)}px`}
                onChange={(v) => onLiquidGlassChange({ edgeScale: v })}
              />
              <SliderRow
                label={t.lgDispersion}
                value={liquidGlass.dispersion}
                min={0}
                max={1.5}
                step={0.02}
                format={(v) => v.toFixed(2)}
                onChange={(v) => onLiquidGlassChange({ dispersion: v })}
              />
              <SliderRow
                label={t.lgMagnify}
                value={liquidGlass.magnify}
                min={0}
                max={1}
                step={0.02}
                format={pct}
                onChange={(v) => onLiquidGlassChange({ magnify: v })}
              />
              <SliderRow
                label={t.lgZoom}
                value={liquidGlass.zoom}
                min={0.8}
                max={1.5}
                step={0.02}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ zoom: v })}
              />
              <SliderRow
                label={t.lgClearBlur}
                value={liquidGlass.clearBlur}
                min={0}
                max={3}
                step={0.05}
                format={(v) => v.toFixed(2)}
                onChange={(v) => onLiquidGlassChange({ clearBlur: v })}
              />
              <SliderRow
                label={t.lgClearBlurEdge}
                value={liquidGlass.clearBlurEdge}
                min={0}
                max={5}
                step={0.1}
                format={(v) => v.toFixed(1)}
                onChange={(v) => onLiquidGlassChange({ clearBlurEdge: v })}
              />
            </div>
          </div>

          {/* Lighting & Reflections */}
          <div className="settings-group">
            <div className="settings-group-title">{t.lgSectionLighting}</div>
            <div className="settings-card">
              <SliderRow
                label={t.lgRimWidth}
                value={liquidGlass.rimWidth}
                min={0.05}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ rimWidth: v })}
              />
              <SliderRow
                label={t.lgRim}
                value={liquidGlass.rim}
                min={0}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ rim: v })}
              />
              <SliderRow
                label={t.lgBevel}
                value={liquidGlass.bevel}
                min={0.05}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ bevel: v })}
              />
              <SliderRow
                label={t.lgLight}
                value={liquidGlass.light}
                min={0}
                max={2}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ light: v })}
              />
              <SliderRow
                label={t.lgRimShine}
                value={liquidGlass.rimShine}
                min={0}
                max={1}
                step={0.05}
                format={pct}
                onChange={(v) => onLiquidGlassChange({ rimShine: v })}
              />
              <SliderRow
                label={t.lgFresnel}
                value={liquidGlass.fresnel}
                min={0}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ fresnel: v })}
              />
              <SliderRow
                label={t.lgInner}
                value={liquidGlass.inner}
                min={0}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ inner: v })}
              />
              <SliderRow
                label={t.lgReflection}
                value={liquidGlass.reflection}
                min={0}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ reflection: v })}
              />
              <SliderRow
                label={t.lgCaustic}
                value={liquidGlass.caustic}
                min={0}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ caustic: v })}
              />
              <SliderRow
                label={t.lgMirror}
                value={liquidGlass.mirror}
                min={0}
                max={2}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ mirror: v })}
              />
              <ToggleRow
                label={t.lgCursorLight}
                checked={liquidGlass.cursorLight}
                onChange={(v) => onLiquidGlassChange({ cursorLight: v })}
              />
              <ToggleRow
                label={t.lgSwell}
                checked={liquidGlass.swell}
                onChange={(v) => onLiquidGlassChange({ swell: v })}
              />
            </div>
          </div>

          {/* Border, Outline & Shadow */}
          <div className="settings-group">
            <div className="settings-group-title">{t.lgSectionBorderShadow}</div>
            <div className="settings-card">
              <div className="settings-row">
                <span className="settings-label">{t.lgBorderColor}</span>
                <input
                  type="color"
                  className="lg-color-picker"
                  value={liquidGlass.borderColor}
                  onChange={(e) => onLiquidGlassChange({ borderColor: e.target.value })}
                  aria-label={t.lgBorderColor}
                />
              </div>
              <SliderRow
                label={t.lgBorderAlpha}
                value={liquidGlass.borderAlpha}
                min={0}
                max={1}
                step={0.02}
                format={pct}
                onChange={(v) => onLiquidGlassChange({ borderAlpha: v })}
              />
              <SliderRow
                label={t.lgBorderWidth}
                value={liquidGlass.borderWidth}
                min={0}
                max={2.5}
                step={0.05}
                format={px1}
                onChange={(v) => onLiquidGlassChange({ borderWidth: v })}
              />
              <div className="settings-row">
                <span className="settings-label">{t.lgOutlineColor}</span>
                <input
                  type="color"
                  className="lg-color-picker"
                  value={liquidGlass.outlineColor}
                  onChange={(e) => onLiquidGlassChange({ outlineColor: e.target.value })}
                  aria-label={t.lgOutlineColor}
                />
              </div>
              <SliderRow
                label={t.lgOutlineAlpha}
                value={liquidGlass.outlineAlpha}
                min={0}
                max={1}
                step={0.02}
                format={pct}
                onChange={(v) => onLiquidGlassChange({ outlineAlpha: v })}
              />
              <SliderRow
                label={t.lgOutlineWidth}
                value={liquidGlass.outlineWidth}
                min={0}
                max={2}
                step={0.1}
                format={px1}
                onChange={(v) => onLiquidGlassChange({ outlineWidth: v })}
              />
              <SliderRow
                label={t.lgShadow}
                value={liquidGlass.shadow}
                min={0}
                max={2}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ shadow: v })}
              />
              <SliderRow
                label={t.lgShadowSoftness}
                value={liquidGlass.shadowSoftness}
                min={0.2}
                max={2.5}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ shadowSoftness: v })}
              />
              <SliderRow
                label={t.lgShadowOffset}
                value={liquidGlass.shadowOffset}
                min={0}
                max={2}
                step={0.05}
                format={mult}
                onChange={(v) => onLiquidGlassChange({ shadowOffset: v })}
              />
              <ToggleRow
                label={t.lgShadowFlush}
                checked={liquidGlass.shadowFlush}
                onChange={(v) => onLiquidGlassChange({ shadowFlush: v })}
              />
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
