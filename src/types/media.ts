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
  target?: "quickshare" | "shelf";
  count: number;
  names: string[];
  message?: string | null;
  installed: boolean;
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
export type ClockStyle = "pixel" | "minimal" | "mono";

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
  | "ports";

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
