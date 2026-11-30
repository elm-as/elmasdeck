<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { onDestroy } from "svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import FloatingPanel from "../shell/FloatingPanel.svelte";
  import {
    hideAllEmbeddedViews,
    mountEmbeddedView,
    navigateEmbeddedView,
    readElementBounds,
    resizeEmbeddedView,
  } from "./embedded-view-service";

  interface Props {
    viewId: string;
    title: string;
    url: string;
    accent: string;
    /** Width (CSS px) under which the site's layout breaks; the page is zoomed out to keep it. */
    minCssWidth: number;
    docked: boolean;
    suspended?: boolean;
    onClose: () => void;
    onOpenExternal: (url: string) => void;
  }

  let {
    viewId,
    title,
    url,
    accent,
    minCssWidth,
    docked,
    suspended = false,
    onClose,
    onOpenExternal,
  }: Props = $props();

  let viewportEl = $state<HTMLDivElement | null>(null);
  let pendingFrame: number | null = null;

  function zoomFor(width: number): number {
    return Math.min(1, Math.max(0.5, width / minCssWidth));
  }

  function syncSoon() {
    if (suspended || pendingFrame !== null) return;
    pendingFrame = requestAnimationFrame(() => {
      pendingFrame = null;
      if (suspended) return;
      const bounds = readElementBounds(viewportEl);
      if (bounds) {
        void resizeEmbeddedView({
          viewId,
          bounds,
          slot: "drawer",
          zoom: zoomFor(bounds.width),
        });
      }
    });
  }

  $effect(() => {
    const element = viewportEl;
    const targetId = viewId;
    const targetUrl = url;
    if (suspended) {
      if (isTauri()) void hideAllEmbeddedViews("drawer").catch(() => {});
      return;
    }
    if (!element) return;

    const frame = requestAnimationFrame(() => {
      const bounds = readElementBounds(element);
      if (!bounds) return;
      void mountEmbeddedView({ viewId: targetId, url: targetUrl, bounds, slot: "drawer", zoom: zoomFor(bounds.width) });
    });
    const observer = new ResizeObserver(syncSoon);
    observer.observe(element);
    window.addEventListener("resize", syncSoon);

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
      window.removeEventListener("resize", syncSoon);
    };
  });

  onDestroy(() => {
    if (pendingFrame !== null) cancelAnimationFrame(pendingFrame);
    if (isTauri()) void hideAllEmbeddedViews("drawer").catch(() => {});
  });
</script>

<FloatingPanel
  {title}
  {accent}
  defaultWidth={780}
  defaultHeight={580}
  minWidth={420}
  minHeight={360}
  {docked}
  {onClose}
  onGeometryChange={syncSoon}
>
  {#snippet actions()}
    <button type="button" class="icon-btn" title="Recharger" aria-label="Recharger" onclick={() => void navigateEmbeddedView(viewId, url, "drawer")}>
      <AppIcon name="refresh" size={14} />
    </button>
    <button type="button" class="icon-btn" title="Ouvrir dans le navigateur" aria-label="Ouvrir dans le navigateur" onclick={() => onOpenExternal(url)}>
      <AppIcon name="external-link" size={14} />
    </button>
  {/snippet}

  <div class="viewport" bind:this={viewportEl}>
    <span class="loading">Chargement de {title}…</span>
  </div>
</FloatingPanel>

<style>
  .viewport {
    flex: 1;
    min-height: 0;
    position: relative;
    background: var(--bg-stage);
  }

  .loading {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
