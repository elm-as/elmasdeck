import { isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { setAudioSpectrumActive } from "./media-service";

export type AudioLevels = readonly [number, number, number];

const AUDIO_LEVELS_EVENT = "media:audio-levels";
const SILENT_LEVELS: AudioLevels = [0, 0, 0];
const SIGNAL_THRESHOLD = 0.02;

/**
 * Streams real-time 3-band system audio levels (bass / mid / treble) from the
 * Rust WASAPI loopback analyzer so equalizers react to the actual music beat.
 */
export class AudioLevelsSession {
  levels = $state<AudioLevels>(SILENT_LEVELS);
  hasSignal = $state(false);

  #unlisten: UnlistenFn | null = null;
  #active = false;
  #lastSignalAt = 0;

  async attach(): Promise<() => void> {
    if (!isTauri()) return () => {};
    this.#unlisten = await listen<[number, number, number]>(AUDIO_LEVELS_EVENT, (event) => {
      const [low, mid, high] = event.payload;
      const clamped: AudioLevels = [
        Math.max(0, Math.min(1, low)),
        Math.max(0, Math.min(1, mid)),
        Math.max(0, Math.min(1, high)),
      ];
      this.levels = clamped;
      const peak = Math.max(clamped[0], clamped[1], clamped[2]);
      const now = performance.now();
      if (peak > SIGNAL_THRESHOLD) {
        this.#lastSignalAt = now;
        this.hasSignal = true;
      } else if (now - this.#lastSignalAt > 1200) {
        this.hasSignal = false;
      }
    });

    return () => {
      this.#unlisten?.();
      this.#unlisten = null;
      this.setActive(false);
    };
  }

  setActive(active: boolean): void {
    if (this.#active === active) return;
    this.#active = active;
    if (!active) {
      this.levels = SILENT_LEVELS;
      this.hasSignal = false;
    }
    void setAudioSpectrumActive(active).catch(() => {
      // Non-Windows or unavailable audio endpoint: UI falls back to CSS oscillation.
    });
  }
}
