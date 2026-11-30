import {
  applyOptimisticAction,
  connectSpotify,
  disconnectSpotify,
  fetchSpotifyPlayback,
  fetchSpotifyStatus,
  sendSpotifyAction,
} from "./spotify-service";
import type { SpotifyPlayback, SpotifyPlayerAction, SpotifyStatus } from "./spotify-types";

const POLL_INTERVAL_MS = 3000;
const REFRESH_AFTER_ACTION_MS = 400;

function toMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/**
 * Owns the Spotify connection and live playback state. Created once by the app shell and
 * passed down explicitly to the components that display or control playback.
 */
export class SpotifySession {
  status = $state<SpotifyStatus | null>(null);
  playback = $state<SpotifyPlayback | null>(null);
  /** Local timestamp of the last playback fetch, used to interpolate the progress bar. */
  fetchedAt = $state(0);
  error = $state<string | null>(null);
  isConnecting = $state(false);

  #timer: ReturnType<typeof setInterval> | null = null;
  #active = false;
  #startSeq = 0;

  get isConnected(): boolean {
    return this.status?.connected === true;
  }

  async start(): Promise<void> {
    this.stop();
    const seq = ++this.#startSeq;
    this.#active = true;
    await this.refreshStatus();
    if (!this.#active || seq !== this.#startSeq) return;
    await this.refreshPlayback();
    if (!this.#active || seq !== this.#startSeq) return;
    if (this.#timer !== null) {
      clearInterval(this.#timer);
      this.#timer = null;
    }
    this.#timer = setInterval(() => void this.refreshPlayback(), POLL_INTERVAL_MS);
  }

  stop(): void {
    this.#startSeq += 1;
    this.#active = false;
    if (this.#timer !== null) clearInterval(this.#timer);
    this.#timer = null;
  }

  async refreshStatus(): Promise<void> {
    try {
      this.status = await fetchSpotifyStatus();
    } catch (err) {
      this.error = toMessage(err);
    }
  }

  async connect(clientId: string): Promise<void> {
    this.isConnecting = true;
    this.error = null;
    try {
      this.status = await connectSpotify(clientId);
      await this.refreshPlayback();
    } catch (err) {
      this.error = toMessage(err);
    } finally {
      this.isConnecting = false;
    }
  }

  async disconnect(): Promise<void> {
    try {
      this.status = await disconnectSpotify();
      this.playback = null;
    } catch (err) {
      this.error = toMessage(err);
    }
  }

  async refreshPlayback(): Promise<void> {
    if (!this.isConnected) return;
    try {
      this.playback = await fetchSpotifyPlayback();
      this.fetchedAt = Date.now();
      this.error = null;
    } catch (err) {
      this.error = toMessage(err);
    }
  }

  async run(action: SpotifyPlayerAction): Promise<void> {
    try {
      await sendSpotifyAction(action);
      if (this.playback) {
        this.playback = applyOptimisticAction(this.playback, action);
        this.fetchedAt = Date.now();
      }
      this.error = null;
      setTimeout(() => void this.refreshPlayback(), REFRESH_AFTER_ACTION_MS);
    } catch (err) {
      this.error = toMessage(err);
    }
  }

  async togglePlay(): Promise<void> {
    await this.run({ type: this.playback?.isPlaying ? "pause" : "play" });
  }
}
