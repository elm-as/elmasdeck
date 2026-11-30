<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import AppIcon from "./AppIcon.svelte";
  import {
    movePanel,
    placeBottomRight,
    resizePanel,
    type PanelGeometry,
    type PanelLimits,
  } from "./panel-geometry";

  interface Props {
    title: string;
    accent: string;
    defaultWidth: number;
    defaultHeight: number;
    minWidth: number;
    minHeight: number;
    docked: boolean;
    onClose: () => void;
    onGeometryChange?: () => void;
    actions?: Snippet;
    children: Snippet;
  }

  let {
    title,
    accent,
    defaultWidth,
    defaultHeight,
    minWidth,
    minHeight,
    docked,
    onClose,
    onGeometryChange,
    actions,
    children,
  }: Props = $props();

  type Gesture = { kind: "move" | "resize"; startX: number; startY: number; origin: PanelGeometry };

  let geometry = $state<PanelGeometry | null>(null);
  let gesture = $state<Gesture | null>(null);

  function readLimits(): PanelLimits {
    return { minWidth, minHeight, viewportWidth: window.innerWidth, viewportHeight: window.innerHeight };
  }

  onMount(() => {
    geometry = placeBottomRight(defaultWidth, defaultHeight, readLimits());
  });

  function beginGesture(kind: Gesture["kind"], event: PointerEvent) {
    if (docked || !geometry) return;
    if (kind === "move" && (event.target as HTMLElement).closest("button")) return;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    gesture = { kind, startX: event.clientX, startY: event.clientY, origin: { ...geometry } };
  }

  function updateGesture(event: PointerEvent) {
    if (!gesture) return;
    const dx = event.clientX - gesture.startX;
    const dy = event.clientY - gesture.startY;
    const limits = readLimits();
    geometry =
      gesture.kind === "move"
        ? movePanel(gesture.origin, { dx, dy }, limits)
        : resizePanel(gesture.origin, { dx, dy }, limits);
    onGeometryChange?.();
  }

  function endGesture(event: PointerEvent) {
    if (!gesture) return;
    (event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
    gesture = null;
    onGeometryChange?.();
  }

  let panelStyle = $derived.by(() => {
    if (!geometry) return "";
    if (docked) return `width: ${geometry.width}px;`;
    return `left: ${geometry.x}px; top: ${geometry.y}px; width: ${geometry.width}px; height: ${geometry.height}px;`;
  });
</script>

{#if geometry}
  <section class="panel" class:docked class:active={gesture !== null} style={panelStyle} aria-label={title}>
    <header
      class="panel-head"
      role="toolbar"
      tabindex="-1"
      onpointerdown={(e) => beginGesture("move", e)}
      onpointermove={updateGesture}
      onpointerup={endGesture}
    >
      <div class="panel-title">
        <span class="dot" style="background: {accent};"></span>
        <span>{title}</span>
      </div>
      <div class="panel-actions">
        {@render actions?.()}
        <button type="button" class="icon-btn" title="Réduire" aria-label="Réduire" onclick={onClose}>
          <AppIcon name="minimize" size={14} />
        </button>
      </div>
    </header>

    <div class="panel-body">{@render children()}</div>

    {#if !docked}
      <footer class="panel-foot">
        <span
          class="grip"
          role="separator"
          aria-label="Redimensionner"
          onpointerdown={(e) => beginGesture("resize", e)}
          onpointermove={updateGesture}
          onpointerup={endGesture}
        ></span>
      </footer>
    {/if}
  </section>
{/if}

<style>
  .panel {
    position: fixed;
    z-index: 45;
    display: flex;
    flex-direction: column;
    border-radius: 12px;
    overflow: hidden;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow-panel), var(--highlight-top);
  }

  .panel.active {
    border-color: var(--accent);
  }

  /* Docked: sits in the content row so native webviews in the main area never cover it. */
  .panel.docked {
    position: static;
    flex-shrink: 0;
    border-radius: 0;
    border-width: 0 0 0 1px;
    box-shadow: none;
    min-height: 0;
  }

  .panel-head {
    height: 38px;
    padding: 0 8px 0 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-sidebar);
    border-bottom: 1px solid var(--border-hairline);
    cursor: grab;
    user-select: none;
    touch-action: none;
    flex-shrink: 0;
  }

  .docked .panel-head {
    cursor: default;
  }

  .panel.active .panel-head {
    cursor: grabbing;
  }

  .panel-title {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    font-weight: 600;
  }

  .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
  }

  .panel-actions {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .panel-body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .panel-foot {
    height: 12px;
    flex-shrink: 0;
    background: var(--bg-sidebar);
    border-top: 1px solid var(--border-hairline);
    position: relative;
  }

  .grip {
    position: absolute;
    left: 0;
    bottom: 0;
    width: 18px;
    height: 12px;
    cursor: nesw-resize;
    touch-action: none;
    background: linear-gradient(225deg, transparent 50%, var(--border-strong) 50%);
  }
</style>
