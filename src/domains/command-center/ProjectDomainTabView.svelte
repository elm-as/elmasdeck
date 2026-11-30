<script lang="ts">
  import Badge, { type DesignBadgeTone } from "../design-system/Badge.svelte";
  import ChartCard from "../design-system/ChartCard.svelte";
  import DataTable from "../design-system/DataTable.svelte";
  import EChart from "../design-system/EChart.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import KpiCard from "../design-system/KpiCard.svelte";
  import Skeleton from "../design-system/Skeleton.svelte";
  import type { ChartThemeMode } from "../design-system/chart-theme";
  import { formatNumber } from "../design-system/formatters";
  import type { DataTableColumn } from "../design-system/table-types";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type {
    ColumnSchema,
    PageResult,
    ProjectTabAnalytics,
    QueryFilter,
    SchemaInfo,
  } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import ExplorerFilterBar from "./ExplorerFilterBar.svelte";
  import ExplorerRowDrawer from "./ExplorerRowDrawer.svelte";
  import { buildWidgetBarOption, buildWidgetDonutOption } from "./dashboard-chart-options";

  interface Props {
    connectionId: string;
    tabId: string;
    schema: SchemaInfo | null;
    dataSources: DataSourceSession;
    toasts: ToastController;
    theme: ChartThemeMode;
    onNavigateForeignKey: (table: string, col: string, value: string) => void;
  }

  let {
    connectionId,
    tabId,
    schema,
    dataSources,
    toasts,
    theme,
    onNavigateForeignKey,
  }: Props = $props();

  let analytics = $state<ProjectTabAnalytics | null>(null);
  let loadingTab = $state(false);
  let selectedTable = $state("");
  let activeFilter = $state<QueryFilter | null>(null);
  let sortBy = $state("");
  let sortDir = $state<"asc" | "desc">("desc");
  let searchDraft = $state("");
  let appliedSearch = $state("");
  let page = $state(1);
  let pageData = $state<PageResult | null>(null);
  let loadingRows = $state(false);
  let selectedRow = $state<Record<string, unknown> | null>(null);
  let revealedCells = $state<Record<string, string>>({});

  $effect(() => {
    const cid = connectionId;
    const tid = tabId;
    loadingTab = true;
    activeFilter = null;
    sortBy = "";
    appliedSearch = "";
    searchDraft = "";
    page = 1;
    selectedRow = null;
    void dataSources.loadProjectTabSummary(cid, tid).then((res) => {
      analytics = res;
      selectedTable = res?.tables[0] ?? "";
      loadingTab = false;
    });
  });

  $effect(() => {
    if (!connectionId || !selectedTable) {
      pageData = null;
      return;
    }
    const tableExists = schema ? schema.tables.some((t) => t.name === selectedTable) : true;
    if (!tableExists) {
      pageData = null;
      return;
    }
    void loadRows();
  });

  async function loadRows(): Promise<void> {
    if (!connectionId || !selectedTable) return;
    loadingRows = true;
    try {
      pageData = await dataSources.queryTable(connectionId, {
        table: selectedTable,
        search: appliedSearch.trim() || null,
        filters: activeFilter ? [activeFilter] : [],
        sortBy: sortBy || null,
        sortDir: sortBy ? sortDir : null,
        page,
        pageSize: 25,
      });
    } catch {
      pageData = null;
    } finally {
      loadingRows = false;
    }
  }

  let columns = $derived<DataTableColumn<Record<string, unknown>>[]>(
    (pageData?.columns ?? []).slice(0, 7).map((col) => ({
      key: col.name,
      label: col.name,
      dataType: col.dataType.includes("int") ? "number" : "text",
      sortable: true,
      mono: col.isPrimaryKey || col.sensitivity === "masked",
      cellText: (row) => {
        const val = row[col.name];
        return val === null || val === undefined ? "—" : String(val);
      },
      badgeTone:
        col.sensitivity === "presenceOnly"
          ? (row): DesignBadgeTone => (row[col.name] === "présent" ? "ok" : "neutral")
          : undefined,
    })),
  );

  function pkInfo(row: Record<string, unknown>): { pkCol: string; pkVal: string } | null {
    const cols = pageData?.columns ?? [];
    const pkCol = cols.find((c) => c.isPrimaryKey)?.name ?? cols[0]?.name;
    if (!pkCol || row[pkCol] === undefined || row[pkCol] === null) return null;
    return { pkCol, pkVal: String(row[pkCol]) };
  }

  async function handleReveal(col: ColumnSchema): Promise<void> {
    if (!selectedRow || !selectedTable) return;
    const pk = pkInfo(selectedRow);
    if (!pk) return;
    try {
      const value = await dataSources.revealCell({
        connectionId,
        table: selectedTable,
        pkColumn: pk.pkCol,
        pkValue: pk.pkVal,
        column: col.name,
      });
      revealedCells = { ...revealedCells, [`${pk.pkVal}:${col.name}`]: value };
      toasts.push({
        tone: "warn",
        title: "Champ sensible révélé",
        description: `${selectedTable}.${col.name} journalisé dans audit.sqlite.`,
      });
    } catch (err) {
      toasts.push({
        tone: "danger",
        title: "Révélation refusée",
        description: err instanceof Error ? err.message : String(err),
      });
    }
  }

  function mapTone(raw: string): "accent" | "ok" | "danger" {
    if (raw === "ok") return "ok";
    if (raw === "danger") return "danger";
    return "accent";
  }

  function tableRowsEstimate(name: string): number {
    return schema?.tables.find((t) => t.name === name)?.estimatedRows ?? 0;
  }
</script>

{#if loadingTab && !analytics}
  <Skeleton variant="kpi" />
{:else if analytics}
  {#if analytics.kpis.length > 0}
    <div class="ds-grid">
      {#each analytics.kpis as kpi (kpi.id)}
        <div
          class="ds-col-3 kpi-click"
          role="button"
          tabindex="0"
          onclick={() => {
            selectedTable = kpi.targetTable;
            activeFilter = kpi.filter;
            page = 1;
          }}
          onkeydown={(e) => {
            if (e.key === "Enter" || e.key === " ") {
              selectedTable = kpi.targetTable;
              activeFilter = kpi.filter;
              page = 1;
            }
          }}
        >
          <KpiCard
            label={kpi.label}
            value={kpi.formattedValue}
            periodLabel={kpi.targetTable}
            tone={mapTone(kpi.tone)}
            {theme}
          />
        </div>
      {/each}
    </div>
  {/if}

  {#if analytics.donuts.length > 0 || analytics.barCharts.length > 0}
    <div class="ds-grid">
      {#each analytics.donuts as donut (donut.id)}
        {@const option = buildWidgetDonutOption(donut, theme)}
        <div class="ds-col-6">
          <ChartCard title={donut.title} subtitle={donut.subtitle} empty={!option} emptyTitle="Aucune ligne enregistrée">
            {#if option}
              <EChart {option} height={240} ariaLabel={donut.title} />
            {/if}
          </ChartCard>
        </div>
      {/each}

      {#each analytics.barCharts as bar (bar.id)}
        {@const option = buildWidgetBarOption(bar, theme)}
        <div class={analytics.donuts.length === 0 ? "ds-col-12" : "ds-col-6"}>
          <ChartCard title={bar.title} subtitle={bar.subtitle} empty={!option} emptyTitle="Aucun retour enregistré">
            {#if option}
              <EChart {option} height={240} ariaLabel={bar.title} />
            {/if}
          </ChartCard>
        </div>
      {/each}
    </div>
  {/if}

  <div class="table-pills" role="tablist" aria-label="Tables du domaine">
    {#each analytics.tables as tblName (tblName)}
      <button
        type="button"
        class="ds-btn ds-btn-sm"
        class:ds-btn-primary={selectedTable === tblName}
        class:ds-btn-subtle={selectedTable !== tblName}
        onclick={() => {
          selectedTable = tblName;
          activeFilter = null;
          page = 1;
        }}
      >
        <span class="mono">{tblName}</span>
        <Badge tone="neutral" size="sm">{formatNumber(tableRowsEstimate(tblName))}</Badge>
      </button>
    {/each}
  </div>

  {#if selectedTable}
    <ExplorerFilterBar
      columns={pageData?.columns ?? []}
      {sortBy}
      {sortDir}
      bind:searchDraft
      {activeFilter}
      onSortChange={(col, dir) => {
        sortBy = col;
        sortDir = dir;
        page = 1;
      }}
      onSearchSubmit={(val) => {
        appliedSearch = val;
        page = 1;
      }}
      onApplyFilter={(flt) => {
        activeFilter = flt;
        page = 1;
      }}
    />

    {#if !loadingRows && (!pageData || pageData.rows.length === 0)}
      <div class="ds-card">
        <EmptyState
          icon="inbox"
          title="Table « {selectedTable} » vide (0 ligne)"
          description="Aucune donnée trouvée avec les filtres actifs pour cette table."
        />
      </div>
    {:else}
      <div class="pager-bar">
        <span class="mono tbl-heading">{selectedTable} · Page {page}</span>
        <div class="pager-btns">
          <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" disabled={page <= 1 || loadingRows} onclick={() => (page = Math.max(1, page - 1))}>
            <AppIcon name="chevron-left" size={14} />
            <span>Préc.</span>
          </button>
          <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" disabled={!pageData || pageData.rows.length < 25 || loadingRows} onclick={() => (page += 1)}>
            <span>Suiv.</span>
            <AppIcon name="chevron-right" size={14} />
          </button>
        </div>
      </div>

      <DataTable
        caption="Données {selectedTable}"
        rows={pageData?.rows ?? []}
        {columns}
        getRowId={(row) => String(pkInfo(row)?.pkVal ?? JSON.stringify(row))}
        searchPlaceholder="Filtrer la page…"
        exportFilename="{selectedTable}-page-{page}.csv"
        loading={loadingRows}
        onRowSelect={(row) => {
          revealedCells = {};
          selectedRow = row;
        }}
      />
    {/if}
  {/if}
{/if}

<ExplorerRowDrawer
  tableName={selectedTable}
  columns={pageData?.columns ?? []}
  row={selectedRow}
  pkValue={selectedRow ? (pkInfo(selectedRow)?.pkVal ?? null) : null}
  {revealedCells}
  onClose={() => (selectedRow = null)}
  onReveal={(col) => void handleReveal(col)}
  onNavigateForeignKey={(tbl, col, val) => {
    selectedRow = null;
    onNavigateForeignKey(tbl, col, val);
  }}
/>

<style>
  .kpi-click { cursor: pointer; border-radius: 14px; }
  .table-pills, .pager-bar, .pager-btns { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .pager-bar { justify-content: space-between; }
  .tbl-heading { font-size: 13px; color: var(--muted); }
</style>
