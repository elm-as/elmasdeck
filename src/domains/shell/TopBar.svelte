<script lang="ts">
  import type { NetlifyAccountStatus } from "../netlify/netlify-types";
  import type { ThemeMode } from "../settings/settings-types";
  import AppIcon from "./AppIcon.svelte";
  import WindowControls from "./WindowControls.svelte";

  interface Props {
    sectionLabel?: string;
    contextLabel?: string;
    account?: NetlifyAccountStatus | null;
    isLoading?: boolean;
    theme?: ThemeMode;
    showNetlifyStatus?: boolean;
    activeIncidentsCount?: number;
    showIncidentBadge?: boolean;
    sidebarCollapsed?: boolean;
    onToggleSidebar?: () => void;
    onRefresh?: () => void;
    onOpenCommandPalette?: () => void;
    onOpenNotifications?: () => void;
    onOpenStatusTarget?: () => void;
    onToggleTheme?: () => void;
  }

  let {
    sectionLabel = "Command Center",
    contextLabel = "",
    isLoading = false,
    theme = "dark",
    activeIncidentsCount = 0,
    showIncidentBadge = true,
    sidebarCollapsed = false,
    onToggleSidebar,
    onRefresh,
    onOpenCommandPalette,
    onOpenNotifications,
    onToggleTheme,
  }: Props = $props();
</script>

<header class="topbar" data-tauri-drag-region>
  <div class="topbar-left" data-tauri-drag-region>
    <button
      type="button"
      class="title-action sidebar-toggle"
      title={sidebarCollapsed ? "Déplier la barre latérale (Ctrl+B)" : "Replier la barre latérale (Ctrl+B)"}
      aria-label={sidebarCollapsed ? "Déplier la barre latérale" : "Replier la barre latérale"}
      onclick={() => onToggleSidebar?.()}
    >
      <AppIcon name="sidebar-left" size={14} />
    </button>

    <nav class="breadcrumb" aria-label="Fil d'Ariane" data-tauri-drag-region>
      <span class="crumb-root">ElmasCore</span>
      <span class="crumb-sep" aria-hidden="true">/</span>
      <span class="crumb-primary">{sectionLabel}</span>
      {#if contextLabel}
        <span class="crumb-sep" aria-hidden="true">/</span>
        <span class="crumb-context">{contextLabel}</span>
      {/if}
    </nav>
  </div>

  <div class="topbar-right" data-tauri-drag-region>
    <div class="quick-actions">
      <button
        type="button"
        class="title-action"
        title="Palette de commandes (Ctrl+K)"
        aria-label="Ouvrir la palette de commandes"
        onclick={() => onOpenCommandPalette?.()}
      >
        <AppIcon name="search" size={14} />
      </button>

      <button
        type="button"
        class="title-action notif-btn"
        title="Alertes et incidents"
        aria-label="Notifications et incidents"
        onclick={() => onOpenNotifications?.()}
      >
        <AppIcon name="bell" size={14} />
        {#if showIncidentBadge && activeIncidentsCount > 0}
          <span class="notif-badge tabular">{activeIncidentsCount}</span>
        {/if}
      </button>

      <button
        type="button"
        class="title-action"
        class:spinning={isLoading}
        title="Actualiser le workspace (Ctrl+R)"
        aria-label="Actualiser le workspace"
        disabled={isLoading}
        onclick={() => onRefresh?.()}
      >
        <AppIcon name="refresh" size={14} />
      </button>

      <button
        type="button"
        class="title-action"
        title={theme === "dark" ? "Passer en thème clair" : "Passer en thème sombre"}
        aria-label={theme === "dark" ? "Passer en thème clair" : "Passer en thème sombre"}
        onclick={() => onToggleTheme?.()}
      >
        <AppIcon name={theme === "dark" ? "sun" : "moon"} size={14} />
      </button>
    </div>

    <WindowControls />
  </div>
</header>

<style>
  .topbar { height: 38px; padding: 0 0 0 10px; display: flex; align-items: center; justify-content: space-between; gap: 12px; width: 100%; overflow: hidden; background: var(--bg-topbar); border-bottom: 1px solid var(--border); flex-shrink: 0; }
  .topbar-left { flex: 1 1 0; min-width: 150px; overflow: hidden; height: 100%; display: flex; align-items: center; gap: 8px; }
  .breadcrumb { display: inline-flex; align-items: center; gap: 6px; min-width: 0; color: var(--muted); user-select: none; font-size: 12.5px; }
  .crumb-root { font-weight: 600; color: var(--text); white-space: nowrap; }
  .crumb-sep { color: var(--border-strong); font-size: 12px; }
  .crumb-primary { font-weight: 500; color: var(--text-secondary); white-space: nowrap; }
  .crumb-context { color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  @media (max-width: 960px) { .crumb-context { display: none; } }
  .topbar-right { min-width: max-content; height: 100%; display: flex; align-items: center; justify-content: flex-end; gap: 4px; }
  .quick-actions { display: flex; align-items: center; gap: 2px; flex-shrink: 0; }
  .title-action { position: relative; width: 28px; height: 28px; padding: 0; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--text-secondary); display: inline-flex; align-items: center; justify-content: center; cursor: pointer; transition: background-color var(--transition-fast), color var(--transition-fast); }
  .title-action:hover:not(:disabled) { background: var(--bg-hover); color: var(--text); }
  .title-action:disabled { opacity: 0.45; cursor: not-allowed; }
  .notif-badge { position: absolute; top: 3px; right: 3px; min-width: 13px; height: 13px; padding: 0 3px; border-radius: 999px; background: var(--danger); color: #ffffff; font-size: 9px; font-weight: 700; display: inline-flex; align-items: center; justify-content: center; }
  .title-action.spinning :global(svg) { animation: spin 0.9s linear infinite; }
  .topbar :global(svg) { pointer-events: none; }
  @keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
</style>
