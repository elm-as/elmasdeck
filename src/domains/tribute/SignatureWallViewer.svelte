<script lang="ts">
  import { onDestroy } from "svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import { ADC_TRIBUTE_META } from "./tribute-assets";

  const MIN_ZOOM = 1;
  const MAX_ZOOM = 3;
  const ZOOM_STEP = 0.5;

  let zoom = $state(1);
  let panX = $state(0);
  let panY = $state(0);
  let isPanning = $state(false);
  let dragOriginX = 0;
  let dragOriginY = 0;
  let panOriginX = 0;
  let panOriginY = 0;
  let stageEl = $state<HTMLDivElement | null>(null);

  function clamp(value: number, min: number, max: number): number {
    return Math.min(max, Math.max(min, value));
  }

  function applyZoom(nextZoom: number): void {
    const clamped = clamp(Math.round(nextZoom * 100) / 100, MIN_ZOOM, MAX_ZOOM);
    zoom = clamped;
    if (clamped <= 1) {
      panX = 0;
      panY = 0;
      return;
    }
    const maxOffset = ((clamped - 1) * (stageEl?.clientWidth ?? 760)) / 2;
    panX = clamp(panX, -maxOffset, maxOffset);
    panY = clamp(panY, -maxOffset, maxOffset);
  }

  function resetView(): void {
    zoom = 1;
    panX = 0;
    panY = 0;
  }

  function toggleDoubleClick(): void {
    if (zoom > 1.2) {
      resetView();
      return;
    }
    applyZoom(2);
  }

  function handlePointerDown(event: PointerEvent): void {
    if (event.button !== 0 || zoom <= 1) return;
    isPanning = true;
    dragOriginX = event.clientX;
    dragOriginY = event.clientY;
    panOriginX = panX;
    panOriginY = panY;
    document.body.classList.add("is-pointer-dragging");
  }

  function handleWindowPointerMove(event: PointerEvent): void {
    if (!isPanning || zoom <= 1) return;
    const widthBound = ((zoom - 1) * (stageEl?.clientWidth ?? 760)) / 2;
    const heightBound = ((zoom - 1) * (stageEl?.clientHeight ?? 500)) / 2;
    panX = clamp(panOriginX + (event.clientX - dragOriginX), -widthBound, widthBound);
    panY = clamp(panOriginY + (event.clientY - dragOriginY), -heightBound, heightBound);
  }

  function stopPanning(): void {
    if (!isPanning) return;
    isPanning = false;
    if (typeof document !== "undefined") {
      document.body.classList.remove("is-pointer-dragging");
    }
  }

  function handleWheel(event: WheelEvent): void {
    if (!event.ctrlKey && zoom <= 1 && event.deltaY > 0) return;
    event.preventDefault();
    const delta = event.deltaY < 0 ? 0.25 : -0.25;
    applyZoom(zoom + delta);
  }

  onDestroy(stopPanning);
</script>

<svelte:window
  onpointermove={handleWindowPointerMove}
  onpointerup={stopPanning}
  onpointercancel={stopPanning}
/>

<div class="wall-shell">
  <div class="wall-toolbar">
    <span class="wall-hint">
      {zoom > 1 ? "Glisser pour parcourir les signatures · Double-clic pour réinitialiser" : "Double-clic ou molette pour zoomer sur les signatures"}
    </span>

    <div class="wall-actions">
      <button
        type="button"
        class="ds-btn ds-btn-ghost ds-btn-sm"
        disabled={zoom <= MIN_ZOOM}
        aria-label="Dézoomer"
        onclick={() => applyZoom(zoom - ZOOM_STEP)}
      >
        <AppIcon name="zoom-out" size={14} />
      </button>

      <span class="zoom-readout tabular-nums">{Math.round(zoom * 100)}%</span>

      <button
        type="button"
        class="ds-btn ds-btn-ghost ds-btn-sm"
        disabled={zoom >= MAX_ZOOM}
        aria-label="Zoomer"
        onclick={() => applyZoom(zoom + ZOOM_STEP)}
      >
        <AppIcon name="zoom-in" size={14} />
      </button>

      {#if zoom > 1}
        <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={resetView}>
          100%
        </button>
      {/if}

      <a
        class="ds-btn ds-btn-subtle ds-btn-sm"
        href={ADC_TRIBUTE_META.signaturesWallPath}
        download={ADC_TRIBUTE_META.downloadFilename}
      >
        <AppIcon name="download" size={14} />
        <span>Télécharger</span>
      </a>
    </div>
  </div>

  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={stageEl}
    class="paper-stage"
    class:is-zoomed={zoom > 1}
    class:is-panning={isPanning}
    role="img"
    aria-label="Tableau des signatures d'anniversaire offertes par l'Avalonia Dev Community à Elmas"
    onpointerdown={handlePointerDown}
    ondblclick={toggleDoubleClick}
    onwheel={handleWheel}
  >
    <img
      class="signatures-img"
      src={ADC_TRIBUTE_META.signaturesWallPath}
      alt="Joyeux Anniversaire Elmas ! Notre meilleur dev — Mur de signatures Avalonia Dev Community"
      style={`transform:translate3d(${panX}px, ${panY}px, 0) scale(${zoom});`}
      draggable="false"
    />
  </div>
</div>

<style>
  .wall-shell { display: flex; flex-direction: column; gap: 10px; min-height: 0; }
  .wall-toolbar { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .wall-hint { font-size: 12px; color: var(--muted); }
  .wall-actions { display: inline-flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .zoom-readout { min-width: 44px; text-align: center; font-size: 12px; font-weight: 600; color: var(--text-secondary); }
  .paper-stage {
    position: relative;
    overflow: hidden;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: #ffffff;
    display: flex;
    align-items: center;
    justify-content: center;
    max-height: 58vh;
    cursor: zoom-in;
    user-select: none;
    touch-action: none;
    box-shadow: var(--shadow-sm);
  }
  .paper-stage.is-zoomed { cursor: grab; }
  .paper-stage.is-panning { cursor: grabbing; }
  .signatures-img {
    display: block;
    width: 100%;
    height: auto;
    max-height: 58vh;
    object-fit: contain;
    transform-origin: center center;
    transition: transform 140ms var(--ease-out);
  }
  .paper-stage.is-panning .signatures-img { transition: none; }
</style>
