<script lang="ts">
  import { PROVIDER_META } from "../cloud/cloud-service";
  import type { CloudOverview, CloudProviderId } from "../cloud/cloud-types";
  import type { ActivePort, SiteHealth } from "../health/health-types";
  import type { NetlifyAccountStatus, NetlifySiteSummary } from "../netlify/netlify-types";
  import type { EnabledModulesDto } from "../settings/settings-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import StatusBadge from "../shell/StatusBadge.svelte";
  import type { IncidentRecord, InfrastructureTab } from "./infrastructure-types";

  interface Props {
    enabledModules: EnabledModulesDto;
    netlifyAccount: NetlifyAccountStatus | null;
    sites: readonly NetlifySiteSummary[];
    localLinkedCount: number;
    cloudOverview: CloudOverview | null;
    healthChecks: readonly SiteHealth[];
    activePorts: readonly ActivePort[];
    activeIncidents: readonly IncidentRecord[];
    resolvedIncidentsCount: number;
    isCheckingHealth: boolean;
    onSelectTab: (tab: InfrastructureTab) => void;
    onOpenCloudKeys: () => void;
    onRunHealthChecks: () => void;
    onOpenConsole: (title: string, url: string, group: "admin" | "cloud" | "local") => void;
    onOpenUrl: (url: string) => void;
  }

  let {
    enabledModules,
    netlifyAccount,
    sites,
    localLinkedCount,
    cloudOverview,
    healthChecks,
    activePorts,
    activeIncidents,
    resolvedIncidentsCount,
    isCheckingHealth,
    onSelectTab,
    onOpenCloudKeys,
    onRunHealthChecks,
    onOpenConsole,
    onOpenUrl,
  }: Props = $props();

  const PROVIDERS: CloudProviderId[] = ["render", "railway", "supabase", "vercel"];

  let onlineSites = $derived(healthChecks.filter((h) => h.ok).length);
  let httpErrors = $derived(healthChecks.filter((h) => !h.ok && h.statusCode !== null).length);
  let netErrors = $derived(healthChecks.filter((h) => !h.ok && h.statusCode === null).length);
  let uptimePct = $derived(
    healthChecks.length > 0 ? Math.round((onlineSites / healthChecks.length) * 100) : null,
  );
  let avgLatencyMs = $derived.by(() => {
    const valid = healthChecks.filter((h) => h.ok && (h.latencyMs ?? 0) > 0);
    if (valid.length === 0) return null;
    return Math.round(valid.reduce((sum, h) => sum + (h.latencyMs ?? 0), 0) / valid.length);
  });

  let cloudServices = $derived(cloudOverview?.services ?? []);
  let cloudOnline = $derived(cloudServices.filter((s) => s.ok).length);
  let configuredProviders = $derived((cloudOverview?.providers ?? []).filter((p) => p.configured).length);

  let topEndpoints = $derived.by(() =>
    [...healthChecks]
      .sort((a, b) => {
        if (a.ok !== b.ok) return a.ok ? 1 : -1;
        return (b.latencyMs ?? 0) - (a.latencyMs ?? 0);
      })
      .slice(0, 6),
  );

  let maxEndpointMs = $derived(Math.max(500, ...topEndpoints.map((e) => e.latencyMs ?? 0)));

  function providerInfo(id: CloudProviderId) {
    return cloudOverview?.providers.find((p) => p.provider === id) ?? null;
  }
</script>

<div class="sup-scroll">
  <div class="telemetry-grid">
    <button type="button" class="surface-card tele-card" onclick={() => onSelectTab("health")}>
      <div class="tele-top">
        <span class="tele-label">Disponibilité HTTP</span>
        <span class="tele-pct tabular {uptimePct !== null && uptimePct < 100 ? 'warn-txt' : 'ok-txt'}">
          {uptimePct !== null ? `${uptimePct}%` : "—"}
        </span>
      </div>
      <strong class="tele-val tabular">{onlineSites}<small>/{healthChecks.length}</small></strong>
      <div class="uptime-bar" aria-hidden="true">
        <span class="uptime-fill" style:width="{uptimePct ?? 0}%"></span>
      </div>
      <span class="tele-sub tabular">
        {avgLatencyMs !== null ? `Moy. ${avgLatencyMs} ms` : "Aucune mesure"} · {httpErrors} HTTP · {netErrors} réseau
      </span>
    </button>

    {#if enabledModules.netlify}
      <button type="button" class="surface-card tele-card" onclick={() => onSelectTab("netlify")}>
        <div class="tele-top">
          <span class="tele-label">Sites Netlify</span>
          <span class="status-dot {netlifyAccount?.authenticated ? 'dot-ok' : 'dot-warn'}"></span>
        </div>
        <strong class="tele-val tabular">{sites.length}</strong>
        <span class="tele-sub">
          {netlifyAccount?.authenticated ? (netlifyAccount.userName ?? "Connecté") : "CLI non connecté"} · {localLinkedCount} lié{localLinkedCount > 1 ? "s" : ""}
        </span>
      </button>
    {/if}

    {#if enabledModules.cloud}
      <button type="button" class="surface-card tele-card" onclick={() => onSelectTab("cloud")}>
        <div class="tele-top">
          <span class="tele-label">Serveurs Cloud</span>
          <span class="status-dot {configuredProviders > 0 ? 'dot-ok' : 'dot-idle'}"></span>
        </div>
        <strong class="tele-val tabular">{cloudOnline}<small>/{cloudServices.length}</small></strong>
        <span class="tele-sub tabular">{configuredProviders}/4 fournisseur(s) connecté(s)</span>
      </button>
    {/if}

    <button type="button" class="surface-card tele-card" onclick={() => onSelectTab("incidents")}>
      <div class="tele-top">
        <span class="tele-label">Ports & Incidents</span>
        <span class="status-dot {activeIncidents.length > 0 ? 'dot-err' : 'dot-ok'}"></span>
      </div>
      <strong class="tele-val tabular {activeIncidents.length > 0 ? 'err-txt' : ''}">
        {activeIncidents.length > 0 ? `${activeIncidents.length} alerte${activeIncidents.length > 1 ? "s" : ""}` : "0 incident"}
      </strong>
      <span class="tele-sub tabular">{activePorts.length} ports TCP · {resolvedIncidentsCount} résolu(s)</span>
    </button>
  </div>

  <div class="ops-grid">
    <div class="ops-col">
      <article class="surface-card ops-card">
        <header class="card-head">
          <div class="head-left">
            <span class="status-dot {activeIncidents.length > 0 ? 'dot-err' : 'dot-ok'}"></span>
            <h3>{activeIncidents.length > 0 ? `Incidents actifs (${activeIncidents.length})` : "État des sondes"}</h3>
          </div>
          <div class="head-actions">
            <button type="button" class="btn btn-sm" disabled={isCheckingHealth} onclick={onRunHealthChecks}>
              <AppIcon name="refresh" size={12} />
              <span>{isCheckingHealth ? "Sondage…" : "Relancer"}</span>
            </button>
            <button type="button" class="link-text" onclick={() => onSelectTab("incidents")}>Historique</button>
          </div>
        </header>

        {#if activeIncidents.length === 0}
          <p class="calm-msg">Tous les endpoints sondés et services configurés répondent normalement.</p>
        {:else}
          <div class="row-list">
            {#each activeIncidents.slice(0, 5) as inc (inc.id)}
              <div class="inc-row">
                <StatusBadge tone={inc.severity === "critical" ? "err" : "warn"} dot>{inc.source}</StatusBadge>
                <span class="inc-target tabular">{inc.target}</span>
                <span class="inc-msg">{inc.message}</span>
              </div>
            {/each}
          </div>
        {/if}
      </article>

      <article class="surface-card ops-card">
        <header class="card-head">
          <h3>Latences & endpoints surveillés</h3>
          <button type="button" class="link-text" onclick={() => onSelectTab("health")}>Voir les {healthChecks.length} sondes</button>
        </header>
        {#if topEndpoints.length === 0}
          <p class="calm-msg">Aucune sonde HTTP enregistrée. Lancez un sondage pour mesurer vos endpoints.</p>
        {:else}
          <div class="row-list">
            {#each topEndpoints as item (item.url)}
              {@const pct = item.latencyMs ? Math.max(8, Math.min(100, Math.round((item.latencyMs / maxEndpointMs) * 100))) : 100}
              <div class="probe-row">
                <span class="status-dot {item.ok ? 'dot-ok' : 'dot-err'}"></span>
                <button type="button" class="link-text probe-host tabular" onclick={() => onOpenUrl(item.url)}>
                  {item.url.replace(/^https?:\/\//, "")}
                </button>
                <div class="lat-track" aria-hidden="true">
                  <span class="lat-fill {item.ok ? ((item.latencyMs ?? 0) > 1200 ? 'is-warn' : 'is-ok') : 'is-err'}" style:width="{pct}%"></span>
                </div>
                <span class="probe-ms tabular">
                  {item.ok ? `${item.latencyMs ?? 0} ms` : (item.statusCode ? `HTTP ${item.statusCode}` : "Réseau")}
                </span>
              </div>
            {/each}
          </div>
        {/if}
      </article>
    </div>

    <div class="ops-col">
      {#if enabledModules.cloud}
        <article class="surface-card ops-card">
          <header class="card-head">
            <h3>Fournisseurs Cloud</h3>
            <button type="button" class="btn btn-ghost btn-sm" onclick={onOpenCloudKeys}>Clés API</button>
          </header>
          <div class="provider-grid">
            {#each PROVIDERS as id (id)}
              {@const state = providerInfo(id)}
              <button type="button" class="provider-tile" onclick={() => onSelectTab("cloud")}>
                <div class="tile-top">
                  <span class="status-dot {state?.configured ? (state.error ? 'dot-err' : 'dot-ok') : 'dot-idle'}"></span>
                  <span class="tile-name">{PROVIDER_META[id].label}</span>
                </div>
                <span class="tile-sub tabular">
                  {state?.configured ? `${state.count} service${state.count > 1 ? "s" : ""}` : "Non configuré"}
                </span>
              </button>
            {/each}
          </div>
        </article>
      {/if}

      <article class="surface-card ops-card">
        <header class="card-head">
          <h3>Ports TCP locaux</h3>
          <button type="button" class="link-text" onclick={() => onSelectTab("health")}>Tous ({activePorts.length})</button>
        </header>
        {#if activePorts.length === 0}
          <p class="calm-msg">Aucun serveur local actif détecté.</p>
        {:else}
          <div class="row-list">
            {#each activePorts.slice(0, 6) as port (port.port)}
              <div class="port-row">
                <span class="port-badge tabular">:{port.port}</span>
                <span class="port-proc">{port.processName}</span>
                <span class="port-pid tabular">PID {port.pid}</span>
                <button
                  type="button"
                  class="btn btn-ghost btn-sm"
                  onclick={() => onOpenConsole(`${port.processName} :${port.port}`, `http://localhost:${port.port}`, "local")}
                >
                  Console
                </button>
              </div>
            {/each}
          </div>
        {/if}
      </article>
    </div>
  </div>
</div>

<style>
  .sup-scroll { flex: 1; min-height: 0; overflow-y: auto; padding: 18px 22px 32px; display: flex; flex-direction: column; gap: 16px; max-width: 1400px; width: 100%; margin: 0 auto; }
  .sup-scroll > :global(*) { flex-shrink: 0; }
  .telemetry-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 12px; }
  .tele-card { padding: 14px 16px; display: flex; flex-direction: column; gap: 6px; text-align: left; cursor: pointer; transition: border-color var(--transition-fast), background-color var(--transition-fast); }
  .tele-card:hover { border-color: var(--border-strong); background: var(--bg-surface-hover); }
  .tele-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .tele-label { font-size: 11.5px; font-weight: 500; color: var(--text-secondary); }
  .tele-pct { font-size: 11.5px; font-weight: 600; }
  .tele-val { font-size: 22px; font-weight: 600; letter-spacing: -0.02em; color: var(--text-primary); line-height: 1.15; }
  .tele-val small { font-size: 13px; font-weight: 400; color: var(--text-muted); }
  .tele-sub { font-size: 11px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .uptime-bar { height: 4px; border-radius: 99px; background: var(--bg-subtle); overflow: hidden; }
  .uptime-fill { display: block; height: 100%; border-radius: 99px; background: var(--status-ok); }
  .ok-txt { color: var(--status-ok-text); }
  .warn-txt { color: var(--status-warn-text); }
  .err-txt { color: var(--status-err-text); }

  .ops-grid { display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr); gap: 16px; align-items: start; }
  @media (max-width: 1020px) { .ops-grid { grid-template-columns: 1fr; } }
  .ops-col { display: flex; flex-direction: column; gap: 16px; min-width: 0; }
  .ops-card { overflow: hidden; }
  .card-head { padding: 11px 16px; border-bottom: 1px solid var(--border-hairline); display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .card-head h3 { margin: 0; font-size: 13px; font-weight: 600; }
  .head-left, .head-actions { display: flex; align-items: center; gap: 8px; }
  .calm-msg { margin: 0; padding: 14px 16px; font-size: 12px; color: var(--text-muted); }
  .row-list { display: flex; flex-direction: column; }

  .inc-row, .probe-row, .port-row { padding: 9px 16px; border-bottom: 1px solid var(--border-hairline); display: flex; align-items: center; gap: 10px; font-size: 12px; }
  .inc-row:last-child, .probe-row:last-child, .port-row:last-child { border-bottom: none; }
  .inc-target { font-weight: 500; color: var(--text-primary); white-space: nowrap; }
  .inc-msg { flex: 1; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  .probe-host { flex: 1; text-align: left; color: var(--text-primary); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .lat-track { width: 88px; height: 5px; border-radius: 99px; background: var(--bg-subtle); overflow: hidden; flex-shrink: 0; }
  .lat-fill { display: block; height: 100%; border-radius: 99px; }
  .lat-fill.is-ok { background: var(--accent); }
  .lat-fill.is-warn { background: var(--status-warn); }
  .lat-fill.is-err { background: var(--status-err); }
  .probe-ms { width: 64px; text-align: right; font-size: 11.5px; color: var(--text-secondary); flex-shrink: 0; }

  .provider-grid { padding: 12px; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .provider-tile { padding: 10px 12px; border: 1px solid var(--border-hairline); border-radius: var(--radius-sm); background: var(--bg-subtle); display: flex; flex-direction: column; gap: 4px; text-align: left; cursor: pointer; transition: border-color var(--transition-fast); }
  .provider-tile:hover { border-color: var(--border-strong); }
  .tile-top { display: flex; align-items: center; gap: 7px; }
  .tile-name { font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .tile-sub { font-size: 11px; color: var(--text-muted); }

  .port-badge { font-weight: 600; color: var(--accent-text); min-width: 48px; }
  .port-proc { flex: 1; color: var(--text-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .port-pid { font-size: 11px; color: var(--text-muted); }
</style>
