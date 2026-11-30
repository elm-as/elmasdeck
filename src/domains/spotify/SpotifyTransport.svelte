<script lang="ts">
  import { onMount } from "svelte";
  import AudioEqualizer from "../media/AudioEqualizer.svelte";
  import type { AudioLevels } from "../media/audio-levels-session.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import { formatTrackTime, nextRepeatMode } from "./spotify-service";
  import type { SpotifySession } from "./spotify-session.svelte";

  interface Props {
    session: SpotifySession;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    onShowDevices: () => void;
  }

  let { session, audioLevels, hasAudioSignal, onShowDevices }: Props = $props();

  let now = $state(Date.now());
  let playback = $derived(session.playback);
  let track = $derived(playback?.track ?? null);

  // Interpolates progress between two polls so the bar moves smoothly.
  let progressMs = $derived.by(() => {
    if (!playback || !track) return 0;
    const elapsed = playback.isPlaying ? now - session.fetchedAt : 0;
    return Math.min(track.durationMs, playback.progressMs + elapsed);
  });

  onMount(() => {
    const ticker = setInterval(() => (now = Date.now()), 500);
    return () => clearInterval(ticker);
  });

  function handleSeek(event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    void session.run({ type: "seek", positionMs: value });
  }

  function handleVolume(event: Event) {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    void session.run({ type: "volume", percent: value });
  }
</script>

<div class="transport">
  {#if !playback?.hasDevice}
    <div class="no-device">
      <span>Aucun appareil Spotify actif.</span>
      <button type="button" class="btn btn-soft" onclick={onShowDevices}>Choisir un appareil</button>
    </div>
  {:else}
    <div class="track">
      <div class="cover-wrap">
        {#if track?.coverUrl}
          <img class="cover" src={track.coverUrl} alt="" />
        {:else}
          <div class="cover placeholder"></div>
        {/if}
        {#if playback.isPlaying}
          <AudioEqualizer levels={audioLevels} hasSignal={hasAudioSignal} size="lg" overlay />
        {/if}
      </div>
      <div class="meta">
        <div class="title" title={track?.title}>{track?.title ?? "Rien en lecture"}</div>
        <div class="artist" title={track?.artists}>{track?.artists ?? ""}</div>
        {#if playback.deviceName}
          <button type="button" class="device" onclick={onShowDevices}>Sur {playback.deviceName}</button>
        {/if}
      </div>
    </div>

    <div class="progress">
      <span class="time tabular">{formatTrackTime(progressMs)}</span>
      <input
        type="range"
        min="0"
        max={track?.durationMs ?? 0}
        value={progressMs}
        onchange={handleSeek}
        aria-label="Position"
      />
      <span class="time tabular">{formatTrackTime(track?.durationMs ?? 0)}</span>
    </div>

    <div class="controls">
      <button
        type="button"
        class="icon-btn"
        class:on={playback.shuffle}
        title="Lecture aléatoire"
        aria-label="Lecture aléatoire"
        onclick={() => void session.run({ type: "shuffle", enabled: !playback.shuffle })}
      >
        <AppIcon name="shuffle" size={14} />
      </button>
      <button type="button" class="icon-btn" title="Précédent" aria-label="Précédent" onclick={() => void session.run({ type: "previous" })}>
        <AppIcon name="prev" size={14} />
      </button>
      <button type="button" class="play" title={playback.isPlaying ? "Pause" : "Lecture"} aria-label={playback.isPlaying ? "Pause" : "Lecture"} onclick={() => void session.togglePlay()}>
        <AppIcon name={playback.isPlaying ? "pause" : "play"} size={15} />
      </button>
      <button type="button" class="icon-btn" title="Suivant" aria-label="Suivant" onclick={() => void session.run({ type: "next" })}>
        <AppIcon name="next" size={14} />
      </button>
      <button
        type="button"
        class="icon-btn"
        class:on={playback.repeat !== "off"}
        title="Répéter"
        aria-label="Répéter"
        onclick={() => void session.run({ type: "repeat", mode: nextRepeatMode(playback.repeat) })}
      >
        <AppIcon name={playback.repeat === "track" ? "repeat-one" : "repeat"} size={14} />
      </button>
    </div>

    {#if playback.volumePercent !== null}
      <label class="volume">
        <span>Vol.</span>
        <input type="range" min="0" max="100" value={playback.volumePercent} onchange={handleVolume} aria-label="Volume" />
      </label>
    {/if}
  {/if}

  {#if session.error}
    <p class="error">{session.error}</p>
  {/if}
</div>

<style>
  .transport {
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    border-bottom: 1px solid var(--border-hairline);
  }

  .no-device {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    color: var(--text-secondary);
  }

  .track {
    display: flex;
    gap: 12px;
    align-items: center;
    min-width: 0;
  }

  .cover-wrap {
    position: relative;
    width: 72px;
    height: 72px;
    border-radius: 8px;
    overflow: hidden;
    flex-shrink: 0;
  }

  .cover {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .placeholder {
    background: rgba(29, 185, 84, 0.15);
  }

  .meta {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .title {
    font-size: 14px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .artist {
    font-size: 12px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .device {
    align-self: flex-start;
    margin-top: 4px;
    padding: 0;
    border: none;
    background: none;
    color: var(--spotify-fg);
    font-size: 11px;
    cursor: pointer;
  }

  .progress,
  .volume {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .progress input,
  .volume input {
    flex: 1;
    accent-color: #1db954;
  }

  .time,
  .volume span {
    font-size: 11px;
    color: var(--text-muted);
  }

  .controls {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
  }

  .play {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    border: none;
    background: var(--text-primary);
    color: var(--bg-canvas);
    font-size: 14px;
    cursor: pointer;
  }

  .play:hover {
    transform: scale(1.05);
  }

  .error {
    margin: 0;
    font-size: 11.5px;
    color: var(--status-warn);
  }
</style>
