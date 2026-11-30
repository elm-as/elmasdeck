<script lang="ts">
  import type { SiteHealth } from "../health/health-types";
  import { classifyEndpointHealth } from "../infrastructure/incidents-session.svelte";
  import type { ProjectEntry } from "../inventory/inventory-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import EmptyState from "../shell/EmptyState.svelte";
  import StatusBadge from "../shell/StatusBadge.svelte";
  import { resolveSiteLiveUrl } from "./netlify-service";
  import type { NetlifyAccountStatus, NetlifySiteSummary } from "./netlify-types";
  import { formatRelativeTime } from "./relative-time";

  type SiteFilter = "all" | "ok" | "issues" | "local";
  type SiteSort = "name" | "latency" | "deploy";

  interface Props {
    account: NetlifyAccountStatus | null;
    sites: readonly NetlifySiteSummary[];
    localBySiteId: ReadonlyMap<string, ProjectEntry>;
    healthByUrl: ReadonlyMap<string, SiteHealth>;
    selectedSiteId: string | null;
    embedded?: boolean;
    isLoading?: boolean;
    onSelectSite: (site: NetlifySiteSummary) => void;
    onOpenAdmin: (site: NetlifySiteSummary, local?: ProjectEntry) => void;
    onOpenUrl: (url: string) => void;
    onOpenIde: (path: string) => void;
    onOpenFolder: (path: string) => void;
    onRunLocal: (project: ProjectEntry) => void;
  }

  let {
    account,
    sites,
    localBySiteId,
    healthByUrl,
    selectedSiteId,
    embedded = false,
    isLoading = false,
    onSelectSite,
    onOpenAdmin,
    onOpenUrl,
    onOpenIde,
    onOpenFolder,
    onRunLocal,
  }: Props = $props();

  let query = $state("");
  let filter = $state<SiteFilter>("all");
  let sortBy = $state<SiteSort>("name");

  function hasIssue(site: NetlifySiteSummary): boolean {
    const health = healthByUrl.get(resolveSiteLiveUrl(site));
    return health?.ok === false || site.publishedDeploy?.state === "error";
  }

  let issueCount = $derived(sites.filter(hasIssue).length);

  let visibleSites = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const filtered = sites.filter((site) => {
      if (filter === "issues" && !hasIssue(site)) return false;
      if (filter === "ok" && hasIssue(site)) return false;
      if (filter === "local" && !localBySiteId.has(site.id)) return false;
      return !q || site.name.toLowerCase().includes(q) || site.url.toLowerCase().includes(q);
    });

    return [...filtered].sort((a, b) => {
      if (sortBy === "latency") {
        const la = healthByUrl.get(resolveSiteLiveUrl(a))?.latencyMs ?? 99999;
        const lb = healthByUrl.get(resolveSiteLiveUrl(b))?.latencyMs ?? 99999;
        return la - lb;
      }
      if (sortBy === "deploy") {
        const da = a.publishedDeploy?.createdAt ?? "";
        const db = b.publishedDeploy?.createdAt ?? "";
        return db.localeCompare(da);
      }
      return a.name.localeCompare(b.name);
    });
  });

  function stop(event: Event, action: () => void) {
    event.stopPropagation();
    action();
  }
</script>

<section class="view">
  <header class="view-toolbar">
    <div class="view-toolbar-group">
      {#if !embedded}
        <h2 class="view-title">Sites Netlify</h2>
      {/if}
      <div class="segmented" role="group" aria-label="Filtrer les sites">
        <button type="button" class:active={filter === "all"} onclick={() => (filter = "all")}>
          Tous <span class="tabular">{sites.length}</span>
        </button>
        <button type="button" class:active={filter === "ok"} onclick={() => (filter = "ok")}>
          Opérationnels
        </button>
        <button type="button" class:active={filter === "issues"} onclick={() => (filter = "issues")}>
          Incidents <span class="tabular">{issueCount}</span>
        </button>
        <button type="button" class:active={filter === "local"} onclick={() => (filter = "local")}>
          Liés localement
        </button>
      </div>
    </div>

    <div class="view-toolbar-group">
      <select class="field-select" bind:value={sortBy} aria-label="Trier les sites">
        <option value="name">Tri : Nom</option>
        <option value="latency">Tri : Latence</option>
        <option value="deploy">Tri : Dernier déploiement</option>
      </select>
      <div class="search-wrap">
        <AppIcon name="search" size={13} class="search-icon" />
        <input class="search-field" type="search" bind:value={query} placeholder="Filtrer nom ou domaine…" />
      </div>
    </div>
  </header>

  <div class="view-body" aria-busy={isLoading}>
    {#if isLoading && sites.length === 0}
      <table class="data-table" data-skeleton>
        <thead>
          <tr>
            <th>Site & Domaine</th>
            <th>Environnement</th>
            <th>État HTTP</th>
            <th>Réponse</th>
            <th>Dernier déploiement</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each [0, 1, 2, 3] as idx (idx)}
            <tr>
              <td><div class="skeleton skeleton-line med"></div></td>
              <td><div class="skeleton skeleton-pill"></div></td>
              <td><div class="skeleton skeleton-pill"></div></td>
              <td><div class="skeleton skeleton-line short"></div></td>
              <td><div class="skeleton skeleton-line short"></div></td>
              <td></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else if account && !account.authenticated}
      <EmptyState
        icon="netlify"
        title="Netlify non authentifié"
        description="Exécutez netlify login dans votre terminal ou définissez NETLIFY_AUTH_TOKEN, puis actualisez le workspace."
      />
    {:else if visibleSites.length === 0}
      <EmptyState
        icon="globe"
        title="Aucun site correspondant"
        description="Modifiez vos critères de recherche ou de filtrage."
      />
    {:else}
      <div class="table-pad">
        <div class="surface-card table-frame">
          <table class="data-table">
        <thead>
          <tr>
            <th>Site & Domaine</th>
            <th>Environnement</th>
            <th>État HTTP</th>
            <th>Temps de réponse</th>
            <th>Dernier déploiement</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each visibleSites as site (site.id)}
            {@const liveUrl = resolveSiteLiveUrl(site)}
            {@const local = localBySiteId.get(site.id)}
            {@const diag = classifyEndpointHealth(healthByUrl.get(liveUrl))}
            {@const deploy = site.publishedDeploy}
            <tr
              class="clickable"
              class:selected={selectedSiteId === site.id}
              onclick={() => onSelectSite(site)}
            >
              <td>
                <div class="site-cell">
                  <div class="cell-title" title={local?.relativePath}>
                    <span>{site.name}</span>
                    {#if local}
                      <span class="badge">Local</span>
                    {/if}
                  </div>
                  <button
                    type="button"
                    class="link-text tabular"
                    onclick={(e) => stop(e, () => onOpenUrl(liveUrl))}
                  >
                    {liveUrl.replace(/^https?:\/\//, "")}
                  </button>
                </div>
              </td>
              <td>
                <span class="cell-sub tabular">{deploy?.branch ?? site.repoBranch ?? "main"}</span>
              </td>
              <td>
                {#if diag.state === "operational"}
                  <StatusBadge tone="ok" dot mono>{diag.label}</StatusBadge>
                {:else if diag.state === "http_error"}
                  <StatusBadge tone="err" dot mono title={diag.detail}>{diag.label}</StatusBadge>
                {:else if diag.state === "network_error"}
                  <StatusBadge tone="warn" dot title={diag.detail}>Injoignable</StatusBadge>
                {:else}
                  <StatusBadge tone="idle">En attente</StatusBadge>
                {/if}
              </td>
              <td class="tabular cell-sub">
                {diag.latencyMs !== null ? `${diag.latencyMs} ms` : "—"}
              </td>
              <td>
                {#if deploy?.state === "error"}
                  <StatusBadge tone="err">Build en échec</StatusBadge>
                {:else if deploy}
                  <div class="deploy-meta">
                    <span class="tabular cell-sub">{formatRelativeTime(deploy.createdAt)}</span>
                    {#if deploy.title}
                      <span class="deploy-commit" title={deploy.title}>{deploy.title}</span>
                    {/if}
                  </div>
                {:else}
                  <span class="cell-sub">—</span>
                {/if}
              </td>
              <td>
                <div class="hover-actions">
                  {#if local?.hasAdminRoute}
                    <button type="button" class="btn btn-ghost btn-sm" onclick={(e) => stop(e, () => onOpenAdmin(site, local))}>
                      Admin
                    </button>
                  {/if}
                  {#if local}
                    <button type="button" class="btn btn-ghost btn-sm" onclick={(e) => stop(e, () => onOpenIde(local.path))}>
                      IDE
                    </button>
                    <button type="button" class="btn btn-ghost btn-sm" onclick={(e) => stop(e, () => onOpenFolder(local.path))}>
                      Dossier
                    </button>
                    {#if local.devCommand}
                      <button type="button" class="btn btn-soft btn-sm" onclick={(e) => stop(e, () => onRunLocal(local))}>
                        Dev
                      </button>
                    {/if}
                  {/if}
                </div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
        </div>
      </div>
    {/if}
  </div>
</section>

<style>
  .table-pad { padding: 16px 20px 28px; }
  .table-frame { overflow: hidden; }
  .site-cell { display: flex; flex-direction: column; align-items: flex-start; gap: 2px; }
  .deploy-meta { display: flex; flex-direction: column; gap: 1px; max-width: 210px; }
  .deploy-commit { font-size: 11px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
