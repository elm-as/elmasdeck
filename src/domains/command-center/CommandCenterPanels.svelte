<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import { formatAbidjanDate } from "../design-system/formatters";
  import type { AuditLogEntry, CommandCenterAlert, ConnectionProfile, ConnectionStatus } from "../data-source/generated-types";
  import type { IncidentRecord } from "../infrastructure/infrastructure-types";

  interface Props {
    connections: readonly ConnectionProfile[];
    alerts: readonly CommandCenterAlert[];
    activeIncidents: readonly IncidentRecord[];
    recentAudit: readonly AuditLogEntry[];
    onOpenProject: (connectionId: string) => void;
    onOpenAudit: () => void;
  }

  let {
    connections,
    alerts,
    activeIncidents,
    recentAudit,
    onOpenProject,
    onOpenAudit,
  }: Props = $props();

  let totalAlerts = $derived(alerts.length + activeIncidents.length);

  function statusTone(status: ConnectionStatus): "ok" | "warn" | "danger" | "neutral" {
    if (status === "connected") return "ok";
    if (status === "error") return "danger";
    if (status === "tested") return "warn";
    return "neutral";
  }

  function statusLabel(status: ConnectionStatus): string {
    if (status === "connected") return "Connectée";
    if (status === "error") return "Erreur";
    if (status === "tested") return "Testée";
    if (status === "discovered") return "Détectée";
    return "Déconnectée";
  }
</script>

<article class="ds-card ds-col-4 list-card">
  <header class="card-head">
    <h2>Santé des projets</h2>
    <Badge tone="neutral" size="sm">{connections.length}</Badge>
  </header>
  <ul class="ds-list-group item-list">
    {#each connections as conn (conn.id)}
      <li>
        <button type="button" class="ds-list-row list-row-btn" onclick={() => onOpenProject(conn.id)}>
          <div class="row-copy">
            <strong>{conn.name}</strong>
            <span class="mono">{conn.hostSummary}</span>
          </div>
          <div class="row-right">
            {#if conn.lastLatencyMs !== null}
              <span class="tabular-nums latency">{conn.lastLatencyMs} ms</span>
            {/if}
            <Badge tone={statusTone(conn.status)} dot size="sm">
              {statusLabel(conn.status)}
            </Badge>
          </div>
        </button>
      </li>
    {/each}
  </ul>
</article>

<article class="ds-card ds-col-4 list-card">
  <header class="card-head">
    <h2>À traiter</h2>
    <Badge tone={totalAlerts > 0 ? "danger" : "ok"} size="sm">{totalAlerts}</Badge>
  </header>
  {#if totalAlerts === 0}
    <EmptyState
      icon="check-circle"
      title="Aucune alerte en cours"
      description="Toutes les sources connectées et sondes HTTP répondent normalement."
    />
  {:else}
    <ul class="ds-list-group item-list">
      {#each alerts as alert (alert.id)}
        <li class="ds-list-row alert-row">
          <Badge tone="danger" dot size="sm">{alert.connectionName}</Badge>
          <strong>{alert.title}</strong>
          <span>{alert.detail}</span>
        </li>
      {/each}
      {#each activeIncidents as inc (inc.id)}
        <li class="ds-list-row alert-row">
          <Badge tone={inc.severity === "critical" ? "danger" : "warn"} dot size="sm">
            {inc.source}
          </Badge>
          <strong>{inc.target}</strong>
          <span>{inc.message}</span>
        </li>
      {/each}
    </ul>
  {/if}
</article>

<article class="ds-card ds-col-4 list-card">
  <header class="card-head">
    <h2>Activité récente</h2>
    <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={onOpenAudit}>
      Audit
    </button>
  </header>
  {#if recentAudit.length === 0}
    <EmptyState
      icon="history"
      title="Journal d'audit vide"
      description="Les connexions, révélations de champs masqués et futures actions apparaîtront ici."
    />
  {:else}
    <ul class="ds-list-group item-list">
      {#each recentAudit.slice(0, 6) as log (log.id)}
        <li class="ds-list-row audit-row">
          <div class="row-copy">
            <strong>{log.action}</strong>
            <span class="mono">{log.target}</span>
          </div>
          <span class="tabular-nums latency">{formatAbidjanDate(log.createdAt, "time")}</span>
        </li>
      {/each}
    </ul>
  {/if}
</article>

<style>
  .list-card { display: flex; flex-direction: column; gap: 12px; }
  .card-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .card-head h2 { margin: 0; font-size: 14px; font-weight: 600; }
  .item-list { list-style: none; margin: 0; padding: 0; }
  .item-list li { border-bottom: 1px solid var(--border); }
  .item-list li:last-child { border-bottom: none; }
  .list-row-btn { border-bottom: none; }
  .row-copy { min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .row-copy strong { font-size: 13px; font-weight: 500; }
  .row-copy span { font-size: 11.5px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row-right { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }
  .latency { font-size: 11.5px; color: var(--muted); }
  .alert-row { flex-direction: column; align-items: flex-start; gap: 4px; font-size: 12.5px; }
  .alert-row span { color: var(--muted); font-size: 12px; }
</style>
