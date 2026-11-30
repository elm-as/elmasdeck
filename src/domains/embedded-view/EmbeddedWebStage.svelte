<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { onDestroy } from "svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import {
    closeEmbeddedView,
    hideAllEmbeddedViews,
    mountEmbeddedView,
    navigateEmbeddedView,
    resizeEmbeddedView,
  } from "./embedded-view-service";

  interface Props {
    viewId: string;
    title: string;
    url: string;
    canGoBack?: boolean;
    canGoForward?: boolean;
    isFavorite?: boolean;
    suspended?: boolean;
    onOpenExternal: (url: string) => void;
    onUrlCommit?: (nextUrl: string) => void;
    onStepHistory?: (delta: -1 | 1) => void;
    onToggleFavorite?: () => void;
    onBack?: () => void;
  }

  let {
    viewId,
    title,
    url,
    canGoBack = false,
    canGoForward = false,
    isFavorite = false,
    suspended = false,
    onOpenExternal,
    onUrlCommit,
    onStepHistory,
    onToggleFavorite,
    onBack,
  }: Props = $props();

  let viewportEl = $state<HTMLDivElement | null>(null);
  let draftUrl = $state("");
  let mountError = $state<string | null>(null);

  $effect(() => {
    draftUrl = url;
  });

  function readBounds() {
    if (!viewportEl) return null;
    const rect = viewportEl.getBoundingClientRect();
    if (rect.width < 20 || rect.height < 20) return null;
    return {
      x: Math.round(rect.left),
      y: Math.round(rect.top),
      width: Math.round(rect.width),
      height: Math.round(rect.height),
    };
  }

  async function syncMount(targetId: string, targetUrl: string) {
    const bounds = readBounds();
    if (!bounds || !isTauri()) return;
    mountError = null;
    try {
      await mountEmbeddedView({ viewId: targetId, url: targetUrl, bounds, slot: "main" });
    } catch (err) {
      mountError = err instanceof Error ? err.message : String(err);
    }
  }

  $effect(() => {
    const el = viewportEl;
    const currentId = viewId;
    const currentUrl = url;
    if (suspended) {
      if (isTauri()) void hideAllEmbeddedViews("main").catch(() => {});
      return;
    }
    if (!el) return;

    void syncMount(currentId, currentUrl);

    const observer = new ResizeObserver(() => {
      const bounds = readBounds();
      if (bounds && isTauri()) {
        void resizeEmbeddedView({ viewId: currentId, bounds });
      }
    });
    observer.observe(el);

    const onWindowResize = () => {
      const bounds = readBounds();
      if (bounds && isTauri()) {
        void resizeEmbeddedView({ viewId: currentId, bounds });
      }
    };
    window.addEventListener("resize", onWindowResize);

    return () => {
      observer.disconnect();
      window.removeEventListener("resize", onWindowResize);
    };
  });

  onDestroy(() => {
    if (isTauri()) void hideAllEmbeddedViews("main").catch(() => {});
  });

  async function handleNavigate(event: Event) {
    event.preventDefault();
    const cleaned = draftUrl.trim();
    if (!cleaned) return;
    const normalized = /^https?:\/\//i.test(cleaned)
      ? cleaned
      : /^(localhost|\d{1,3}\.)/i.test(cleaned)
        ? `http://${cleaned}`
        : `https://${cleaned}`;
    draftUrl = normalized;
    onUrlCommit?.(normalized);
    if (!isTauri()) return;
    try {
      await navigateEmbeddedView(viewId, normalized);
    } catch (err) {
      mountError = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleReload() {
    if (!isTauri()) return;
    try {
      await navigateEmbeddedView(viewId, draftUrl);
    } catch (err) {
      mountError = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleResetSession() {
    if (!isTauri()) return;
    await closeEmbeddedView(viewId);
    await syncMount(viewId, draftUrl);
  }
</script>

<div class="stage">
  <header class="stage-bar">
    <div class="nav-controls">
      {#if onBack}
        <button type="button" class="btn btn-ghost btn-sm" onclick={onBack}>
          Catalogue
        </button>
      {/if}
      {#if onStepHistory}
        <button
          type="button"
          class="icon-btn"
          title="Précédent"
          aria-label="Page précédente"
          disabled={!canGoBack}
          onclick={() => onStepHistory(-1)}
        >
          <AppIcon name="arrow-left" size={13} />
        </button>
        <button
          type="button"
          class="icon-btn"
          title="Suivant"
          aria-label="Page suivante"
          disabled={!canGoForward}
          onclick={() => onStepHistory(1)}
        >
          <AppIcon name="arrow-right" size={13} />
        </button>
      {/if}
      <button type="button" class="icon-btn" title="Recharger" aria-label="Recharger" onclick={handleReload}>
        <AppIcon name="refresh" size={13} />
      </button>
    </div>

    <form class="url-bar" onsubmit={handleNavigate}>
      <AppIcon name="globe" size={12} />
      <input
        class="url-input tabular"
        type="text"
        bind:value={draftUrl}
        aria-label="Barre d'adresse de la console"
      />
      <button type="submit" class="btn btn-sm">Aller</button>
    </form>

    <div class="stage-actions">
      {#if onToggleFavorite}
        <button
          type="button"
          class="icon-btn"
          class:active={isFavorite}
          title={isFavorite ? "Retirer des favoris" : "Épingler en favori"}
          aria-label="Basculer favori"
          onclick={onToggleFavorite}
        >
          <AppIcon name={isFavorite ? "star-filled" : "star"} size={13} />
        </button>
      {/if}
      <button type="button" class="btn btn-ghost btn-sm" title="Réinitialiser l'instance WebView" onclick={handleResetSession}>
        Redémarrer
      </button>
      <button type="button" class="btn btn-sm" onclick={() => onOpenExternal(draftUrl)}>
        <AppIcon name="external-link" size={12} />
        <span>Externe</span>
      </button>
    </div>
  </header>

  {#if mountError}
    <div class="stage-error">{mountError}</div>
  {/if}

  <div class="stage-viewport" bind:this={viewportEl}>
    <div class="stage-placeholder">
      <span>Session native <strong>{title}</strong> ({draftUrl})</span>
    </div>
  </div>
</div>

<style>
  .stage { height: 100%; display: flex; flex-direction: column; min-height: 0; background: var(--bg-canvas); }
  .stage-bar { height: 40px; padding: 0 12px; background: var(--bg-surface); border-bottom: 1px solid var(--border-subtle); display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-shrink: 0; }
  .nav-controls, .stage-actions { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .url-bar { flex: 1; max-width: 640px; height: 28px; padding: 0 4px 0 9px; border-radius: var(--radius-sm); background: var(--bg-input); border: 1px solid var(--border-subtle); display: flex; align-items: center; gap: 7px; color: var(--text-muted); }
  .url-bar:focus-within { border-color: var(--accent); }
  .url-input { flex: 1; min-width: 0; border: none; background: transparent; color: var(--text-primary); outline: none; font-size: 12px; }
  .stage-error { padding: 7px 14px; background: var(--status-err-dim); border-bottom: 1px solid var(--status-err-border); color: var(--status-err-text); font-size: 12px; }
  .stage-viewport { flex: 1; min-height: 0; position: relative; background: var(--bg-stage); }
  .stage-placeholder { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; color: var(--text-muted); font-size: 12px; gap: 5px; }
</style>
