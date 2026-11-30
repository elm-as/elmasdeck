<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import AudioEqualizer from "./AudioEqualizer.svelte";
  import type { AudioLevels } from "./audio-levels-session.svelte";
  import type { MediaAction } from "./media-service";
  import type { NowPlayingDisplay } from "./now-playing-display";

  interface Props {
    display: NowPlayingDisplay;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    isPanelOpen: boolean;
    onMediaAction: (action: MediaAction) => void;
    onTogglePanel: () => void;
  }

  let { display, audioLevels, hasAudioSignal, isPanelOpen, onMediaAction, onTogglePanel }: Props = $props();
</script>

<div class="now-card" class:open={isPanelOpen} class:playing={display.isPlaying}>
  <button type="button" class="track" onclick={onTogglePanel} title="Ouvrir le lecteur Spotify">
    <span class="cover">
      {#if display.coverUrl}
        <img src={display.coverUrl} alt="" />
      {:else}
        <AppIcon name="spotify" size={13} />
      {/if}
      {#if display.isPlaying}
        <AudioEqualizer levels={audioLevels} hasSignal={hasAudioSignal} overlay />
      {/if}
    </span>
    <span class="meta">
      <span class="title">{display.active ? display.title : "Aucune lecture"}</span>
      {#if display.active && display.artist}
        <span class="artist">{display.artist}</span>
      {/if}
    </span>
  </button>

  <div class="controls">
    <button type="button" class="ctrl" title="Précédent" aria-label="Précédent" onclick={() => onMediaAction("previous")}>
      <AppIcon name="prev" size={11} />
    </button>
    <button type="button" class="ctrl play" title={display.isPlaying ? "Pause" : "Lecture"} aria-label={display.isPlaying ? "Pause" : "Lecture"} onclick={() => onMediaAction("play_pause")}>
      <AppIcon name={display.isPlaying ? "pause" : "play"} size={11} />
    </button>
    <button type="button" class="ctrl" title="Suivant" aria-label="Suivant" onclick={() => onMediaAction("next")}>
      <AppIcon name="next" size={11} />
    </button>
  </div>
</div>

<style>
  .now-card {
    padding: 5px 7px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid var(--border-hairline);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .now-card.open {
    border-color: var(--accent-border);
  }

  .track {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0;
    border: none;
    background: none;
    text-align: left;
    cursor: pointer;
    min-width: 0;
    color: var(--text-secondary);
  }

  .track:hover {
    color: var(--text-primary);
  }

  .cover {
    position: relative;
    width: 24px;
    height: 24px;
    border-radius: var(--radius-xs);
    overflow: hidden;
    flex-shrink: 0;
    background: var(--bg-elevated);
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .playing .cover {
    color: var(--accent-text);
  }

  .cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .title,
  .artist {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title {
    font-size: 11.5px;
    font-weight: 500;
  }

  .playing .title {
    color: var(--text-primary);
  }

  .artist {
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .controls {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .ctrl {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border-radius: var(--radius-xs);
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
  }

  .ctrl:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .playing .play {
    color: var(--accent-text);
  }
</style>
