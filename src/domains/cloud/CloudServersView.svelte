<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import EmptyState from "../shell/EmptyState.svelte";
  import StatusBadge from "../shell/StatusBadge.svelte";
  import CloudKeysDrawer from "./CloudKeysDrawer.svelte";
  import { PROVIDER_META, triggerRenderDeploy } from "./cloud-service";
  import type { CloudOverview, CloudProviderId, CloudServiceItem } from "./cloud-types";

  interface Props {
    cloudOverview: CloudOverview | null;
    embedded?: boolean;
    isLoading?: boolean;
    showKeys?: boolean;
    onKeysOpenChange?: (open: boolean) => void;
    onRefreshCloud: () => void;
    onOpenExternal: (url: string) => void;
    onOpenInConsole: (title: string, url: string) => void;
  }

  let {
    cloudOverview,
    embedded = false,
    isLoading = false,
    showKeys,
    onKeysOpenChange,
    onRefreshCloud,
    onOpenExternal,
    onOpenInConsole,
  }: Props = $props();

  const PROVIDERS: CloudProviderId[] = ["render", "railway", "supabase", "vercel"];

  let activeFilter = $state<"all" | CloudProviderId>("all");
  let query = $state("");
  let internalShowKeys = $state(false);
  let deployingId = $state<string | null>(null);
  let feedback = $state<{ msg: string; err: boolean } | null>(null);

  let keysOpen = $derived(showKeys !== undefined ? showKeys : internalShowKeys);

  function setKeysOpen(next: boolean) {
    internalShowKeys = next;
    onKeysOpenChange?.(next);
  }

  let services = $derived(cloudOverview?.services ?? []);
  let visibleServices = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return services.filter((s) => {
      if (activeFilter !== "all" && s.provider !== activeFilter) return false;
      return !q || s.name.toLowerCase().includes(q) || s.kind.toLowerCase().includes(q);
    });
  });

  function getProviderState(id: CloudProviderId) {
    return cloudOverview?.providers.find((p) => p.provider === id) ?? null;
  }

  async function handleRedeploy(svc: CloudServiceItem) {
    deployingId = svc.id;
    feedback = null;
    try {
      await triggerRenderDeploy(svc.id);
      feedback = { msg: `Déploiement déclenché pour ${svc.name}.`, err: false };
      onRefreshCloud();
    } catch (err) {
      feedback = { msg: err instanceof Error ? err.message : String(err), err: true };
    } finally {
      deployingId = null;
    }
  }
</script>

<section class="view">
  <header class="view-toolbar">
    <div class="view-toolbar-group">
      {#if !embedded}
        <h2 class="view-title">Serveurs Cloud</h2>
      {/if}
      <div class="segmented" role="group" aria-label="Filtrer par fournisseur cloud">
        <button type="button" class:active={activeFilter === "all"} onclick={() => (activeFilter = "all")}>
          Tous <span class="tabular">{services.length}</span>
        </button>
        {#each PROVIDERS as id (id)}
          {@const conn = getProviderState(id)}
          <button type="button" class:active={activeFilter === id} onclick={() => (activeFilter = id)}>
            <span class="status-dot {conn?.configured ? (conn.error ? 'dot-err' : 'dot-ok') : 'dot-idle'}"></span>
            <span>{PROVIDER_META[id].label}</span>
            {#if conn?.configured}<span class="tabular cell-sub">{conn.count}</span>{/if}
          </button>
        {/each}
      </div>
    </div>

    <div class="view-toolbar-group">
      <div class="search-wrap">
        <AppIcon name="search" size={13} class="search-icon" />
        <input class="search-field" type="search" bind:value={query} placeholder="Rechercher un service…" />
      </div>
      <button type="button" class="btn {keysOpen ? 'btn-soft' : ''}" onclick={() => setKeysOpen(!keysOpen)}>
        Clés API
      </button>
      <button type="button" class="btn" disabled={isLoading} onclick={onRefreshCloud}>
        <AppIcon name="refresh" size={13} />
        <span>Sync</span>
      </button>
    </div>
  </header>

  {#if feedback}
    <div class="feedback-bar" class:is-err={feedback.err}>{feedback.msg}</div>
  {/if}

  {#if keysOpen}
    <CloudKeysDrawer
      providers={cloudOverview?.providers ?? []}
      onSaved={(msg) => {
        feedback = { msg, err: false };
        onRefreshCloud();
      }}
      onError={(msg) => (feedback = { msg, err: true })}
    />
  {/if}

  <div class="view-body cloud-pad" aria-busy={isLoading}>
    <div class="provider-strip">
      {#each PROVIDERS as id (id)}
        {@const conn = getProviderState(id)}
        <button
          type="button"
          class="surface-card prov-chip"
          class:selected={activeFilter === id}
          onclick={() => (activeFilter = activeFilter === id ? "all" : id)}
        >
          <span class="status-dot {conn?.configured ? (conn.error ? 'dot-err' : 'dot-ok') : 'dot-idle'}"></span>
          <span class="prov-name">{PROVIDER_META[id].label}</span>
          <span class="prov-meta tabular">
            {conn?.configured ? `${conn.count} svc` : "Non connecté"}
          </span>
        </button>
      {/each}
    </div>

    {#if isLoading && services.length === 0}
      <table class="data-table" data-skeleton>
        <thead>
          <tr>
            <th>Service</th>
            <th>Fournisseur</th>
            <th>Type & Région</th>
            <th>Disponibilité</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each [0, 1, 2, 3] as idx (idx)}
            <tr>
              <td><div class="skeleton skeleton-line med"></div></td>
              <td><div class="skeleton skeleton-pill"></div></td>
              <td><div class="skeleton skeleton-line short"></div></td>
              <td><div class="skeleton skeleton-pill"></div></td>
              <td></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else if visibleServices.length === 0}
      <EmptyState
        icon="cloud"
        title="Aucun service cloud actif"
        description="Configurez une clé API Render, Railway, Supabase ou Vercel pour remonter l'état réel de vos services."
        actionLabel="Configurer les clés API"
        onAction={() => setKeysOpen(true)}
      />
    {:else}
      <div class="surface-card table-frame">
        <table class="data-table">
        <thead>
          <tr>
            <th>Service & Endpoint</th>
            <th>Fournisseur</th>
            <th>Type & Région</th>
            <th>Disponibilité</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each visibleServices as svc (svc.provider + svc.id)}
            <tr>
              <td>
                <div class="cell-title">{svc.name}</div>
                {#if svc.url}
                  <button type="button" class="link-text tabular" onclick={() => onOpenExternal(svc.url!)}>
                    {svc.url.replace(/^https?:\/\//, "")}
                  </button>
                {:else}
                  <span class="cell-sub">Endpoint privé</span>
                {/if}
              </td>
              <td>
                <StatusBadge tone="info">{PROVIDER_META[svc.provider].label}</StatusBadge>
              </td>
              <td class="cell-sub tabular">
                {svc.kind}{svc.region ? ` · ${svc.region}` : ""}
              </td>
              <td>
                <StatusBadge tone={svc.ok ? "ok" : "err"} dot>{svc.status}</StatusBadge>
              </td>
              <td>
                <div class="hover-actions">
                  {#if svc.canRedeploy}
                    <button
                      type="button"
                      class="btn btn-accent btn-sm"
                      disabled={deployingId === svc.id}
                      onclick={() => void handleRedeploy(svc)}
                    >
                      {deployingId === svc.id ? "Envoi…" : "Redéployer"}
                    </button>
                  {/if}
                  {#if svc.dashboardUrl}
                    <button
                      type="button"
                      class="btn btn-soft btn-sm"
                      onclick={() => onOpenInConsole(`${PROVIDER_META[svc.provider].label} · ${svc.name}`, svc.dashboardUrl!)}
                    >
                      Console
                    </button>
                    <button
                      type="button"
                      class="icon-btn"
                      title="Ouvrir dans le navigateur"
                      aria-label="Ouvrir dans le navigateur"
                      onclick={() => onOpenExternal(svc.dashboardUrl!)}
                    >
                      <AppIcon name="external-link" size={13} />
                    </button>
                  {/if}
                </div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      </div>
    {/if}
  </div>
</section>

<style>
  .cloud-pad { padding: 16px 20px 28px; display: flex; flex-direction: column; gap: 14px; }
  .cloud-pad > :global(*) { flex-shrink: 0; }
  .provider-strip { display: grid; grid-template-columns: repeat(auto-fit, minmax(155px, 1fr)); gap: 10px; }
  .prov-chip { padding: 10px 14px; display: flex; align-items: center; gap: 8px; cursor: pointer; text-align: left; transition: border-color var(--transition-fast), background-color var(--transition-fast); }
  .prov-chip:hover { border-color: var(--border-strong); background: var(--bg-surface-hover); }
  .prov-chip.selected { border-color: var(--accent-border); background: var(--accent-dim); }
  .prov-name { font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .prov-meta { margin-left: auto; font-size: 11px; color: var(--text-muted); }
  .table-frame { overflow: hidden; }

  .feedback-bar {
    padding: 7px 20px;
    background: var(--accent-dim);
    border-bottom: 1px solid var(--accent-border);
    color: var(--accent-text);
    font-size: 12px;
  }

  .feedback-bar.is-err {
    background: var(--status-err-dim);
    border-color: var(--status-err-border);
    color: var(--status-err-text);
  }
</style>
