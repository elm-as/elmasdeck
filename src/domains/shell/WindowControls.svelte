<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import AppIcon from "./AppIcon.svelte";

  let isMaximized = $state(false);

  async function syncMaximizedState() {
    if (!isTauri()) return;
    try {
      isMaximized = await getCurrentWindow().isMaximized();
    } catch {
      // Ignore in environments where window query is unavailable.
    }
  }

  onMount(() => {
    if (!isTauri()) return;
    let unlisten: (() => void) | null = null;
    let active = true;

    void syncMaximizedState();
    void getCurrentWindow()
      .onResized(() => {
        void syncMaximizedState();
      })
      .then((fn) => {
        if (!active) {
          fn();
          return;
        }
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
      active = false;
      unlisten?.();
    };
  });

  async function handleMinimize() {
    if (!isTauri()) return;
    try {
      await getCurrentWindow().minimize();
    } catch {
      // Non-fatal window action guard.
    }
  }

  async function handleToggleMaximize() {
    if (!isTauri()) return;
    try {
      const win = getCurrentWindow();
      await win.toggleMaximize();
      isMaximized = await win.isMaximized();
    } catch {
      // Non-fatal window action guard.
    }
  }

  async function handleClose() {
    if (!isTauri()) return;
    try {
      await getCurrentWindow().close();
    } catch {
      // Non-fatal window action guard.
    }
  }
</script>

<div class="window-controls" role="group" aria-label="Contrôles de la fenêtre">
  <button
    type="button"
    class="win-btn"
    title="Réduire"
    aria-label="Réduire"
    onclick={() => void handleMinimize()}
  >
    <AppIcon name="minimize" size={12} />
  </button>
  <button
    type="button"
    class="win-btn"
    title={isMaximized ? "Restaurer" : "Agrandir"}
    aria-label={isMaximized ? "Restaurer" : "Agrandir"}
    onclick={() => void handleToggleMaximize()}
  >
    <AppIcon name={isMaximized ? "restore" : "maximize"} size={12} />
  </button>
  <button
    type="button"
    class="win-btn win-close"
    title="Fermer"
    aria-label="Fermer"
    onclick={() => void handleClose()}
  >
    <AppIcon name="close" size={12} />
  </button>
</div>

<style>
  .window-controls {
    display: flex;
    align-items: stretch;
    height: 100%;
    flex-shrink: 0;
  }

  .win-btn {
    width: 46px;
    min-width: 44px;
    height: 100%;
    min-height: 38px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    cursor: pointer;
    transition: background-color 0.12s ease, color 0.12s ease;
  }

  .win-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .win-close:hover {
    background: #c42b1c;
    color: #ffffff;
  }

  .window-controls :global(svg) {
    pointer-events: none;
  }
</style>
