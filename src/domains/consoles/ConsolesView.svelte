<script lang="ts">
  import type { AdminPortalEntry } from "../admin-portal/admin-portal-types";
  import { PROVIDER_META } from "../cloud/cloud-service";
  import type { CloudServiceItem } from "../cloud/cloud-types";
  import EmbeddedWebStage from "../embedded-view/EmbeddedWebStage.svelte";
  import { navigateEmbeddedView } from "../embedded-view/embedded-view-service";
  import type { ActivePort } from "../health/health-types";
  import type { PreferencesSession } from "../settings/preferences-session.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import ConsoleCatalogGrid from "./ConsoleCatalogGrid.svelte";
  import type { ConsoleTabsSession } from "./console-tabs-session.svelte";
  import { CONSOLE_GROUP_META, type ConsoleCandidate, type ConsoleGroupId } from "./console-types";

  interface Props {
    session: ConsoleTabsSession;
    preferences: PreferencesSession;
    portals: readonly AdminPortalEntry[];
    cloudServices: readonly CloudServiceItem[];
    activePorts: readonly ActivePort[];
    isProbing: boolean;
    suspended?: boolean;
    onReprobe: () => void;
    onOpenExternal: (url: string) => void;
    onOpenIde: (path: string) => void;
  }

  let {
    session,
    preferences,
    portals,
    cloudServices,
    activePorts,
    isProbing,
    suspended = false,
    onReprobe,
    onOpenExternal,
    onOpenIde,
  }: Props = $props();

  let favoriteIds = $derived(
    new Set(
      preferences.prefs.favorites
        .filter((f) => f.kind === "console")
        .map((f) => f.id),
    ),
  );

  let candidates = $derived.by((): ConsoleCandidate[] => {
    const list: ConsoleCandidate[] = [];

    for (const p of portals) {
      if (!p.detectedLocally && !p.probe?.reachable && portals.length > 12) continue;
      list.push({
        id: `cns-admin-${p.siteId}`,
        title: `${p.siteName} /admin`,
        subtitle: p.localRelativePath ?? "Portail d'administration",
        url: p.adminUrl,
        group: "admin",
        reachable: p.probe ? p.probe.reachable : null,
        statusCode: p.probe?.statusCode ?? null,
        latencyMs: p.latencyMs,
        localPath: p.localPath,
      });
    }

    for (const svc of cloudServices) {
      if (!svc.dashboardUrl) continue;
      list.push({
        id: `cns-cloud-${svc.provider}-${svc.id}`,
        title: `${PROVIDER_META[svc.provider].label} · ${svc.name}`,
        subtitle: svc.kind,
        url: svc.dashboardUrl,
        group: "cloud",
        reachable: svc.ok,
        statusCode: null,
        latencyMs: null,
        localPath: null,
      });
    }

    for (const port of activePorts) {
      list.push({
        id: `cns-port-${port.port}`,
        title: `${port.processName} :${port.port}`,
        subtitle: `PID ${port.pid}`,
        url: `http://localhost:${port.port}`,
        group: "local",
        reachable: true,
        statusCode: null,
        latencyMs: null,
        localPath: null,
      });
    }

    return list;
  });

  function handleOpenCandidate(item: ConsoleCandidate) {
    session.openOrFocusTab({
      id: item.id,
      title: item.title,
      url: item.url,
      group: item.group,
    });
  }

  function handleCustomUrl(url: string, group: ConsoleGroupId) {
    const cleanTitle = url.trim().replace(/^https?:\/\//i, "").split("/")[0] || "Console";
    session.openOrFocusTab({ title: cleanTitle, url, group });
  }

  function handleStepHistory(delta: -1 | 1) {
    const active = session.activeTab;
    const nextUrl = session.stepHistory(delta);
    if (active && nextUrl) {
      void navigateEmbeddedView(active.viewId, nextUrl).catch(() => {});
    }
  }
</script>

<section class="consoles-workspace">
  {#if session.tabs.length > 0}
    <nav class="browser-tabstrip" aria-label="Onglets de consoles">
      <button
        type="button"
        class="catalog-tab"
        class:active={session.showCatalog}
        onclick={() => session.openCatalog()}
      >
        <AppIcon name="grid" size={13} />
        <span>Catalogue</span>
      </button>

      <div class="open-tabs">
        {#each session.tabs as tab (tab.id)}
          {@const isCurrent = !session.showCatalog && session.activeTabId === tab.id}
          <div class="tab-pill" class:active={isCurrent}>
            <button
              type="button"
              class="tab-select"
              onclick={() => session.selectTab(tab.id)}
            >
              <span class="group-dot grp-{tab.group}" title={CONSOLE_GROUP_META[tab.group].label}></span>
              <span class="tab-label">{tab.title}</span>
            </button>
            <button
              type="button"
              class="tab-close"
              title="Fermer l'onglet"
              aria-label={`Fermer ${tab.title}`}
              onclick={() => session.closeTab(tab.id)}
            >
              <AppIcon name="close" size={11} />
            </button>
          </div>
        {/each}
      </div>

      <button
        type="button"
        class="icon-btn new-tab-btn"
        title="Ouvrir une autre console"
        aria-label="Ouvrir le catalogue de consoles"
        onclick={() => session.openCatalog()}
      >
        <AppIcon name="plus" size={13} />
      </button>
    </nav>
  {/if}

  <div class="consoles-stage">
    {#if session.activeTab}
      {@const active = session.activeTab}
      {@const favId = active.id}
      <EmbeddedWebStage
        viewId={active.viewId}
        title={active.title}
        url={active.url}
        canGoBack={active.historyIndex > 0}
        canGoForward={active.historyIndex < active.history.length - 1}
        isFavorite={preferences.isFavorite(favId)}
        {suspended}
        {onOpenExternal}
        onUrlCommit={(next) => void session.navigateActiveTab(next)}
        onStepHistory={handleStepHistory}
        onToggleFavorite={() =>
          preferences.toggleFavorite({
            id: favId,
            kind: "console",
            label: active.title,
            target: active.url,
          })}
        onBack={() => session.openCatalog()}
      />
    {:else}
      <ConsoleCatalogGrid
        {candidates}
        history={session.history}
        {favoriteIds}
        {isProbing}
        onOpenCandidate={handleOpenCandidate}
        onOpenCustomUrl={handleCustomUrl}
        onToggleFavorite={(item) =>
          preferences.toggleFavorite({
            id: item.id,
            kind: "console",
            label: item.title,
            target: item.url,
          })}
        {onOpenExternal}
        {onOpenIde}
        {onReprobe}
        onClearHistory={() => session.clearHistory()}
      />
    {/if}
  </div>
</section>

<style>
  .consoles-workspace { height: 100%; display: flex; flex-direction: column; min-height: 0; }
  .browser-tabstrip { height: 38px; padding: 0 10px; background: var(--bg-sidebar); border-bottom: 1px solid var(--border-subtle); display: flex; align-items: center; gap: 6px; flex-shrink: 0; overflow-x: auto; }
  .catalog-tab { height: 26px; padding: 0 10px; border-radius: var(--radius-sm); border: 1px solid transparent; background: transparent; color: var(--text-secondary); display: inline-flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 500; cursor: pointer; flex-shrink: 0; }
  .catalog-tab:hover { color: var(--text-primary); background: var(--bg-hover-subtle); }
  .catalog-tab.active { background: var(--bg-elevated); border-color: var(--border-subtle); color: var(--text-primary); }
  .open-tabs { display: flex; align-items: center; gap: 4px; min-width: 0; overflow-x: auto; }
  .tab-pill { height: 27px; max-width: 210px; padding: 0 4px 0 9px; border-radius: var(--radius-sm); border: 1px solid var(--border-hairline); background: var(--bg-surface); display: inline-flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .tab-pill.active { background: var(--bg-elevated); border-color: var(--accent-border); }
  .tab-select { border: none; background: none; padding: 0; color: var(--text-secondary); display: inline-flex; align-items: center; gap: 7px; min-width: 0; font-size: 12px; cursor: pointer; }
  .tab-pill.active .tab-select { color: var(--text-primary); font-weight: 500; }
  .tab-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 145px; }
  .tab-close { width: 20px; height: 20px; border-radius: var(--radius-xs); border: none; background: transparent; color: var(--text-muted); display: inline-flex; align-items: center; justify-content: center; cursor: pointer; }
  .tab-close:hover { background: var(--bg-hover); color: var(--text-primary); }
  .group-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .grp-admin { background: var(--accent); }
  .grp-cloud { background: var(--status-info); }
  .grp-local { background: var(--status-ok); }
  .grp-custom { background: var(--text-muted); }
  .consoles-stage { flex: 1; min-height: 0; display: flex; flex-direction: column; }
</style>
