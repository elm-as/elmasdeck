<script lang="ts">
  import type { ProviderConnection } from "../cloud/cloud-types";
  import type { MediaAction } from "../media/media-service";
  import type { NowPlayingDisplay } from "../media/now-playing-display";
  import type { NetlifyAccountStatus } from "../netlify/netlify-types";
  import type { IdeTarget } from "../runner/runner-types";
  import type { PreferencesSession } from "../settings/preferences-session.svelte";
  import type { DetectedIde, EnabledModulesDto, SettingsCategoryId } from "../settings/settings-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import type { SideAppId } from "../shell/navigation-types";
  import EmptyState from "../shell/EmptyState.svelte";
  import {
    buildApplicationsCatalog,
    type AppCategoryId,
    type CatalogAppEntry,
  } from "./applications-catalog";

  interface Props {
    enabledModules: EnabledModulesDto;
    detectedIdes: readonly DetectedIde[];
    activeIde: IdeTarget;
    activeRootPath: string;
    spotifyConnected: boolean;
    nowPlaying: NowPlayingDisplay;
    netlifyAccount: NetlifyAccountStatus | null;
    netlifySitesCount: number;
    cloudProviders: readonly ProviderConnection[];
    preferences: PreferencesSession;
    onToggleSideApp: (app: SideAppId) => void;
    onMediaAction: (action: MediaAction) => void;
    onOpenWorkspaceInIde: (ide: IdeTarget) => void;
    onSetDefaultIde: (ide: IdeTarget) => void;
    onOpenConsole: (title: string, url: string, group: "cloud" | "custom") => void;
    onOpenInfraNetlify: () => void;
    onOpenSettingsCategory: (category: SettingsCategoryId) => void;
    onOpenExternal: (url: string) => void;
  }

  let {
    enabledModules,
    detectedIdes,
    activeIde,
    activeRootPath,
    spotifyConnected,
    nowPlaying,
    netlifyAccount,
    netlifySitesCount,
    cloudProviders,
    preferences,
    onToggleSideApp,
    onMediaAction,
    onOpenWorkspaceInIde,
    onSetDefaultIde,
    onOpenConsole,
    onOpenInfraNetlify,
    onOpenSettingsCategory,
    onOpenExternal,
  }: Props = $props();

  let category = $state<AppCategoryId>("all");
  let query = $state("");

  let catalog = $derived(
    buildApplicationsCatalog({
      enabledModules,
      detectedIdes,
      activeIde,
      spotifyConnected,
      nowPlaying,
      netlifyAccount,
      netlifySitesCount,
      cloudProviders,
    }),
  );

  let favoriteIds = $derived(
    new Set(preferences.prefs.favorites.filter((f) => f.kind === "app").map((f) => f.id)),
  );

  let visibleApps = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return catalog.filter((app) => {
      if (category === "favorites" && !favoriteIds.has(app.id)) return false;
      if (category !== "all" && category !== "favorites" && app.category !== category) return false;
      return !q || app.name.toLowerCase().includes(q) || app.categoryLabel.toLowerCase().includes(q);
    });
  });

  function runPrimary(app: CatalogAppEntry) {
    if (app.id === "app-spotify") onToggleSideApp("spotify");
    else if (app.id === "app-discord") onToggleSideApp("discord");
    else if (app.rawIdeId) onOpenWorkspaceInIde(app.rawIdeId as IdeTarget);
    else if (app.externalUrl) onOpenConsole(app.name, app.externalUrl, "cloud");
  }

  function runSecondary(app: CatalogAppEntry) {
    if (app.id === "app-spotify" || app.id.startsWith("app-cloud-")) {
      onOpenSettingsCategory("integrations");
    } else if (app.id === "app-discord" && app.externalUrl) {
      onOpenConsole("Discord", app.externalUrl, "custom");
    } else if (app.id === "app-netlify") {
      onOpenInfraNetlify();
    } else if (app.rawIdeId) {
      onSetDefaultIde(app.rawIdeId as IdeTarget);
    }
  }
</script>

<section class="view">
  <header class="view-toolbar">
    <div class="view-toolbar-group">
      <h2 class="sr-only">Applications</h2>
      <div class="segmented" role="group" aria-label="Catégories d'applications">
        <button type="button" class:active={category === "all"} onclick={() => (category = "all")}>
          Toutes <span class="tabular">{catalog.length}</span>
        </button>
        <button type="button" class:active={category === "media_comm"} onclick={() => (category = "media_comm")}>
          Audio & Social
        </button>
        <button type="button" class:active={category === "editors"} onclick={() => (category = "editors")}>
          IDE
        </button>
        <button type="button" class:active={category === "cloud"} onclick={() => (category = "cloud")}>
          Cloud
        </button>
        <button type="button" class:active={category === "favorites"} onclick={() => (category = "favorites")}>
          Favoris
        </button>
      </div>
    </div>

    <div class="view-toolbar-group">
      <div class="search-wrap">
        <AppIcon name="search" size={13} class="search-icon" />
        <input class="search-field" type="search" bind:value={query} placeholder="Rechercher…" />
      </div>
      <button type="button" class="btn btn-ghost" onclick={() => onOpenSettingsCategory("integrations")}>
        Modules
      </button>
    </div>
  </header>

  <div class="view-body">
    {#if visibleApps.length === 0}
      <EmptyState
        icon="applications"
        title="Aucune application dans ce filtre"
        description="Activez des modules dans Paramètres ou changez de catégorie."
        actionLabel="Ouvrir Intégrations"
        onAction={() => onOpenSettingsCategory("integrations")}
      />
    {:else}
      <div class="apps-grid">
        {#each visibleApps as app (app.id)}
          {@const isFav = favoriteIds.has(app.id)}
          {@const isIdle = app.statusTone === "idle"}
          <article class="surface-card app-card" class:dimmed={isIdle}>
            <div class="app-top">
              <div class="app-identity">
                <span class="app-glyph">
                  <AppIcon name={app.icon} size={16} />
                </span>
                <div class="app-titles">
                  <div class="name-row">
                    <h3>{app.name}</h3>
                    <span class="status-dot dot-{app.statusTone === 'ok' ? 'ok' : app.statusTone === 'info' ? 'info' : app.statusTone === 'warn' ? 'warn' : 'idle'}" title={app.statusLabel}></span>
                    {#if app.isDefaultIde}
                      <span class="default-tag">Défaut</span>
                    {/if}
                  </div>
                  <p class="app-sub tabular">{app.statusLabel}</p>
                </div>
              </div>

              <button
                type="button"
                class="icon-btn star-btn"
                class:active={isFav}
                title={isFav ? "Retirer des favoris" : "Épingler"}
                aria-label={`Épingler ${app.name}`}
                onclick={() =>
                  preferences.toggleFavorite({
                    id: app.id, kind: "app", label: app.name, target: app.id,
                  })}
              >
                <AppIcon name={isFav ? "star-filled" : "star"} size={13} />
              </button>
            </div>

            <div class="app-foot">
              <div class="foot-left">
                {#if app.id === "app-spotify"}
                  <button type="button" class="icon-btn" aria-label="Précédent" onclick={() => onMediaAction("previous")}>
                    <AppIcon name="prev" size={12} />
                  </button>
                  <button type="button" class="icon-btn" aria-label={nowPlaying.isPlaying ? "Pause" : "Lecture"} onclick={() => onMediaAction("play_pause")}>
                    <AppIcon name={nowPlaying.isPlaying ? "pause" : "play"} size={12} />
                  </button>
                  <button type="button" class="icon-btn" aria-label="Suivant" onclick={() => onMediaAction("next")}>
                    <AppIcon name="next" size={12} />
                  </button>
                {:else if app.externalUrl}
                  <button
                    type="button"
                    class="icon-btn"
                    title="Navigateur externe"
                    aria-label="Ouvrir externe"
                    onclick={() => onOpenExternal(app.externalUrl!)}
                  >
                    <AppIcon name="external-link" size={13} />
                  </button>
                {/if}
                {#if app.secondaryLabel}
                  <button type="button" class="btn btn-ghost btn-sm" onclick={() => runSecondary(app)}>
                    {app.secondaryLabel}
                  </button>
                {/if}
              </div>

              <button
                type="button"
                class="btn btn-sm"
                disabled={!app.canRunPrimary || (Boolean(app.rawIdeId) && !activeRootPath)}
                onclick={() => runPrimary(app)}
              >
                {app.primaryLabel}
              </button>
            </div>
          </article>
        {/each}
      </div>
    {/if}
  </div>
</section>

<style>
  .apps-grid { padding: 20px 24px 32px; display: grid; grid-template-columns: repeat(auto-fill, minmax(290px, 1fr)); gap: 12px; }
  .app-card { padding: 14px 16px; display: flex; flex-direction: column; gap: 14px; transition: border-color var(--transition-fast), opacity var(--transition-fast); }
  .app-card.dimmed { opacity: 0.65; }
  .app-card:hover { border-color: var(--border-strong); opacity: 1; }
  .app-top { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
  .app-identity { display: flex; align-items: center; gap: 11px; min-width: 0; }
  .app-glyph { width: 34px; height: 34px; border-radius: var(--radius-sm); background: var(--bg-elevated); border: 1px solid var(--border-subtle); color: var(--text-secondary); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .app-card:not(.dimmed) .app-glyph { color: var(--accent-text); }
  .app-titles { min-width: 0; }
  .name-row { display: flex; align-items: center; gap: 7px; }
  .name-row h3 { margin: 0; font-size: 13.5px; font-weight: 600; color: var(--text-primary); }
  .default-tag { font-size: 10.5px; padding: 1px 6px; border-radius: var(--radius-xs); background: var(--accent-dim); color: var(--accent-text); font-weight: 500; }
  .app-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--text-muted); }
  .star-btn { opacity: 0.45; }
  .star-btn.active, .app-card:hover .star-btn { opacity: 1; }
  .app-foot { margin-top: auto; padding-top: 10px; border-top: 1px solid var(--border-hairline); display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .foot-left { display: flex; align-items: center; gap: 3px; }
</style>
