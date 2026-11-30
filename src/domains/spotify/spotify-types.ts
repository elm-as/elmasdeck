export interface SpotifyStatus {
  clientIdSaved: boolean;
  connected: boolean;
  redirectUri: string;
}

export interface SpotifyTrack {
  id: string;
  uri: string;
  title: string;
  artists: string;
  album: string;
  coverUrl: string | null;
  durationMs: number;
}

export interface SpotifyPlayback {
  hasDevice: boolean;
  isPlaying: boolean;
  track: SpotifyTrack | null;
  progressMs: number;
  shuffle: boolean;
  repeat: SpotifyRepeatMode;
  volumePercent: number | null;
  deviceName: string | null;
}

export interface SpotifyCollection {
  id: string;
  uri: string;
  name: string;
  imageUrl: string | null;
  subtitle: string;
}

export interface SpotifyDevice {
  id: string;
  name: string;
  kind: string;
  isActive: boolean;
}

export type SpotifyRepeatMode = "off" | "track" | "context";

export type SpotifyLibraryTab = "liked" | "playlists" | "search" | "queue" | "devices";

export type SpotifyPlayerAction =
  | { type: "play" }
  | { type: "pause" }
  | { type: "next" }
  | { type: "previous" }
  | { type: "seek"; positionMs: number }
  | { type: "volume"; percent: number }
  | { type: "shuffle"; enabled: boolean }
  | { type: "repeat"; mode: SpotifyRepeatMode }
  | { type: "playContext"; uri: string }
  | { type: "playTrack"; uri: string }
  | { type: "queue"; uri: string }
  | { type: "transfer"; deviceId: string };
