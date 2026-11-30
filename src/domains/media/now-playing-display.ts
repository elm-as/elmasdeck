import type { NowPlayingInfo } from "./media-service";
import type { SpotifyPlayback } from "../spotify/spotify-types";

export interface NowPlayingDisplay {
  active: boolean;
  title: string;
  artist: string;
  coverUrl: string | null;
  isPlaying: boolean;
}

const IDLE_DISPLAY: NowPlayingDisplay = {
  active: false,
  title: "",
  artist: "",
  coverUrl: null,
  isPlaying: false,
};

/**
 * Picks what the mini player shows: live Spotify API playback when connected,
 * otherwise the Windows media session (any app), otherwise an idle state.
 */
export function resolveNowPlayingDisplay(
  playback: SpotifyPlayback | null,
  system: NowPlayingInfo | null,
): NowPlayingDisplay {
  if (playback?.track) {
    return {
      active: true,
      title: playback.track.title,
      artist: playback.track.artists,
      coverUrl: playback.track.coverUrl,
      isPlaying: playback.isPlaying,
    };
  }
  if (system?.active) {
    return {
      active: true,
      title: system.title,
      artist: system.artist,
      coverUrl: system.thumbnail,
      isPlaying: system.status === "Playing",
    };
  }
  return IDLE_DISPLAY;
}

export interface FloatPlayerState {
  x: number;
  y: number;
  minimized: boolean;
}

const FLOAT_STORAGE_KEY = "elmasdeck.spotify-float.v1";

/**
 * Borne les coordonnées du mini lecteur flottant dans la fenêtre visible.
 */
export function clampFloatCoords(
  coords: { x: number; y: number },
  minimized: boolean,
): { x: number; y: number } {
  if (typeof window === "undefined") return coords;
  const maxW = minimized ? 196 : 256;
  const maxH = minimized ? 44 : 114;
  return {
    x: Math.max(12, Math.min(window.innerWidth - maxW - 12, coords.x)),
    y: Math.max(54, Math.min(window.innerHeight - maxH - 12, coords.y)),
  };
}

/**
 * Charge la position et l'état replié du mini lecteur Spotify depuis `localStorage`.
 */
export function loadFloatPlayerState(): FloatPlayerState {
  const fallback = { x: 256, y: typeof window !== "undefined" ? window.innerHeight - 124 : 680 };
  if (typeof localStorage === "undefined") return { ...fallback, minimized: false };
  try {
    const raw = localStorage.getItem(FLOAT_STORAGE_KEY);
    if (!raw) return { ...clampFloatCoords(fallback, false), minimized: false };
    const parsed = JSON.parse(raw) as Partial<FloatPlayerState>;
    const minimized = Boolean(parsed.minimized);
    const coords =
      typeof parsed.x === "number" && typeof parsed.y === "number"
        ? clampFloatCoords({ x: parsed.x, y: parsed.y }, minimized)
        : clampFloatCoords(fallback, minimized);
    return { ...coords, minimized };
  } catch {
    return { ...clampFloatCoords(fallback, false), minimized: false };
  }
}

/**
 * Persiste la position et l'état replié du mini lecteur Spotify dans `localStorage`.
 */
export function saveFloatPlayerState(state: FloatPlayerState): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(FLOAT_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Quota ou stockage privé : aucune erreur bloquante.
  }
}
