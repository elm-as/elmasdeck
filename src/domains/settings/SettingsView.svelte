<script lang="ts">
  import ConnectionsView from "../command-center/ConnectionsView.svelte";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type { ProviderConnection } from "../cloud/cloud-types";
  import type { ConsoleTabsSession } from "../consoles/console-tabs-session.svelte";
  import type { IncidentsSession } from "../infrastructure/incidents-session.svelte";
  import type { NetlifyAccountStatus } from "../netlify/netlify-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import type { AppIconName } from "../shell/app-icons";
  import type { SpotifySession } from "../spotify/spotify-session.svelte";
  import AccountSettingsSection from "./AccountSettingsSection.svelte";
  import ModulesSettingsSection from "./ModulesSettingsSection.svelte";
  import type { PreferencesSession } from "./preferences-session.svelte";
  import type { SettingsSession } from "./settings-session.svelte";
  import type { SettingsCategoryId } from "./settings-types";
  import SettingsAppearanceNavSection from "./SettingsAppearanceNavSection.svelte";
  import SettingsSystemSection from "./SettingsSystemSection.svelte";
  import WorkspaceManagerSection from "./WorkspaceManagerSection.svelte";

  interface Props {
    activeCategory: SettingsCategoryId;
    session: SettingsSession;
    preferences: PreferencesSession;
    dataSources: DataSourceSession;
    toasts: ToastController;
    consolesSession: ConsoleTabsSession;
    incidentsSession: IncidentsSession;
    netlifyAccount: NetlifyAccountStatus | null;
    cloudProviders: readonly ProviderConnection[];
    spotifySession: SpotifySession | null;
    projectsCount: number;
    onSelectCategory: (cat: SettingsCategoryId) => void;
    onOpenProject: (connectionId: string) => void;
    onRefreshNetlify: () => void;
    onRefreshCloud: () => void;
    onOpenCloudKeys?: () => void;
    onOpenFolder: (path: string) => void;
  }

  let {
    activeCategory,
    session,
    preferences,
    dataSources,
    toasts,
    consolesSession,
    incidentsSession,
    netlifyAccount,
    cloudProviders,
    spotifySession,
    projectsCount,
    onSelectCategory,
    onOpenProject,
    onRefreshNetlify,
    onRefreshCloud,
    onOpenCloudKeys,
    onOpenFolder,
  }: Props = $props();

  const CATEGORIES: readonly { id: SettingsCategoryId; label: string; icon: AppIconName }[] = [
    { id: "connections", label: "Connexions BD", icon: "database" },
    { id: "general", label: "Général & Workspaces", icon: "workspace" },
    { id: "appearance", label: "Apparence", icon: "sun" },
    { id: "navigation", label: "Navigation & Widgets", icon: "sidebar-left" },
    { id: "integrations", label: "Modules & Intégrations", icon: "applications" },
    { id: "shortcuts", label: "Raccourcis clavier", icon: "keyboard" },
    { id: "storage", label: "Stockage & Sessions", icon: "database" },
    { id: "notifications", label: "Notifications", icon: "bell" },
    { id: "preferences", label: "Préférences", icon: "sliders" },
    { id: "about", label: "Informations", icon: "info" },
  ];

  let activeMeta = $derived(
    CATEGORIES.find((c) => c.id === activeCategory) ?? CATEGORIES[0],
  );
</script>

<section class="settings-workspace settings-drawer" aria-label="Paramètres de l'application">
  <aside class="settings-rail">
    <div class="rail-head">
      <h2>Paramètres</h2>
      <span>Configuration du poste</span>
    </div>

    <nav class="rail-list" aria-label="Catégories de paramètres">
      {#each CATEGORIES as cat (cat.id)}
        <button
          type="button"
          class="rail-btn"
          class:active={activeCategory === cat.id}
          onclick={() => onSelectCategory(cat.id)}
        >
          <AppIcon name={cat.icon} size={14} />
          <span>{cat.label}</span>
        </button>
      {/each}
    </nav>
  </aside>

  <div class="settings-pane">
    <header class="pane-head">
      <h2>{activeMeta.label}</h2>
    </header>

    {#if session.error}
      <div class="err-banner" role="alert">
        <span>{session.error}</span>
        <button type="button" class="btn btn-ghost btn-sm" onclick={() => session.clearError()}>OK</button>
      </div>
    {/if}

    <div class="pane-content">
      {#if activeCategory === "connections"}
        <ConnectionsView
          {dataSources}
          workspaceRoots={session.workspaces.map((w) => w.rootPath)}
          {toasts}
          {onOpenProject}
        />
      {:else if activeCategory === "general"}
        <div class="surface-card pad-card">
          <WorkspaceManagerSection {session} />
        </div>
      {:else if activeCategory === "appearance" || activeCategory === "navigation" || activeCategory === "notifications" || activeCategory === "preferences"}
        <SettingsAppearanceNavSection
          category={activeCategory}
          {session}
          {preferences}
        />
      {:else if activeCategory === "integrations"}
        <div class="integrations-stack">
          <div class="surface-card pad-card">
            <ModulesSettingsSection {session} />
          </div>
          <div class="surface-card pad-card">
            <AccountSettingsSection
              {netlifyAccount}
              {cloudProviders}
              {spotifySession}
              {onRefreshNetlify}
              {onRefreshCloud}
              {onOpenCloudKeys}
            />
          </div>
        </div>
      {:else}
        <SettingsSystemSection
          category={activeCategory}
          {session}
          {preferences}
          {consolesSession}
          {incidentsSession}
          {projectsCount}
          {onOpenFolder}
        />
      {/if}
    </div>
  </div>
</section>

<style>
  .settings-workspace { height: 100%; display: grid; grid-template-columns: 224px minmax(0, 1fr); min-height: 0; background: var(--bg-canvas); }
  @media (max-width: 820px) { .settings-workspace { grid-template-columns: 1fr; } }
  .settings-rail { background: var(--bg-sidebar); border-right: 1px solid var(--border); padding: 14px 10px; display: flex; flex-direction: column; gap: 12px; overflow-y: auto; }
  .rail-head { padding: 0 8px; }
  .rail-head h2 { margin: 0; font-size: 14.5px; font-weight: 600; color: var(--text-primary); }
  .rail-head span { font-size: 11.5px; color: var(--text-muted); }
  .rail-list { display: flex; flex-direction: column; gap: 2px; }
  .rail-btn { height: 32px; padding: 0 10px; border-radius: var(--radius-sm); border: 1px solid transparent; background: transparent; color: var(--text-secondary); display: flex; align-items: center; gap: 9px; font-size: 12.5px; font-weight: 500; text-align: left; cursor: pointer; transition: background-color var(--transition-fast), color var(--transition-fast); }
  .rail-btn:hover { background: var(--bg-hover-subtle); color: var(--text-primary); }
  .rail-btn.active { background: var(--bg-elevated); border-color: var(--border-subtle); color: var(--text-primary); }
  .rail-btn.active :global(svg) { color: var(--accent-text); }
  .settings-pane { min-width: 0; min-height: 0; overflow-y: auto; padding: 20px 28px 36px; display: flex; flex-direction: column; gap: 16px; }
  .pane-head h2 { margin: 0; font-size: 17px; font-weight: 600; letter-spacing: -0.015em; }
  .pane-content { max-width: 780px; width: 100%; }
  .pad-card { padding: 16px 18px; }
  .integrations-stack { display: flex; flex-direction: column; gap: 14px; }
  .err-banner { max-width: 780px; padding: 8px 12px; border-radius: var(--radius-sm); background: var(--status-err-dim); border: 1px solid var(--status-err-border); color: var(--status-err-text); display: flex; align-items: center; justify-content: space-between; font-size: 12px; }
</style>
