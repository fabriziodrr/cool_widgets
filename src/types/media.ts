export interface MediaState {
  hasSession: boolean;
  isPlaying: boolean;
  isSpotify: boolean;
  sourceApp: string;
  title: string;
  artist: string;
  album: string;
  artworkDataUrl: string | null;
  accentColor: [number, number, number];
  accentSecondary: [number, number, number];
  positionSecs: number;
  durationSecs: number;
  updatedAtMs: number;
  canPlayPause: boolean;
  canNext: boolean;
  canPrevious: boolean;
  trackId: string;
}

export interface AppNotification {
  id: number;
  appName: string;
  appKey: string;
  appId: string;
  title: string;
  body: string;
  appIconDataUrl?: string | null;
  contactImageDataUrl?: string | null;
  accentColor: [number, number, number];
  arrivalMs: number;
}

export interface QuickShareDragPayload {
  state: "enter" | "leave" | "sending" | "sent" | "parked" | "error";
  target?: "quickshare" | "mta" | "nearby" | "shelf";
  count: number;
  names: string[];
  message?: string | null;
  installed: boolean;
}

export interface MtaDropFilesPayload {
  paths: string[];
  names: string[];
}

export interface ShelfItem {
  id: number;
  path: string;
  name: string;
  ext: string;
  isDir: boolean;
  sizeBytes: number;
  addedAtMs: number;
}

export interface DevPortEntry {
  port: number;
  pid: number;
  processName: string;
  label: string;
  address: string;
}

export interface MtaDevice {
  id: string;
  bleAddress: number;
  senderId: string;
  name: string;
  brand: string;
  brandKey: string;
  supports5ghz: boolean;
  rssi: number;
  lastSeenMs: number;
}

export interface MtaTransferState {
  status:
    | "idle"
    | "preparing"
    | "starting_ap"
    | "connecting_ble"
    | "waiting_accept"
    | "transferring"
    | "done"
    | "rejected"
    | "error"
    | "cancelled";
  deviceName: string;
  fileCount: number;
  fileName: string;
  bytesSent: number;
  totalBytes: number;
  progress: number;
  message: string;
}

export interface MtaCapabilities {
  supported: boolean;
  scanning: boolean;
  platform: string;
  note: string;
}

export interface ClipboardEntry {
  id: number;
  text: string;
  preview: string;
  charCount: number;
  copiedAtMs: number;
}

export interface VolumeState {
  level: number;
  muted: boolean;
}

export interface PrivacyStatus {
  micActive: boolean;
  camActive: boolean;
  micApp?: string | null;
  camApp?: string | null;
}

export type PillTheme = "glass" | "solid";
export type PillPosition = "left" | "center" | "right";
export type AppLocale = "it" | "en";
export type ClockColorPreset = "ice" | "emerald" | "amber" | "rose" | "violet" | "mono";
export type ClockStyle = "pixel" | "dots" | "segment" | "minimal" | "mono" | "serif" | "thin";
export type UiFontPreset =
  | "system"
  | "inter"
  | "grotesk"
  | "rounded"
  | "mono"
  | "serif"
  | "condensed";

export const UI_FONT_STACKS: Record<UiFontPreset, string> = {
  system:
    '"SF Pro Display", "Segoe UI Variable Display", "Segoe UI", -apple-system, BlinkMacSystemFont, sans-serif',
  inter: '"Inter", "Segoe UI Variable Text", "Segoe UI", sans-serif',
  grotesk: '"Space Grotesk", "Bahnschrift", "Segoe UI", sans-serif',
  rounded: '"Outfit", "Segoe UI Variable Display", "Trebuchet MS", sans-serif',
  mono: '"JetBrains Mono", "Cascadia Code", "Consolas", monospace',
  serif: '"Newsreader", "Georgia", "Cambria", serif',
  condensed: '"Barlow Condensed", "Bahnschrift Condensed", "Segoe UI", sans-serif',
};
export type LiquidGlassMaterial = "clear" | "tinted";
export type LiquidGlassBendMode = "edge" | "radial" | "bezel";

export interface LiquidGlassSettings {
  liveDesktop: boolean;
  material: LiquidGlassMaterial;
  bendMode: LiquidGlassBendMode;
  edgeScale: number;
  tintColor: string;
  tint: number;
  blur: number;
  saturation: number;
  frostMix: number;
  frostEdge: number;
  refraction: number;
  bendDepth: number;
  bendCurve: number;
  dispersion: number;
  magnify: number;
  zoom: number;
  clearBlur: number;
  clearBlurEdge: number;
  light: number;
  rim: number;
  rimWidth: number;
  rimShine: number;
  bevel: number;
  fresnel: number;
  inner: number;
  reflection: number;
  caustic: number;
  mirror: number;
  cursorLight: boolean;
  borderColor: string;
  borderAlpha: number;
  borderWidth: number;
  outlineColor: string;
  outlineAlpha: number;
  outlineWidth: number;
  shadow: number;
  shadowSoftness: number;
  shadowOffset: number;
  shadowFlush: boolean;
  swell: boolean;
}

export const DEFAULT_LIQUID_GLASS: LiquidGlassSettings = {
  liveDesktop: true,
  material: "clear",
  bendMode: "edge",
  edgeScale: 48,
  tintColor: "#0e1118",
  tint: 0.44,
  blur: 6.5,
  saturation: 1.55,
  frostMix: 0.85,
  frostEdge: 0.75,
  refraction: 1.25,
  bendDepth: 0.55,
  bendCurve: 3.2,
  dispersion: 0.22,
  magnify: 0.0,
  zoom: 1.0,
  clearBlur: 0.3,
  clearBlurEdge: 1.8,
  light: 0.8,
  rim: 0.38,
  rimWidth: 0.35,
  rimShine: 0.0,
  bevel: 0.75,
  fresnel: 0.35,
  inner: 0.55,
  reflection: 0.45,
  caustic: 0.25,
  mirror: 0.8,
  cursorLight: true,
  borderColor: "#ffffff",
  borderAlpha: 0.0,
  borderWidth: 0.5,
  outlineColor: "#000000",
  outlineAlpha: 0.14,
  outlineWidth: 0.4,
  shadow: 0.8,
  shadowSoftness: 1.15,
  shadowOffset: 0.7,
  shadowFlush: false,
  swell: false,
};

export const LIQUID_GLASS_PRESETS: Record<
  "liquid" | "crystal" | "frosted" | "tinted",
  Partial<LiquidGlassSettings>
> = {
  liquid: {
    ...DEFAULT_LIQUID_GLASS,
  },
  crystal: {
    material: "clear",
    bendMode: "edge",
    edgeScale: 46,
    tintColor: "#0b0e16",
    tint: 0.2,
    blur: 1.5,
    saturation: 1.75,
    frostMix: 0.5,
    frostEdge: 0.55,
    refraction: 1.7,
    bendDepth: 0.65,
    bendCurve: 2.8,
    dispersion: 0.38,
    magnify: 0.0,
    zoom: 1.0,
    clearBlur: 0.25,
    clearBlurEdge: 1.8,
    light: 0.85,
    rim: 0.45,
    rimWidth: 0.35,
    rimShine: 0.0,
    bevel: 0.8,
    fresnel: 0.45,
    inner: 0.6,
    reflection: 0.55,
    caustic: 0.35,
    mirror: 1.05,
    borderAlpha: 0.0,
    borderWidth: 0.5,
    outlineAlpha: 0.16,
  },
  frosted: {
    material: "clear",
    bendMode: "edge",
    edgeScale: 48,
    tintColor: "#141821",
    tint: 0.56,
    blur: 11,
    saturation: 1.5,
    frostMix: 1.0,
    frostEdge: 1.0,
    refraction: 0.9,
    bendDepth: 0.45,
    bendCurve: 4.0,
    dispersion: 0.08,
    magnify: 0.0,
    light: 0.45,
    rim: 0.28,
    rimWidth: 0.3,
    rimShine: 0.0,
    bevel: 0.65,
    fresnel: 0.25,
    inner: 0.3,
    reflection: 0.3,
    caustic: 0.12,
    mirror: 0.4,
    borderAlpha: 0.06,
    borderWidth: 0.5,
    outlineAlpha: 0.16,
  },
  tinted: {
    material: "tinted",
    bendMode: "edge",
    edgeScale: 48,
    tintColor: "#10141e",
    tint: 0.85,
    blur: 2,
    saturation: 1.2,
    refraction: 0.9,
    bendDepth: 0.5,
    bendCurve: 3.2,
    dispersion: 0.12,
    magnify: 0.0,
    light: 0.75,
    rim: 0.35,
    rimWidth: 0.35,
    rimShine: 0.0,
    bevel: 0.75,
    fresnel: 0.35,
    inner: 0.5,
    reflection: 0.4,
    caustic: 0.22,
    borderAlpha: 0.0,
    borderWidth: 0.5,
    outlineAlpha: 0.16,
    shadow: 0.85,
  },
};

export type IslandMode =
  | "idle"
  | "idle-hover"
  | "compact"
  | "announce"
  | "expanded"
  | "notification"
  | "quickshare"
  | "settings"
  | "clipboard"
  | "volume"
  | "timer"
  | "shelf"
  | "ports"
  | "mta";

export const DEFAULT_MEDIA_STATE: MediaState = {
  hasSession: false,
  isPlaying: false,
  isSpotify: false,
  sourceApp: "",
  title: "",
  artist: "",
  album: "",
  artworkDataUrl: null,
  accentColor: [30, 215, 96],
  accentSecondary: [16, 185, 129],
  positionSecs: 0,
  durationSecs: 0,
  updatedAtMs: Date.now(),
  canPlayPause: false,
  canNext: false,
  canPrevious: false,
  trackId: "",
};
