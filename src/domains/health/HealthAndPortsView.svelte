<script lang="ts">
  import { classifyEndpointHealth } from "../infrastructure/incidents-session.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import EmptyState from "../shell/EmptyState.svelte";
  import StatusBadge from "../shell/StatusBadge.svelte";
  import type { ActivePort, SiteHealth } from "./health-types";

  type SubMode = "sites" | "ports";
  type ProbeFilter = "all" | "http_error" | "network_error" | "operational";

  interface Props {
    healthChecks: readonly SiteHealth[];
    activePorts: readonly ActivePort[];
    embedded?: boolean;
    isChecking: boolean;
    onRunChecks: () => void;
    onOpenUrl: (url: string) => void;
    onOpenPortConsole?: (title: string, url: string) => void;
  }

  let {
    healthChecks,
    activePorts,
    embedded = false,
    isChecking,
    onRunChecks,
    onOpenUrl,
    onOpenPortConsole,
  }: Props = $props();

  let tab = $state<SubMode>("sites");
  let probeFilter = $state<ProbeFilter>("all");
  let query = $state("");

  let onlineCount = $derived(healthChecks.filter((h) => h.ok).length);
  let httpErrCount = $derived(healthChecks.filter((h) => !h.ok && h.statusCode !== null).length);
  let netErrCount = $derived(healthChecks.filter((h) => !h.ok && h.statusCode === null).length);
  let avgLatencyMs = $derived.by(() => {
    const valid = healthChecks.filter((h) => h.ok && (h.latencyMs ?? 0) > 0);
    if (valid.length === 0) return null;
    return Math.round(valid.reduce((sum, h) => sum + (h.latencyMs ?? 0), 0) / valid.length);
  });

  let filteredChecks = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return [...healthChecks]
      .filter((check) => {
        const diag = classifyEndpointHealth(check);
        if (probeFilter !== "all" && diag.state !== probeFilter) return false;
        return !q || check.url.toLowerCase().includes(q);
      })
      .sort((a, b) => {
        if (a.ok !== b.ok) return a.ok ? 1 : -1;
        return (b.latencyMs ?? 0) - (a.latencyMs ?? 0);
      });
  });

  let filteredPorts = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return activePorts.filter(
      (p) => !q || String(p.port).includes(q) || p.processName.toLowerCase().includes(q),
    );
  });

  function processKind(name: string): string {
    const low = name.toLowerCase();
    if (low.includes("node") || low.includes("bun") || low.includes("deno")) return "Node / JS";
    if (low.includes("python")) return "Python";
    if (low.includes("cargo") || low.includes("elmas")) return "Rust";
    if (low.includes("postgres") || low.includes("mysql") || low.includes("redis")) return "Base de données";
    return "Système";
  }
</script>

<section class="view">
  <header class="view-toolbar">
    <div class="view-toolbar-group">
      {#if !embedded}
        <h2 class="sr-only">Santé HTTP & Ports</h2>
      {/if}
      <div class="segmented" role="group" aria-label="Vue Santé ou Ports">
        <button type="button" class:active={tab === "sites"} onclick={() => (tab = "sites")}>
          Sondes HTTP <span class="tabular">{onlineCount}/{healthChecks.length}</span>
        </button>
        <button type="button" class:active={tab === "ports"} onclick={() => (tab = "ports")}>
          Ports TCP <span class="tabular">{activePorts.length}</span>
        </button>
      </div>

      {#if tab === "sites" && (httpErrCount > 0 || netErrCount > 0)}
        <div class="segmented" role="group" aria-label="Filtrer par diagnostic">
          <button type="button" class:active={probeFilter === "all"} onclick={() => (probeFilter = "all")}>Tout</button>
          {#if httpErrCount > 0}
            <button type="button" class:active={probeFilter === "http_error"} onclick={() => (probeFilter = "http_error")}>
              HTTP <span class="tabular">{httpErrCount}</span>
            </button>
          {/if}
          {#if netErrCount > 0}
            <button type="button" class:active={probeFilter === "network_error"} onclick={() => (probeFilter = "network_error")}>
              Réseau <span class="tabular">{netErrCount}</span>
            </button>
          {/if}
        </div>
      {/if}
    </div>

    <div class="view-toolbar-group">
      <div class="search-wrap">
        <AppIcon name="search" size={13} class="search-icon" />
        <input class="search-field" type="search" bind:value={query} placeholder="Filtrer URL, port ou processus…" />
      </div>
      <button type="button" class="btn" disabled={isChecking} onclick={onRunChecks}>
        <AppIcon name="refresh" size={13} />
        <span>{isChecking ? "Sondage…" : "Tester"}</span>
      </button>
    </div>
  </header>

  <div class="view-body health-pad">
    {#if tab === "sites"}
      <div class="surface-card stat-strip">
        <div class="stat-item"><span class="stat-lbl">Opérationnels</span><strong class="tabular ok-txt">{onlineCount}</strong></div>
        <div class="stat-item"><span class="stat-lbl">Erreurs HTTP</span><strong class="tabular {httpErrCount > 0 ? 'err-txt' : ''}">{httpErrCount}</strong></div>
        <div class="stat-item"><span class="stat-lbl">Injoignables</span><strong class="tabular {netErrCount > 0 ? 'warn-txt' : ''}">{netErrCount}</strong></div>
        <div class="stat-item"><span class="stat-lbl">Latence moy.</span><strong class="tabular">{avgLatencyMs !== null ? `${avgLatencyMs} ms` : "—"}</strong></div>
      </div>

      {#if filteredChecks.length === 0}
        <EmptyState
          icon="health"
          title="Aucune sonde HTTP à afficher"
          description="Lancez un test de santé ou modifiez le filtre de diagnostic."
          actionLabel="Exécuter les sondes"
          onAction={onRunChecks}
        />
      {:else}
        <div class="surface-card table-frame">
          <table class="data-table">
          <thead>
            <tr>
              <th>Domaine</th>
              <th>État</th>
              <th>Code</th>
              <th class="num">Latence</th>
            </tr>
          </thead>
          <tbody>
            {#each filteredChecks as check (check.url)}
              {@const diag = classifyEndpointHealth(check)}
              <tr>
                <td>
                  <button type="button" class="link-text tabular domain-btn" title={check.error ?? check.url} onclick={() => onOpenUrl(check.url)}>
                    {check.url.replace(/^https?:\/\//, "")}
                  </button>
                </td>
                <td>
                  {#if diag.state === "operational"}
                    <StatusBadge tone="ok" dot>Opérationnel</StatusBadge>
                  {:else if diag.state === "http_error"}
                    <StatusBadge tone="err" dot>Erreur HTTP</StatusBadge>
                  {:else}
                    <StatusBadge tone="warn" dot>Injoignable</StatusBadge>
                  {/if}
                </td>
                <td class="tabular cell-sub">
                  {check.statusCode !== null ? check.statusCode : "—"}
                </td>
                <td class="num tabular cell-sub">{check.latencyMs !== null ? `${check.latencyMs} ms` : "—"}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        </div>
      {/if}
    {:else if filteredPorts.length === 0}
      <EmptyState
        icon="terminal"
        title="Aucun port TCP en écoute"
        description="Démarrez un serveur local depuis Projets & Git pour le voir remonter ici."
      />
    {:else}
      <div class="surface-card table-frame">
        <table class="data-table">
        <thead>
          <tr>
            <th>Port</th>
            <th>Processus</th>
            <th>Type</th>
            <th class="num">PID</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each filteredPorts as port (port.port)}
            <tr>
              <td>
                <button
                  type="button"
                  class="link-text tabular port-strong"
                  onclick={() => onOpenUrl(`http://localhost:${port.port}`)}
                >
                  :{port.port}
                </button>
              </td>
              <td><span class="cell-title">{port.processName}</span></td>
              <td class="cell-sub">{processKind(port.processName)}</td>
              <td class="num cell-sub tabular">{port.pid}</td>
              <td>
                <div class="hover-actions">
                  {#if onOpenPortConsole}
                    <button
                      type="button"
                      class="btn btn-ghost btn-sm"
                      onclick={() => onOpenPortConsole(`${port.processName} :${port.port}`, `http://localhost:${port.port}`)}
                    >
                      Console
                    </button>
                  {/if}
                  <button
                    type="button"
                    class="icon-btn"
                    title="Ouvrir dans le navigateur"
                    aria-label="Ouvrir dans le navigateur"
                    onclick={() => onOpenUrl(`http://localhost:${port.port}`)}
                  >
                    <AppIcon name="external-link" size={13} />
                  </button>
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
  .health-pad { padding: 16px 20px 28px; display: flex; flex-direction: column; gap: 14px; }
  .health-pad > :global(*) { flex-shrink: 0; }
  .stat-strip { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); overflow: hidden; }
  .stat-item { padding: 11px 16px; border-right: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 2px; }
  .stat-item:last-child { border-right: none; }
  .stat-lbl { font-size: 11px; color: var(--text-muted); }
  .stat-item strong { font-size: 16px; font-weight: 600; color: var(--text-primary); }
  .ok-txt { color: var(--status-ok-text); }
  .warn-txt { color: var(--status-warn-text); }
  .err-txt { color: var(--status-err-text); }
  .table-frame { overflow: hidden; }
  .num { text-align: right; }
  .domain-btn { color: var(--text-primary); font-size: 12.5px; }
  .port-strong { color: var(--accent-text); font-weight: 600; font-size: 12.5px; }
</style>
