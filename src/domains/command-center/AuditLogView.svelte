<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import DataTable from "../design-system/DataTable.svelte";
  import Drawer from "../design-system/Drawer.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import KpiCard from "../design-system/KpiCard.svelte";
  import { formatAbidjanDate, formatNumber } from "../design-system/formatters";
  import type { DataTableColumn } from "../design-system/table-types";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type { AuditLogEntry } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";

  interface Props {
    dataSources: DataSourceSession;
  }

  let { dataSources }: Props = $props();
  let selectedLog = $state<AuditLogEntry | null>(null);
  let projectFilter = $state("all");
  let actionFilter = $state("all");

  let totalCount = $derived(dataSources.auditLogs.length);
  let revealCount = $derived(
    dataSources.auditLogs.filter((l) => l.action.includes("reveal")).length,
  );
  let connectionEventsCount = $derived(
    dataSources.auditLogs.filter(
      (l) => l.action.includes("connect") || l.action.includes("remove"),
    ).length,
  );

  let projectOptions = $derived(
    [...new Set(dataSources.auditLogs.map((l) => l.projectId ?? "global"))].sort(),
  );

  let filteredLogs = $derived(
    dataSources.auditLogs.filter((entry) => {
      if (projectFilter !== "all" && (entry.projectId ?? "global") !== projectFilter) {
        return false;
      }
      if (actionFilter === "reveal" && !entry.action.includes("reveal")) return false;
      if (actionFilter === "connect" && !entry.action.includes("connect")) return false;
      if (actionFilter === "remove" && !entry.action.includes("remove")) return false;
      return true;
    }),
  );

  function formatJsonBlock(raw: string): string {
    try {
      return JSON.stringify(JSON.parse(raw), null, 2);
    } catch {
      return raw;
    }
  }

  const COLUMNS: DataTableColumn<AuditLogEntry>[] = [
    {
      key: "createdAt",
      label: "Date (Abidjan)",
      dataType: "date",
      sortable: true,
      sortValue: (row) => row.createdAt,
      cellText: (row) => formatAbidjanDate(row.createdAt, "datetime"),
    },
    {
      key: "action",
      label: "Action",
      dataType: "text",
      sortable: true,
      mono: true,
      cellText: (row) => row.action,
      badgeTone: (row) => (row.action.includes("reveal") ? "warn" : "accent"),
    },
    {
      key: "actor",
      label: "Acteur",
      dataType: "text",
      sortable: true,
      cellText: (row) => row.actor,
    },
    {
      key: "projectId",
      label: "Projet",
      dataType: "text",
      sortable: true,
      mono: true,
      cellText: (row) => row.projectId ?? "global",
    },
    {
      key: "target",
      label: "Cible",
      dataType: "text",
      sortable: true,
      mono: true,
      cellText: (row) => row.target,
    },
  ];
</script>

<section class="audit-page">
  <header class="audit-head">
    <div>
      <h1 class="audit-title">Journal d'audit local</h1>
      <p class="audit-sub">
        Historique immuable stocké dans <span class="mono">audit.sqlite</span> : connexions, révélations de champs masqués et actions.
      </p>
    </div>
    <div class="audit-controls">
      <select class="ds-select filter-select" bind:value={projectFilter} aria-label="Filtrer par projet">
        <option value="all">Tous les projets</option>
        {#each projectOptions as proj (proj)}
          <option value={proj}>{proj}</option>
        {/each}
      </select>
      <select class="ds-select filter-select" bind:value={actionFilter} aria-label="Filtrer par action">
        <option value="all">Toutes les actions</option>
        <option value="reveal">Révélations PII</option>
        <option value="connect">Connexions sources</option>
        <option value="remove">Suppressions</option>
      </select>
      <button
        type="button"
        class="ds-btn ds-btn-subtle ds-btn-sm"
        disabled={dataSources.isLoadingAudit}
        onclick={() => void dataSources.refreshAuditLogs()}
      >
        <AppIcon name="refresh" size={14} />
        <span>Actualiser</span>
      </button>
    </div>
  </header>

  <div class="ds-grid">
    <div class="ds-col-4">
      <KpiCard label="Entrées auditées" value={formatNumber(totalCount)} periodLabel="audit.sqlite" tone="accent" />
    </div>
    <div class="ds-col-4">
      <KpiCard label="Révélations sensibles" value={formatNumber(revealCount)} periodLabel="PII démasquées" tone="accent" />
    </div>
    <div class="ds-col-4">
      <KpiCard label="Connexions & retraits" value={formatNumber(connectionEventsCount)} periodLabel="gestion des sources" tone="ok" />
    </div>
  </div>

  {#if filteredLogs.length === 0 && !dataSources.isLoadingAudit}
    <div class="ds-card">
      <EmptyState
        icon="history"
        title="Aucune entrée dans audit_logs"
        description="Les connexions de sources et révélations de données masquées seront enregistrées ici automatiquement."
      />
    </div>
  {:else}
    <DataTable
      caption="Historique d'audit local SQLite"
      rows={filteredLogs}
      columns={COLUMNS}
      getRowId={(row) => String(row.id)}
      selectedId={selectedLog ? String(selectedLog.id) : null}
      searchPlaceholder="Filtrer action, cible, projet…"
      exportFilename="elmascore-audit-log.csv"
      loading={dataSources.isLoadingAudit}
      onRowSelect={(row) => (selectedLog = row)}
    />
  {/if}
</section>

<Drawer
  open={selectedLog !== null}
  title={selectedLog ? selectedLog.action : ""}
  subtitle={selectedLog ? `#${selectedLog.id} · ${formatAbidjanDate(selectedLog.createdAt, "datetime")}` : ""}
  onClose={() => (selectedLog = null)}
>
  {#if selectedLog}
    <div class="audit-detail">
      <div class="ds-card-nested kv-box">
        <span>Acteur</span>
        <strong>{selectedLog.actor}</strong>
      </div>
      <div class="ds-card-nested kv-box">
        <span>Projet</span>
        <strong class="mono">{selectedLog.projectId ?? "global"}</strong>
      </div>
      <div class="ds-card-nested kv-box">
        <span>Cible</span>
        <strong class="mono">{selectedLog.target}</strong>
      </div>
      {#if selectedLog.beforeJson}
        <div class="ds-card-nested json-box">
          <Badge tone="neutral" size="sm">Avant</Badge>
          <pre class="mono">{formatJsonBlock(selectedLog.beforeJson)}</pre>
        </div>
      {/if}
      {#if selectedLog.afterJson}
        <div class="ds-card-nested json-box">
          <Badge tone="accent" size="sm">Après</Badge>
          <pre class="mono">{formatJsonBlock(selectedLog.afterJson)}</pre>
        </div>
      {/if}
    </div>
  {/if}
</Drawer>

<style>
  .audit-page {
    height: 100%;
    overflow-y: auto;
    padding: var(--page-margin);
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .audit-head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .audit-title {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
  }

  .audit-sub {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--muted);
  }

  .audit-controls {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .filter-select { width: 165px; }

  .audit-detail {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .kv-box {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 13px;
  }

  .kv-box span {
    color: var(--muted);
  }

  .json-box pre {
    margin: 8px 0 0;
    font-size: 12px;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>
