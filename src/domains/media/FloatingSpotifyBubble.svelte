<script lang="ts">
  import { onMount } from "svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import AudioEqualizer from "./AudioEqualizer.svelte";
  import type { AudioLevels } from "./audio-levels-session.svelte";
  import type { MediaAction } from "./media-service";
  import {
    clampFloatCoords,
    loadFloatPlayerState,
    saveFloatPlayerState,
    type NowPlayingDisplay,
  } from "./now-playing-display";

  interface Props {
    display: NowPlayingDisplay;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    visible: boolean;
    compactHidden?: boolean;
    onMediaAction: (action: MediaAction) => void;
    onOpen: () => void;
  }

  let {
    display,
    audioLevels,
    hasAudioSignal,
    visible,
    compactHidden = false,
    onMediaAction,
    onOpen,
  }: Props = $props();

  const CLICK_TOLERANCE_PX = 6;
  let position = $state<{ x: number; y: number } | null>(null);
  let minimized = $state(false);
  let drag = $state<{ offsetX: number; offsetY: number; moved: number } | null>(null);

  onMount(() => {
    const saved = loadFloatPlayerState();
    minimized = saved.minimized;
    position = { x: saved.x, y: saved.y };
  });

  function handleWindowResize(): void {
    if (!position) return;
    position = clampFloatCoords(position, minimized);
  }

  function handlePointerDown(event: PointerEvent): void {
    if (!position) return;
    if ((event.target as HTMLElement | null)?.closest("button.no-drag")) return;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    drag = { offsetX: event.clientX - position.x, offsetY: event.clientY - position.y, moved: 0 };
  }

  function handlePointerMove(event: PointerEvent): void {
    if (!drag || !position) return;
    const next = clampFloatCoords(
      { x: event.clientX - drag.offsetX, y: event.clientY - drag.offsetY },
      minimized,
    );
    drag = {
      ...drag,
      moved: drag.moved + Math.abs(next.x - position.x) + Math.abs(next.y - position.y),
    };
    position = next;
  }

  function handlePointerUp(event: PointerEvent): void {
    if (!drag || !position) return;
    (event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
    const wasClick = drag.moved < CLICK_TOLERANCE_PX;
    drag = null;
    saveFloatPlayerState({ x: position.x, y: position.y, minimized });
    if (wasClick && !(event.target as HTMLElement | null)?.closest("button.no-drag")) {
      onOpen();
    }
  }

  function toggleMinimized(): void {
    minimized = !minimized;
    if (!position) return;
    position = clampFloatCoords(position, minimized);
    saveFloatPlayerState({ x: position.x, y: position.y, minimized });
  }
</script>

<svelte:window onresize={handleWindowResize} />

{#snippet coverArt(iconSize: number, eqSize: "sm" | "md")}
  {#if display.coverUrl}
    <img src={display.coverUrl} alt="" />
  {:else}
    <AppIcon name="spotify" size={iconSize} />
  {/if}
  {#if display.isPlaying}
    <AudioEqualizer levels={audioLevels} hasSignal={hasAudioSignal} size={eqSize} overlay />
  {/if}
{/snippet}

{#if visible && position}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="spotify-float popover-enter"
    class:is-pill={minimized}
    class:sr-only={compactHidden || !display.active}
    class:dragging={drag !== null}
    style="left: {position.x}px; top: {position.y}px;"
    title="Glisser pour déplacer · cliquer pour ouvrir le lecteur Spotify"
    onpointerdown={handlePointerDown}
    onpointermove={handlePointerMove}
    onpointerup={handlePointerUp}
  >
    {#if minimized}
      <div class="pill-row">
        <span class="pill-cover">{@render coverArt(14, "sm")}</span>
        <span class="pill-title">{display.active ? display.title : "Spotify"}</span>
        <button
          type="button"
          class="pill-btn no-drag"
          class:is-playing={display.isPlaying}
          title={display.isPlaying ? "Pause" : "Lecture"}
          aria-label={display.isPlaying ? "Pause" : "Lecture"}
          onclick={() => onMediaAction("play_pause")}
        >
          <AppIcon name={display.isPlaying ? "pause" : "play"} size={12} />
        </button>
        <button
          type="button"
          class="pill-btn no-drag"
          title="Déplier le mini lecteur"
          aria-label="Déplier le mini lecteur"
          onclick={toggleMinimized}
        >
          <AppIcon name="restore" size={11} />
        </button>
      </div>
    {:else}
      <div class="track-row">
        <span class="art-box">{@render coverArt(18, "md")}</span>
        <div class="track-meta">
          <strong class="track-title">{display.active ? display.title : "Spotify"}</strong>
          {#if display.active && display.artist}
            <span class="track-artist">{display.artist}</span>
          {/if}
        </div>
        <button
          type="button"
          class="mini-toggle no-drag"
          title="Réduire en pilule"
          aria-label="Réduire en pilule"
          onclick={toggleMinimized}
        >
          <AppIcon name="minimize" size={12} />
        </button>
      </div>

      <div class="transport-row">
        <button type="button" class="tr-btn no-drag" title="Précédent" aria-label="Piste précédente" onclick={() => onMediaAction("previous")}>
          <AppIcon name="prev" size={13} />
        </button>
        <button
          type="button"
          class="tr-btn play-btn no-drag"
          class:is-playing={display.isPlaying}
          title={display.isPlaying ? "Pause" : "Lecture"}
          aria-label={display.isPlaying ? "Pause" : "Lecture"}
          onclick={() => onMediaAction("play_pause")}
        >
          <AppIcon name={display.isPlaying ? "pause" : "play"} size={13} />
        </button>
        <button type="button" class="tr-btn no-drag" title="Suivant" aria-label="Piste suivante" onclick={() => onMediaAction("next")}>
          <AppIcon name="next" size={13} />
        </button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .spotify-float {
    position: fixed;
    z-index: 42;
    width: 256px;
    padding: 10px;
    border-radius: 14px;
    background: rgba(14, 24, 18, 0.92);
    backdrop-filter: blur(18px);
    border: 1px solid rgba(34, 197, 94, 0.26);
    box-shadow: var(--shadow-float);
    color: var(--text);
    cursor: grab;
    user-select: none;
    touch-action: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  :global([data-theme="light"]) .spotify-float {
    background: rgba(244, 251, 246, 0.95);
    border-color: rgba(22, 163, 74, 0.28);
  }

  .spotify-float.is-pill { width: auto; max-width: 224px; padding: 5px 8px 5px 6px; border-radius: 999px; }
  .spotify-float.dragging { cursor: grabbing; }
  .track-row { display: flex; align-items: flex-start; gap: 10px; min-width: 0; }
  .art-box, .pill-cover {
    position: relative;
    overflow: hidden;
    flex-shrink: 0;
    background: var(--surface-2);
    color: #22c55e;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .art-box { width: 42px; height: 42px; border-radius: 8px; }
  .pill-cover { width: 28px; height: 28px; border-radius: 50%; }
  .art-box img, .pill-cover img { width: 100%; height: 100%; object-fit: cover; display: block; }

  .track-meta { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; padding-top: 2px; }
  .track-title, .track-artist, .pill-title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .track-title { font-size: 13.5px; font-weight: 600; color: var(--text); line-height: 1.25; }
  .track-artist { font-size: 12px; color: var(--muted); line-height: 1.25; }

  .mini-toggle {
    width: 22px; height: 22px; border: none; border-radius: 6px; background: transparent;
    color: var(--muted); cursor: pointer; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center;
  }
  .mini-toggle:hover { background: var(--bg-hover); color: var(--text); }

  .transport-row { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 6px; }
  .tr-btn {
    height: 32px; border-radius: 8px; border: 1px solid var(--border); background: rgba(255, 255, 255, 0.04);
    color: var(--text-secondary); cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
    transition: background-color var(--transition-fast), border-color var(--transition-fast), color var(--transition-fast);
  }
  :global([data-theme="light"]) .tr-btn { background: rgba(17, 17, 17, 0.04); }
  .tr-btn:hover { background: var(--bg-hover); color: var(--text); border-color: var(--border-strong); }
  .tr-btn.play-btn { background: rgba(34, 197, 94, 0.16); border-color: rgba(34, 197, 94, 0.36); color: #4ade80; }
  :global([data-theme="light"]) .tr-btn.play-btn { color: #15803d; }
  .tr-btn.play-btn:hover { background: rgba(34, 197, 94, 0.24); border-color: rgba(34, 197, 94, 0.55); }

  .pill-row { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .pill-title { flex: 1; min-width: 0; font-size: 12px; font-weight: 600; color: var(--text); }
  .pill-btn {
    width: 24px; height: 24px; border-radius: 999px; border: 1px solid var(--border); background: var(--surface);
    color: var(--text-secondary); cursor: pointer; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center;
  }
  .pill-btn.is-playing { color: #4ade80; border-color: rgba(34, 197, 94, 0.4); }
  :global([data-theme="light"]) .pill-btn.is-playing { color: #15803d; }
</style>
