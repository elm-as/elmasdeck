import { fetchNowPlaying, type NowPlayingInfo } from "./media-service";

const POLL_INTERVAL_MS = 3500;

/**
 * Polls the Windows media session (SMTC) so the mini player works even without Spotify API access.
 */
export class SystemMediaSession {
  info = $state<NowPlayingInfo | null>(null);

  #timer: ReturnType<typeof setInterval> | null = null;
  #pollSeq = 0;
  #active = false;

  start(): void {
    this.stop();
    this.#active = true;
    const seq = this.#pollSeq;
    void this.refresh(seq);
    if (this.#timer !== null) {
      clearInterval(this.#timer);
      this.#timer = null;
    }
    this.#timer = setInterval(() => void this.refresh(), POLL_INTERVAL_MS);
  }

  stop(): void {
    this.#active = false;
    this.#pollSeq += 1;
    if (this.#timer !== null) clearInterval(this.#timer);
    this.#timer = null;
  }

  async refresh(expectedSeq = this.#pollSeq): Promise<void> {
    if (!this.#active || expectedSeq !== this.#pollSeq) return;
    try {
      const info = await fetchNowPlaying();
      if (!this.#active || expectedSeq !== this.#pollSeq) return;
      this.info = info;
    } catch {
      // SMTC can be briefly unavailable (no session, PowerShell busy): keep the last value.
    }
  }
}
