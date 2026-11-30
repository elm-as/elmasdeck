<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import DataTable from "../design-system/DataTable.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type {
    ColumnSchema,
    PageResult,
    QueryFilter,
    SchemaInfo,
  } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import ExplorerFilterBar from "./ExplorerFilterBar.svelte";
  import ExplorerRowDrawer from "./ExplorerRowDrawer.svelte";
  import {
    buildExplorerTableColumns,
    copyExplorerValue,
    pickDefaultVisibleColumnKeys,
  } from "./table-cell-formatter";

  interface Props {
    dataSources: DataSourceSession;
    toasts: ToastController;
    initialConnectionId?: string | null;
    initialTableName?: string | null;
    initialFilter?: QueryFilter | null;
    onOpenConnections: () => void;
  }

  let {
    dataSources,
    toasts,
    initialConnectionId = null,
    initialTableName = null,
    initialFilter = null,
    onOpenConnections,
  }: Props = $props();

  let selectedConnId = $state("");
  let selectedTable = $state("");
  let activeFilter = $state<QueryFilter | null>(null);
  let sortBy = $state("");
  let sortDir = $state<"asc" | "desc">("desc");
  let searchDraft = $state("");
  let appliedSearch = $state("");
  let tableFilter = $state("");
  let page = $state(1);
  let pageSize = $state(25);
  let schema = $state<SchemaInfo | null>(null);
  let pageData = $state<PageResult | null>(null);
  let loadingRows = $state(false);
  let selectedRow = $state<Record<string, unknown> | null>(null);
  let revealedCells = $state<Record<string, string>>({});

  $effect(() => {
    activeFilter = initialFilter ?? null;
    page = 1;
  });

  $effect(() => {
    if (initialConnectionId) {
      selectedConnId = initialConnectionId;
    } else if (!selectedConnId && dataSources.connections.length > 0) {
      selectedConnId = dataSources.connections[0].id;
    }
  });

  $effect(() => {
    if (!selectedConnId) {
      schema = null;
      return;
    }
    void dataSources.loadSchema(selectedConnId).then((res) => {
      schema = res;
      if (initialTableName && res?.tables.some((t) => t.name === initialTableName)) {
        selectedTable = initialTableName;
      } else if (!selectedTable || !res?.tables.some((t) => t.name === selectedTable)) {
        selectedTable = res?.tables[0]?.name ?? "";
      }
      page = 1;
    });
  });

  $effect(() => {
    if (!selectedConnId || !selectedTable) {
      pageData = null;
      return;
    }
    void loadPage();
  });

  async function loadPage(): Promise<void> {
    if (!selectedConnId || !selectedTable) return;
    loadingRows = true;
    try {
      pageData = await dataSources.queryTable(selectedConnId, {
        table: selectedTable,
        search: appliedSearch.trim() || null,
        filters: activeFilter ? [activeFilter] : [],
        sortBy: sortBy || null,
        sortDir: sortBy ? sortDir : null,
        page,
        pageSize,
      });
    } catch (err) {
      toasts.push({
        tone: "danger",
        title: "Erreur de lecture",
        description: err instanceof Error ? err.message : String(err),
      });
    } finally {
      loadingRows = false;
    }
  }

  function handleNavigateForeignKey(
    targetTable: string,
    targetColumn: string,
    value: string,
  ): void {
    selectedRow = null;
    revealedCells = {};
    selectedTable = targetTable;
    activeFilter = { column: targetColumn, op: "eq", value };
    sortBy = "";
    appliedSearch = "";
    searchDraft = "";
    page = 1;
  }

  let filteredTables = $derived.by(() => {
    const tables = schema?.tables ?? [];
    const q = tableFilter.trim().toLowerCase();
    return q ? tables.filter((t) => t.name.toLowerCase().includes(q)) : tables;
  });

  let columns = $derived(buildExplorerTableColumns(pageData?.columns ?? []));
  let defaultVisibleKeys = $derived(pickDefaultVisibleColumnKeys(pageData?.columns ?? []));

  function pkInfo(row: Record<string, unknown>): { pkCol: string; pkVal: string } | null {
    const cols = pageData?.columns ?? [];
    const pkCol = cols.find((c) => c.isPrimaryKey)?.name ?? cols[0]?.name;
    if (!pkCol || row[pkCol] === undefined || row[pkCol] === null) return null;
    return { pkCol, pkVal: String(row[pkCol]) };
  }

  async function handleReveal(col: ColumnSchema): Promise<void> {
    if (!selectedRow || !selectedConnId || !selectedTable) return;
    const pk = pkInfo(selectedRow);
    if (!pk) return;
    try {
      const value = await dataSources.revealCell({
        connectionId: selectedConnId,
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
</script>

<section class="explorer-page">
  {#if dataSources.connections.length === 0}
    <div class="ds-card">
      <EmptyState
        icon="database"
        title="Aucune base connectée"
        description="Connectez une source dans Paramètres → Connexions pour explorer ses tables en lecture sécurisée."
        actionLabel="Configurer les connexions"
        onAction={onOpenConnections}
      />
    </div>
  {:else}
    <div class="explorer-layout">
      <aside class="ds-card tables-rail">
        <label class="rail-label" for="exp-conn-select">Source active</label>
        <select id="exp-conn-select" class="ds-select" bind:value={selectedConnId}>
          {#each dataSources.connections as conn (conn.id)}
            <option value={conn.id}>{conn.name}</option>
          {/each}
        </select>

        <div class="rail-label spacer">Tables ({schema?.tables.length ?? 0})</div>
        {#if (schema?.tables.length ?? 0) > 6}
          <input type="search" class="ds-input rail-search" placeholder="Filtrer tables…" bind:value={tableFilter} />
        {/if}
        <div class="table-list">
          {#each filteredTables as tbl (tbl.name)}
            <button
              type="button"
              class="table-btn"
              class:is-active={selectedTable === tbl.name}
              onclick={() => {
                selectedTable = tbl.name;
                activeFilter = null;
                sortBy = "";
                appliedSearch = "";
                searchDraft = "";
                page = 1;
              }}
            >
              <span class="mono">{tbl.name}</span>
              <span class="tabular-nums row-est">{tbl.estimatedRows}</span>
            </button>
          {/each}
        </div>
      </aside>

      <div class="explorer-main">
        <div class="explorer-bar">
          <div class="bar-left">
            <h1 class="mono">{selectedTable || "Sélectionnez une table"}</h1>
            {#if pageData}
              <Badge tone="neutral" size="sm">{pageData.totalEstimate} lignes est.</Badge>
              <Badge tone="accent" size="sm">Page {page}</Badge>
            {/if}
          </div>
          <div class="bar-actions">
            <select
              class="ds-select page-size-sel tabular-nums"
              value={pageSize}
              aria-label="Lignes par page"
              onchange={(e) => {
                pageSize = Number((e.currentTarget as HTMLSelectElement).value) || 25;
                page = 1;
              }}
            >
              <option value={25}>25 / page</option>
              <option value={50}>50 / page</option>
              <option value={100}>100 / page</option>
            </select>
            <button
              type="button"
              class="ds-btn ds-btn-subtle ds-btn-sm"
              disabled={page <= 1 || loadingRows}
              onclick={() => {
                page = Math.max(1, page - 1);
              }}
            >
              <AppIcon name="chevron-left" size={14} />
              <span>Préc.</span>
            </button>
            <button
              type="button"
              class="ds-btn ds-btn-subtle ds-btn-sm"
              disabled={!pageData || pageData.rows.length < pageSize || loadingRows}
              onclick={() => {
                page += 1;
              }}
            >
              <span>Suiv.</span>
              <AppIcon name="chevron-right" size={14} />
            </button>
          </div>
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
        {/if}

        <DataTable
          caption="Exploration de {selectedTable}"
          rows={pageData?.rows ?? []}
          {columns}
          {defaultVisibleKeys}
          storageKey={selectedConnId && selectedTable ? `explorer:${selectedConnId}:${selectedTable}` : ""}
          getRowId={(row) => String(pkInfo(row)?.pkVal ?? JSON.stringify(row))}
          searchPlaceholder="Filtrer la page courante…"
          exportFilename="{selectedTable || 'export'}-page-{page}.csv"
          loading={loadingRows}
          onCopyCell={(val, label) => void copyExplorerValue(val, label, toasts)}
          onRowSelect={(row) => {
            revealedCells = {};
            selectedRow = row;
          }}
        />
      </div>
    </div>
  {/if}
</section>

<ExplorerRowDrawer
  tableName={selectedTable}
  columns={pageData?.columns ?? []}
  row={selectedRow}
  pkValue={selectedRow ? (pkInfo(selectedRow)?.pkVal ?? null) : null}
  {revealedCells}
  onClose={() => (selectedRow = null)}
  onReveal={(col) => void handleReveal(col)}
  onNavigateForeignKey={handleNavigateForeignKey}
  onCopyValue={(val, label) => void copyExplorerValue(val, label, toasts)}
/>

<style>
  .explorer-page { height: 100%; overflow: hidden; padding: var(--page-margin); }
  .explorer-layout { height: 100%; display: grid; grid-template-columns: 240px minmax(0, 1fr); gap: 16px; }
  .tables-rail { display: flex; flex-direction: column; gap: 8px; min-height: 0; }
  .rail-label { font-size: 11.5px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .rail-search { height: 30px; font-size: 12px; }
  .page-size-sel { height: 28px; font-size: 12px; }
  .spacer { margin-top: 8px; }
  .table-list { flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 4px; }
  .table-btn { width: 100%; padding: 8px 10px; border-radius: 8px; border: 1px solid transparent; background: transparent; color: var(--text-secondary); display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12.5px; cursor: pointer; text-align: left; }
  .table-btn:hover { background: var(--surface-2); color: var(--text); }
  .table-btn.is-active { background: var(--accent-dim); border-color: var(--accent-border); color: var(--text); }
  .row-est { font-size: 11px; color: var(--muted); }
  .explorer-main { min-width: 0; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 14px; }
  .explorer-bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .bar-left, .bar-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .bar-left h1 { margin: 0; font-size: 17px; font-weight: 600; }
</style>
