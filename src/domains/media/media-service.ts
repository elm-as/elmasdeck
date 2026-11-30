import { invoke } from "@tauri-apps/api/core";

export type MediaAction = "play_pause" | "next" | "previous";

export interface NowPlayingInfo {
  active: boolean;
  title: string;
  artist: string;
  album: string;
  status: string;
  source: string;
  thumbnail: string | null;
}

/**
 * Fetches the currently playing track metadata via Windows SMTC.
 */
export async function fetchNowPlaying(): Promise<NowPlayingInfo> {
  return invoke<NowPlayingInfo>("fetch_now_playing");
}

/**
 * Sends a native OS media key event (controls Spotify Web or Desktop seamlessly).
 */
export async function sendMediaCommand(action: MediaAction): Promise<void> {
  await invoke("send_media_command", { action });
}

/**
 * Starts or pauses real-time Windows WASAPI loopback audio level capture.
 */
export async function setAudioSpectrumActive(active: boolean): Promise<void> {
  await invoke("set_audio_spectrum_active", { active });
}
