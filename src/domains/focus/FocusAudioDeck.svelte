<script lang="ts">
  import type { AudioLevels } from "../media/audio-levels-session.svelte";
  import type { MediaAction } from "../media/media-service";
  import type { NowPlayingDisplay } from "../media/now-playing-display";
  import AppIcon from "../shell/AppIcon.svelte";

  interface Props {
    nowPlaying: NowPlayingDisplay;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    onMediaAction: (action: MediaAction) => void;
  }

  let { nowPlaying, audioLevels, hasAudioSignal, onMediaAction }: Props = $props();

  let bars = $derived([
    audioLevels[0] * 0.78,
    audioLevels[0],
    audioLevels[1],
    audioLevels[2],
    audioLevels[2] * 0.78,
  ]);
</script>

<div class="spotify-deck">
  <div class="deck-track">
    <AppIcon name="spotify" size={15} />
    <div class="deck-copy">
      <span class="deck-title">{nowPlaying.active ? nowPlaying.title : "Audio système"}</span>
      <span class="deck-artist">{nowPlaying.active ? nowPlaying.artist || "En lecture" : "Prêt"}</span>
    </div>
    <div class="deck-eq" aria-hidden="true">
      {#each bars as val}
        <span
          class="eq-bar"
          style={`height:${Math.max(4, Math.round((nowPlaying.isPlaying && hasAudioSignal ? val : nowPlaying.isPlaying ? 0.35 : 0.12) * 18))}px`}
        ></span>
      {/each}
    </div>
  </div>
  <div class="deck-controls">
    <button type="button" class="deck-btn" aria-label="Piste précédente" onclick={() => onMediaAction("previous")}>
      <AppIcon name="prev" size={12} />
    </button>
    <button type="button" class="deck-btn" aria-label="Lecture / Pause" onclick={() => onMediaAction("play_pause")}>
      <AppIcon name={nowPlaying.isPlaying ? "pause" : "play"} size={12} />
    </button>
    <button type="button" class="deck-btn" aria-label="Piste suivante" onclick={() => onMediaAction("next")}>
      <AppIcon name="next" size={12} />
    </button>
  </div>
</div>

<style>
  .spotify-deck { width: 100%; padding: 10px 12px; border-radius: 10px; border: 1px solid rgba(255, 255, 255, 0.1); background: #141418; display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .deck-track { display: flex; align-items: center; gap: 9px; min-width: 0; flex: 1; color: #fafafa; }
  .deck-copy { display: flex; flex-direction: column; min-width: 0; flex: 1; }
  .deck-title { font-size: 12px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .deck-artist { font-size: 11px; color: #a1a1aa; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .deck-eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 18px; }
  .eq-bar { width: 2.5px; border-radius: 99px; background: #1db954; transition: height 110ms linear; }
  .deck-controls { display: inline-flex; align-items: center; gap: 4px; }
  .deck-btn { width: 26px; height: 26px; border-radius: 6px; border: 1px solid rgba(255, 255, 255, 0.12); background: #1c1c21; color: #fafafa; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
</style>
