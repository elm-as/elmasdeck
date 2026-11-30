<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import DataTable from "../design-system/DataTable.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import Skeleton from "../design-system/Skeleton.svelte";
  import type { ChartThemeMode } from "../design-system/chart-theme";
  import { formatNumber } from "../design-system/formatters";
  import type { DataTableColumn } from "../design-system/table-types";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type {
    ConnectionProfile,
    ProjectDashboardSpec,
    QueryFilter,
    SchemaInfo,
    TableSchema,
  } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import ProjectDashboardWidgets from "./ProjectDashboardWidgets.svelte";
  import ProjectDomainTabView from "./ProjectDomainTabView.svelte";

  interface Props {
    connection: ConnectionProfile | null;
    activeTabId?: string;
    onSelectTab?: (tabId: string) => void;
    dataSources: DataSourceSession;
    toasts: ToastController;
    theme: ChartThemeMode;
    onOpenExplorerTable: (connectionId: string, tableName: string, filter?: QueryFilter | null) => void;
    onOpenConnections: () => void;
  }

  let {
    connection,
    activeTabId = "overview",
    onSelectTab,
    dataSources,
    toasts,
    theme,
    onOpenExplorerTable,
    onOpenConnections,
  }: Props = $props();

  let schema = $state<SchemaInfo | null>(null);
  let dashboard = $state<ProjectDashboardSpec | null>(null);
  let rangeDays = $state(30);
  let loading = $state(false);

  $effect(() => {
    const id = connection?.id;
    const span = rangeDays;
    if (!id) {
      schema = null;
      dashboard = null;
      return;
    }
    loading = true;
    void Promise.all([
      dataSources.loadSchema(id),
      dataSources.loadProjectDashboard(id, span),
    ]).then(([s, d]) => {
      schema = s;
      dashboard = d;
      if (d && !d.tabs.some((t) => t.id === activeTabId) && activeTabId !== "schema") {
        onSelectTab?.(d.tabs[0]?.id ?? "overview");
      }
      loading = false;
    });
  });

  const TABLE_COLUMNS: DataTableColumn<TableSchema>[] = [
    {
      key: "name",
      label: "Table",
      dataType: "text",
      sortable: true,
      mono: true,
      cellText: (row) => row.name,
    },
    {
      key: "columns",
      label: "Colonnes",
      dataType: "number",
      sortable: true,
      align: "right",
      sortValue: (row) => row.columns.length,
      cellText: (row) => String(row.columns.length),
    },
    {
      key: "protected",
      label: "Champs protégés",
      dataType: "number",
      sortable: true,
      align: "right",
      sortValue: (row) => row.columns.filter((c) => c.sensitivity !== "public").length,
      cellText: (row) => String(row.columns.filter((c) => c.sensitivity !== "public").length),
    },
    {
      key: "estimatedRows",
      label: "Lignes estimées",
      dataType: "number",
      sortable: true,
      align: "right",
      sortValue: (row) => row.estimatedRows,
      cellText: (row) => formatNumber(row.estimatedRows),
    },
  ];

  let activeTabSpec = $derived(
    dashboard?.tabs.find((t) => t.id === activeTabId) ?? null,
  );

  let visibleTables = $derived.by(() => {
    const all = schema?.tables ?? [];
    if (!activeTabSpec || activeTabSpec.tables.length === 0) return all;
    const allowed = new Set(activeTabSpec.tables);
    return all.filter((t) => allowed.has(t.name));
  });

  async function handleRefresh(): Promise<void> {
    if (!connection) return;
    loading = true;
    const [s, d] = await Promise.all([
      dataSources.loadSchema(connection.id, true),
      dataSources.loadProjectDashboard(connection.id, rangeDays, true),
    ]);
    schema = s;
    dashboard = d;
    loading = false;
  }

  function handleDrill(tableName: string, filter: QueryFilter | null): void {
    if (!connection || !tableName) return;
    onOpenExplorerTable(connection.id, tableName, filter);
  }
</script>

<section class="proj-page">
  {#if !connection}
    <div class="ds-card">
      <EmptyState
        icon="database"
        title="Projet non trouvé"
        description="Sélectionnez une source connectée ou configurez-en une nouvelle."
        actionLabel="Ouvrir Connexions"
        onAction={onOpenConnections}
      />
    </div>
  {:else}
    <header class="proj-head">
      <div>
        <div class="title-line">
          <h1>{connection.name}</h1>
          <Badge tone={connection.status === "connected" ? "ok" : "danger"} dot size="sm">
            {connection.status === "connected" ? "Connectée" : "Erreur"}
          </Badge>
          <Badge tone={connection.accessMode === "readOnly" ? "accent" : "warn"} size="sm">
            {connection.accessMode === "readOnly" ? "Lecture seule" : "Écriture"}
          </Badge>
          {#if dashboard?.profileName}
            <Badge tone="neutral" size="sm">Profil · {dashboard.profileName}</Badge>
          {:else if dashboard}
            <Badge tone="neutral" size="sm">Dashboard auto-généré</Badge>
          {/if}
        </div>
        <p class="mono proj-sub">{connection.hostSummary}</p>
      </div>

      <div class="head-controls">
        <div class="ds-segmented" role="group" aria-label="Période d'analyse">
          {#each [7, 30, 90] as span (span)}
            <button
              type="button"
              class="ds-seg-btn"
              class:is-active={rangeDays === span}
              onclick={() => (rangeDays = span)}
            >
              {span} j
            </button>
          {/each}
        </div>

        <button
          type="button"
          class="ds-btn ds-btn-subtle ds-btn-sm"
          disabled={loading}
          onclick={() => void handleRefresh()}
        >
          <AppIcon name="refresh" size={14} />
          <span>Actualiser</span>
        </button>
      </div>
    </header>

    <nav class="subtabs" aria-label="Sous-onglets projet">
      {#each dashboard?.tabs ?? [{ id: "overview", label: "Vue d'ensemble", tables: [] }] as tab (tab.id)}
        <button
          type="button"
          class="subtab-btn"
          class:is-active={activeTabId === tab.id}
          onclick={() => onSelectTab?.(tab.id)}
        >
          {tab.label}
        </button>
      {/each}
      <button
        type="button"
        class="subtab-btn"
        class:is-active={activeTabId === "schema"}
        onclick={() => onSelectTab?.("schema")}
      >
        Schéma ({schema?.tables.length ?? 0})
      </button>
    </nav>

    {#if loading && !dashboard}
      <Skeleton variant="kpi" />
    {:else if activeTabId === "overview" && dashboard}
      <ProjectDashboardWidgets
        {dashboard}
        {theme}
        {loading}
        onDrillTable={handleDrill}
      />
    {:else if activeTabId !== "schema"}
      <ProjectDomainTabView
        connectionId={connection.id}
        tabId={activeTabId}
        {schema}
        {dataSources}
        {toasts}
        {theme}
        onNavigateForeignKey={(tbl, col, val) =>
          onOpenExplorerTable(connection.id, tbl, { column: col, op: "eq", value: val })}
      />
    {:else}
      <DataTable
        caption="Tables — Schéma complet"
        rows={visibleTables}
        columns={TABLE_COLUMNS}
        getRowId={(row) => row.name}
        searchPlaceholder="Filtrer une table…"
        exportFilename="{connection.name.toLowerCase()}-{activeTabId}.csv"
        {loading}
        onRowSelect={(row) => onOpenExplorerTable(connection.id, row.name, null)}
      />
    {/if}
  {/if}
</section>

<style>
  .proj-page {
    height: 100%;
    overflow-y: auto;
    padding: var(--page-margin);
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .proj-head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .title-line, .head-controls {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .title-line h1 { margin: 0; font-size: 20px; font-weight: 600; }
  .proj-sub { margin: 4px 0 0; font-size: 12.5px; color: var(--muted); }

  .subtabs {
    display: flex;
    align-items: center;
    gap: 4px;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }

  .subtab-btn {
    position: relative;
    height: 34px;
    padding: 0 12px;
    border: none;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--muted);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: color var(--transition-fast), border-color var(--transition-fast);
  }

  .subtab-btn:hover { color: var(--text); }
  .subtab-btn.is-active {
    color: var(--text);
    border-bottom-color: var(--accent);
  }
</style>
