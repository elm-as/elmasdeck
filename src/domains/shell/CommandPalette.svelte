<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { tick } from "svelte";
  import type { AdminPortalEntry } from "../admin-portal/admin-portal-types";
  import type { BookingRecord } from "../calendar/generated-types";
  import type { ConnectionProfile } from "../data-source/generated-types";
  import type { DocPageSummary } from "../docs/generated-types";
  import { hideAllEmbeddedViews } from "../embedded-view/embedded-view-service";
  import type { ActivePort } from "../health/health-types";
  import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
  import type { ProjectEntry } from "../inventory/inventory-types";
  import type { IssueRecord } from "../issues/generated-types";
  import type { NetlifySiteSummary } from "../netlify/netlify-types";
  import type { FavoriteItem } from "../settings/preferences-types";
  import {
    DEFAULT_ENABLED_MODULES,
    type DetectedIde,
    type EnabledModulesDto,
    type SettingsCategoryId,
    type ThemeMode,
    type WorkspaceEntry,
  } from "../settings/settings-types";
  import AppIcon from "./AppIcon.svelte";
  import {
    buildCommandPaletteItems,
    filterPaletteItems,
    groupPaletteItems,
    type PaletteItem,
  } from "./command-palette-items";
  import type { ActiveSection, SideAppId } from "./navigation-types";

  interface Props {
    open: boolean;
    enabledModules?: EnabledModulesDto;
    workspaces?: readonly WorkspaceEntry[];
    activeWorkspaceId?: string | null;
    theme?: ThemeMode;
    connections?: readonly ConnectionProfile[];
    projects?: readonly ProjectEntry[];
    sites?: readonly NetlifySiteSummary[];
    adminPortals?: readonly AdminPortalEntry[];
    activePorts?: readonly ActivePort[];
    detectedIdes?: readonly DetectedIde[];
    favorites?: readonly FavoriteItem[];
    issues?: readonly IssueRecord[];
    docPages?: readonly DocPageSummary[];
    bookings?: readonly BookingRecord[];
    onClose: () => void;
    onSelectSection?: (section: ActiveSection) => void;
    onOpenDocPage?: (pageId: string) => void;
    onCreateDocPage?: () => void;
    onOpenConnectedProject?: (connectionId: string) => void;
    onNavigateInfraTab?: (tab: InfrastructureTab) => void;
    onNavigateSettingsCategory?: (category: SettingsCategoryId) => void;
    onToggleSideApp?: (app: SideAppId) => void;
    onSelectWorkspace?: (workspaceId: string) => void;
    onToggleTheme?: () => void;
    onToggleSidebar?: () => void;
    onRefresh?: () => void;
    onOpenOnboarding?: () => void;
    onOpenTribute?: () => void;
    onShellAction?: (id: "focus" | "capture") => void;
    onOpenProject?: (projectId: string) => void;
    onOpenSite?: (site: NetlifySiteSummary) => void;
    onOpenConsole?: (title: string, url: string, group: "admin" | "local") => void;
    onTriggerFavorite?: (fav: FavoriteItem) => void;
  }

  let {
    open,
    enabledModules = DEFAULT_ENABLED_MODULES,
    workspaces = [],
    activeWorkspaceId = null,
    theme = "dark",
    connections = [],
    projects = [],
    sites = [],
    adminPortals = [],
    activePorts = [],
    detectedIdes = [],
    favorites = [],
    issues = [],
    docPages = [],
    bookings = [],
    onClose,
    onSelectSection,
    onOpenDocPage,
    onCreateDocPage,
    onOpenConnectedProject,
    onNavigateInfraTab,
    onNavigateSettingsCategory,
    onToggleSideApp,
    onSelectWorkspace,
    onToggleTheme,
    onToggleSidebar,
    onRefresh,
    onOpenOnboarding,
    onOpenTribute,
    onShellAction,
    onOpenProject,
    onOpenSite,
    onOpenConsole,
    onTriggerFavorite,
  }: Props = $props();

  let query = $state("");
  let activeIndex = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);
  let resultsEl = $state<HTMLDivElement | null>(null);

  let allItems = $derived(
    buildCommandPaletteItems({
      enabledModules,
      workspaces,
      activeWorkspaceId,
      theme,
      connections,
      projects,
      sites,
      adminPortals,
      activePorts,
      detectedIdes,
      favorites,
      issues,
      docPages,
      bookings,
      onSelectSection,
      onOpenDocPage,
      onCreateDocPage,
      onOpenConnectedProject,
      onNavigateInfraTab,
      onNavigateSettingsCategory,
      onToggleSideApp,
      onSelectWorkspace,
      onToggleTheme,
      onToggleSidebar,
      onRefresh,
      onOpenOnboarding,
      onOpenTribute,
      onShellAction,
      onOpenProject,
      onOpenSite,
      onOpenConsole,
      onTriggerFavorite,
    }),
  );

  let filteredItems = $derived(filterPaletteItems(allItems, query));
  let groupedSections = $derived(groupPaletteItems(filteredItems));

  $effect(() => {
    if (!open) return;
    query = "";
    activeIndex = 0;
    if (isTauri()) {
      void hideAllEmbeddedViews().catch(() => {});
    }
    void tick().then(() => inputEl?.focus());
  });

  $effect(() => {
    if (activeIndex >= filteredItems.length) {
      activeIndex = Math.max(0, filteredItems.length - 1);
    }
  });

  $effect(() => {
    if (!open) return;
    resultsEl
      ?.querySelector<HTMLElement>(`[data-palette-idx="${activeIndex}"]`)
      ?.scrollIntoView({ block: "nearest" });
  });

  function executeItem(item: PaletteItem) {
    onClose();
    item.onSelect();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!open) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      onClose();
      return;
    }
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (filteredItems.length > 0) activeIndex = (activeIndex + 1) % filteredItems.length;
      return;
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      if (filteredItems.length > 0) {
        activeIndex = (activeIndex - 1 + filteredItems.length) % filteredItems.length;
      }
      return;
    }
    if (event.key === "Enter") {
      const selected = filteredItems[activeIndex];
      if (!selected) return;
      event.preventDefault();
      executeItem(selected);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="palette-backdrop" data-command-palette onclick={onClose}>
    <div
      class="palette command-palette"
      role="dialog"
      aria-modal="true"
      aria-label="Palette de commandes"
      tabindex="-1"
      onclick={(event) => event.stopPropagation()}
    >
      <div class="palette-search">
        <AppIcon name="search" size={15} />
        <input
          bind:this={inputEl}
          bind:value={query}
          type="text"
          placeholder="Rechercher pages, projets, sites, consoles, applications, paramètres…"
          aria-label="Rechercher une commande"
        />
        <kbd class="keycap tabular">Esc</kbd>
      </div>

      <div class="palette-results" role="listbox" bind:this={resultsEl}>
        {#if filteredItems.length === 0}
          <div class="palette-empty">Aucun résultat pour « {query} ».</div>
        {:else}
          {#each groupedSections as section (section.group)}
            <div class="group-head">{section.label}</div>
            {#each section.items as item (item.id)}
              {@const flatIdx = filteredItems.indexOf(item)}
              <button
                type="button"
                class="palette-item"
                class:selected={flatIdx === activeIndex}
                data-palette-idx={flatIdx}
                role="option"
                aria-selected={flatIdx === activeIndex}
                onmouseenter={() => (activeIndex = flatIdx)}
                onclick={() => executeItem(item)}
              >
                <span class="item-main">
                  <span class="item-icon">
                    <AppIcon name={item.icon} size={14} />
                  </span>
                  <span class="item-label">{item.label}</span>
                  {#if item.hint}
                    <span class="item-hint tabular">{item.hint}</span>
                  {/if}
                </span>
                <span class="item-meta">
                  {#if item.isActive}
                    <span class="active-mark" title="Actif">
                      <AppIcon name="check" size={13} />
                    </span>
                  {/if}
                  {#if item.shortcut}
                    <kbd class="keycap tabular">{item.shortcut}</kbd>
                  {/if}
                  <span class="kind-tag">{item.kindTag}</span>
                </span>
              </button>
            {/each}
          {/each}
        {/if}
      </div>

      <footer class="palette-footer">
        <span class="foot-brand">
          <AppIcon name="command" size={12} />
          <span class="tabular">{filteredItems.length} commande{filteredItems.length > 1 ? "s" : ""}</span>
        </span>
        <div class="foot-hints">
          <span><kbd class="keycap tabular">Entrée</kbd> Exécuter</span>
          <span><kbd class="keycap tabular">Tab</kbd> Sélection</span>
          <span><kbd class="keycap tabular">Esc</kbd> Fermer</span>
        </div>
      </footer>
    </div>
  </div>
{/if}

<style>
  .palette-backdrop { position: fixed; inset: 0; z-index: 68; background: rgba(10, 11, 14, 0.62); backdrop-filter: blur(5px); display: flex; justify-content: center; align-items: flex-start; padding: 64px 20px 20px; }
  .palette { width: min(640px, 100%); max-height: min(490px, calc(100vh - 96px)); background: var(--bg-surface); border: 1px solid var(--border-strong); border-radius: var(--radius-lg); box-shadow: var(--shadow-floating); display: flex; flex-direction: column; overflow: hidden; }
  .palette-search { padding: 12px 15px; border-bottom: 1px solid var(--border-subtle); display: flex; align-items: center; gap: 10px; color: var(--text-muted); background: var(--bg-elevated); }
  .palette-search input { flex: 1; min-width: 0; border: none; background: transparent; color: var(--text-primary); font-size: 13.5px; outline: none; }
  .keycap { padding: 1px 6px; border-radius: var(--radius-xs); border: 1px solid var(--border-subtle); background: var(--bg-badge-neutral); color: var(--text-muted); font-size: 10px; }
  .palette-results { flex: 1; min-height: 0; overflow-y: auto; padding: 6px 8px; display: flex; flex-direction: column; gap: 1px; }
  .group-head { padding: 8px 8px 4px; font-size: 10.5px; font-weight: 600; color: var(--text-muted); }
  .palette-item { width: 100%; height: 36px; padding: 0 9px; border-radius: var(--radius-sm); border: 1px solid transparent; background: transparent; color: var(--text-secondary); display: flex; align-items: center; justify-content: space-between; gap: 10px; text-align: left; cursor: pointer; }
  .palette-item.selected { background: var(--bg-elevated); border-color: var(--border-subtle); color: var(--text-primary); }
  .palette-item.selected .item-icon { background: var(--accent-dim); border-color: var(--accent-border); color: var(--accent-text); }
  .item-main { display: flex; align-items: center; gap: 9px; min-width: 0; flex: 1; }
  .item-icon { width: 24px; height: 24px; border-radius: var(--radius-xs); background: var(--bg-subtle); border: 1px solid var(--border-hairline); color: var(--text-secondary); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .item-label { font-size: 12.5px; font-weight: 500; white-space: nowrap; }
  .item-hint { font-size: 11px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .item-meta { display: inline-flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .kind-tag { font-size: 10.5px; color: var(--text-muted); min-width: 58px; text-align: right; }
  .active-mark { color: var(--accent-text); display: inline-flex; }
  .palette-empty { padding: 32px 16px; text-align: center; color: var(--text-muted); font-size: 12.5px; }
  .palette-footer { padding: 7px 14px; border-top: 1px solid var(--border-hairline); background: var(--bg-sidebar); display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 11px; color: var(--text-muted); }
  .foot-brand { display: inline-flex; align-items: center; gap: 6px; }
  .foot-hints { display: inline-flex; align-items: center; gap: 12px; }
  .palette :global(svg) { pointer-events: none; }
</style>
