import { invoke } from "@tauri-apps/api/core";
import type {
  SpotifyCollection,
  SpotifyDevice,
  SpotifyPlayback,
  SpotifyPlayerAction,
  SpotifyRepeatMode,
  SpotifyStatus,
  SpotifyTrack,
} from "./spotify-types";

export async function fetchSpotifyStatus(): Promise<SpotifyStatus> {
  return invoke<SpotifyStatus>("spotify_status");
}

/**
 * Opens the Spotify consent page and resolves once the user approved (or after a 3 min timeout).
 */
export async function connectSpotify(clientId: string): Promise<SpotifyStatus> {
  return invoke<SpotifyStatus>("spotify_connect", { clientId });
}

export async function disconnectSpotify(): Promise<SpotifyStatus> {
  return invoke<SpotifyStatus>("spotify_disconnect");
}

export async function fetchSpotifyPlayback(): Promise<SpotifyPlayback> {
  return invoke<SpotifyPlayback>("spotify_playback");
}

export async function sendSpotifyAction(action: SpotifyPlayerAction): Promise<void> {
  await invoke("spotify_player_action", { action });
}

export async function fetchSpotifyPlaylists(): Promise<SpotifyCollection[]> {
  return invoke<SpotifyCollection[]>("spotify_playlists");
}

export async function fetchSpotifySavedTracks(): Promise<SpotifyTrack[]> {
  return invoke<SpotifyTrack[]>("spotify_saved_tracks");
}

export async function searchSpotifyTracks(query: string): Promise<SpotifyTrack[]> {
  return invoke<SpotifyTrack[]>("spotify_search", { query });
}

export async function fetchSpotifyQueue(): Promise<SpotifyTrack[]> {
  return invoke<SpotifyTrack[]>("spotify_queue");
}

export async function fetchSpotifyDevices(): Promise<SpotifyDevice[]> {
  return invoke<SpotifyDevice[]>("spotify_devices");
}

/**
 * Formats milliseconds as m:ss (e.g. 185000 → "3:05").
 */
export function formatTrackTime(ms: number): string {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000));
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}:${seconds.toString().padStart(2, "0")}`;
}

/**
 * Cycles repeat modes in Spotify's own order: off → context → track → off.
 */
export function nextRepeatMode(mode: SpotifyRepeatMode): SpotifyRepeatMode {
  if (mode === "off") return "context";
  if (mode === "context") return "track";
  return "off";
}

/**
 * Returns the playback state as it should look right after `action` succeeds,
 * so the UI reacts instantly instead of waiting for the next poll.
 */
export function applyOptimisticAction(
  playback: SpotifyPlayback,
  action: SpotifyPlayerAction,
): SpotifyPlayback {
  switch (action.type) {
    case "play":
      return { ...playback, isPlaying: true };
    case "pause":
      return { ...playback, isPlaying: false };
    case "seek":
      return { ...playback, progressMs: action.positionMs };
    case "volume":
      return { ...playback, volumePercent: action.percent };
    case "shuffle":
      return { ...playback, shuffle: action.enabled };
    case "repeat":
      return { ...playback, repeat: action.mode };
    default:
      return playback;
  }
}
