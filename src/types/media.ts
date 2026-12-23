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
  state: "enter" | "leave" | "sending" | "sent" | "error";
  count: number;
  names: string[];
  message?: string | null;
  installed: boolean;
}

export interface ClipboardEntry {
  id: number;
  text: string;
  preview: string;
  charCount: number;
  copiedAtMs: number;
}

export type PillTheme = "glass" | "solid";
export type PillPosition = "left" | "center" | "right";
export type AppLocale = "it" | "en";
export type ClockColorPreset = "ice" | "emerald" | "amber" | "rose" | "violet" | "mono";

export type IslandMode =
  | "idle"
  | "idle-hover"
  | "compact"
  | "announce"
  | "expanded"
  | "notification"
  | "quickshare"
  | "settings"
  | "clipboard";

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
