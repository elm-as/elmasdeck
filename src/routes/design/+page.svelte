<script lang="ts">
  import { onMount } from "svelte";
  import "../../styles/theme.css";
  import "../../styles/design-system.css";
  import AppIcon from "../../domains/shell/AppIcon.svelte";
  import type { AppIconName } from "../../domains/shell/app-icons";
  import Badge from "../../domains/design-system/Badge.svelte";
  import CommandPalette from "../../domains/design-system/CommandPalette.svelte";
  import ToastRegion from "../../domains/design-system/ToastRegion.svelte";
  import type { CommandPaletteItem } from "../../domains/design-system/command-types";
  import { DesignThemeController } from "../../domains/design-system/theme-controller.svelte";
  import { ToastController } from "../../domains/design-system/toast-store.svelte";
  import ChartsShowcaseSection from "../../domains/design-system/showcase/ChartsShowcaseSection.svelte";
  import ComponentsShowcaseSection from "../../domains/design-system/showcase/ComponentsShowcaseSection.svelte";
  import FoundationsSection from "../../domains/design-system/showcase/FoundationsSection.svelte";

  const themeCtrl = new DesignThemeController();
  const toasts = new ToastController();

  let sidebarCollapsed = $state(false);
  let loadingDemo = $state(false);
  let paletteOpen = $state(false);
  let activeSection = $state("graphes");

  const NAV_ITEMS: Array<{ id: string; label: string; icon: AppIconName }> = [
    { id: "graphes", label: "KPIs & Graphes", icon: "overview" },
    { id: "composants", label: "Table, Drawer & États", icon: "list" },
    { id: "fondations", label: "Fondations & Tokens", icon: "sliders" },
  ];

  function jumpToSection(id: string): void {
    activeSection = id;
    document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "start" });
  }

  let paletteItems = $derived<CommandPaletteItem[]>([
    ...NAV_ITEMS.map((item) => ({
      id: `nav-${item.id}`,
      group: "navigation" as const,
      label: item.label,
      hint: "Section /design",
      icon: item.icon,
      onSelect: () => jumpToSection(item.id),
    })),
    {
      id: "proj-daloa",
      group: "projects",
      label: "DaloaMarket",
      hint: "Source PostgreSQL · 198 utilisateurs",
      icon: "package",
      onSelect: () => jumpToSection("graphes"),
    },
    {
      id: "proj-ivoiretv",
      group: "projects",
      label: "IvoireTVweb",
      hint: "Découverte auto & keychain à l'étape 5",
      icon: "globe",
      onSelect: () =>
        toasts.push({
          tone: "neutral",
          title: "IvoireTVweb planifié à l'étape 5",
          description: "Utilisera le moteur DataSource générique.",
        }),
    },
    {
      id: "act-theme",
      group: "actions",
      label: themeCtrl.theme === "dark" ? "Passer en thème clair" : "Passer en thème sombre",
      hint: "Synchronise tokens CSS & ECharts",
      icon: themeCtrl.theme === "dark" ? "sun" : "moon",
      shortcut: "T",
      onSelect: () => themeCtrl.toggle(),
    },
    {
      id: "act-skeleton",
      group: "actions",
      label: loadingDemo ? "Afficher les données réelles" : "Simuler chargement (Skeleton)",
      hint: "Bascule les états de chargement",
      icon: "refresh",
      onSelect: () => (loadingDemo = !loadingDemo),
    },
  ]);

  onMount(() => themeCtrl.bindStorageSync());
</script>

<div class="ds-shell">
  <aside class="ds-sidebar" class:collapsed={sidebarCollapsed} aria-label="Navigation Design System">
    <div class="sb-header">
      <div class="sb-brand">
        <span class="sb-mark" aria-hidden="true">E</span>
        {#if !sidebarCollapsed}
          <div class="sb-brand-copy">
            <strong>ElmasCore</strong>
            <span>Command Center</span>
          </div>
        {/if}
      </div>
      <button
        type="button"
        class="ds-btn ds-btn-ghost ds-btn-sm sb-toggle"
        onclick={() => (sidebarCollapsed = !sidebarCollapsed)}
        aria-label={sidebarCollapsed ? "Déplier la sidebar" : "Replier la sidebar"}
      >
        <AppIcon name="sidebar-left" size={15} />
      </button>
    </div>

    <nav class="sb-nav">
      {#each NAV_ITEMS as item (item.id)}
        <button
          type="button"
          class="sb-nav-btn"
          class:is-active={activeSection === item.id}
          title={sidebarCollapsed ? item.label : undefined}
          onclick={() => jumpToSection(item.id)}
        >
          <AppIcon name={item.icon} size={15} />
          {#if !sidebarCollapsed}
            <span>{item.label}</span>
          {/if}
        </button>
      {/each}
    </nav>

    <div class="sb-footer">
      {#if !sidebarCollapsed}
        <Badge tone="accent" size="sm">Étape 1 · /design</Badge>
      {/if}
      <a href="/" class="sb-back" title="Retour au shell V1">
        <AppIcon name="arrow-left" size={14} />
        {#if !sidebarCollapsed}
          <span>Shell V1</span>
        {/if}
      </a>
    </div>
  </aside>

  <div class="ds-workspace">
    <header class="ds-topbar">
      <div class="tb-left">
        <h1 class="tb-title">Design System</h1>
        <Badge tone="neutral" size="sm">9 composants · ECharts</Badge>
      </div>

      <div class="tb-actions">
        <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => (paletteOpen = true)}>
          <AppIcon name="search" size={14} />
          <span>Rechercher</span>
          <kbd class="ds-kbd">Ctrl+K</kbd>
        </button>

        <button
          type="button"
          class="ds-btn ds-btn-sm {loadingDemo ? 'ds-btn-primary' : 'ds-btn-subtle'}"
          aria-pressed={loadingDemo}
          onclick={() => (loadingDemo = !loadingDemo)}
        >
          Skeleton
        </button>

        <button
          type="button"
          class="ds-btn ds-btn-subtle ds-btn-sm"
          onclick={() => themeCtrl.toggle()}
          aria-label="Basculer entre thème clair et sombre"
        >
          <AppIcon name={themeCtrl.theme === "dark" ? "sun" : "moon"} size={14} />
          <span>{themeCtrl.theme === "dark" ? "Clair" : "Sombre"}</span>
        </button>
      </div>
    </header>

    <main class="ds-main">
      <ChartsShowcaseSection theme={themeCtrl.theme} loading={loadingDemo} />
      <ComponentsShowcaseSection
        {toasts}
        loading={loadingDemo}
        onOpenPalette={() => (paletteOpen = true)}
      />
      <FoundationsSection theme={themeCtrl.theme} />
    </main>
  </div>
</div>

<CommandPalette
  open={paletteOpen}
  items={paletteItems}
  onOpenChange={(next) => (paletteOpen = next)}
/>
<ToastRegion controller={toasts} />

<style>
  .ds-shell { height: 100vh; display: flex; background: var(--bg); color: var(--text); overflow: hidden; }
  .ds-sidebar { width: 232px; flex-shrink: 0; background: var(--bg-sidebar); border-right: 1px solid var(--border); padding: 14px 10px; display: flex; flex-direction: column; justify-content: space-between; transition: width var(--transition-base); }
  .ds-sidebar.collapsed { width: 64px; }
  .sb-header { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 2px 4px 14px; }
  .sb-brand { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .sb-mark { width: 28px; height: 28px; border-radius: 8px; background: var(--accent); color: #fff; font-weight: 700; font-size: 14px; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .sb-brand-copy { display: flex; flex-direction: column; line-height: 1.2; }
  .sb-brand-copy strong { font-size: 13.5px; color: var(--text); }
  .sb-brand-copy span { font-size: 11px; color: var(--muted); }
  .sb-toggle { width: 28px; padding: 0; }
  .sb-nav { flex: 1; display: flex; flex-direction: column; gap: 4px; }
  .sb-nav-btn { height: 34px; padding: 0 10px; border-radius: 9px; border: 1px solid transparent; background: transparent; color: var(--text-secondary); font-size: 13px; font-weight: 500; display: flex; align-items: center; gap: 10px; cursor: pointer; text-align: left; }
  .ds-sidebar.collapsed .sb-nav-btn { justify-content: center; padding: 0; }
  .sb-nav-btn:hover { background: var(--bg-hover); color: var(--text); }
  .sb-nav-btn.is-active { background: var(--surface); border-color: var(--border-strong); color: var(--text); }
  .sb-footer { padding-top: 12px; border-top: 1px solid var(--border); display: flex; flex-direction: column; gap: 10px; }
  .sb-back { display: inline-flex; align-items: center; gap: 8px; padding: 6px 10px; border-radius: 8px; color: var(--muted); text-decoration: none; font-size: 12.5px; }
  .sb-back:hover { background: var(--bg-hover); color: var(--text); }
  .ds-workspace { flex: 1; min-width: 0; display: flex; flex-direction: column; overflow: hidden; }
  .ds-topbar { height: 54px; flex-shrink: 0; padding: 0 var(--page-margin); border-bottom: 1px solid var(--border); background: var(--bg-topbar); display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .tb-left, .tb-actions { display: flex; align-items: center; gap: 10px; }
  .tb-title { margin: 0; font-size: 15px; font-weight: 600; color: var(--text); }
  .ds-main { flex: 1; min-height: 0; overflow-y: auto; padding: var(--page-margin); display: flex; flex-direction: column; gap: 28px; }
</style>
