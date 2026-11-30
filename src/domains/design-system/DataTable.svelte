<script lang="ts" generics="T">
  import "./data-table.css";
  import AppIcon from "../shell/AppIcon.svelte";
  import Badge from "./Badge.svelte";
  import DataTableColumnPicker from "./DataTableColumnPicker.svelte";
  import EmptyState from "./EmptyState.svelte";
  import Skeleton from "./Skeleton.svelte";
  import {
    buildCsvContent,
    buildJsonContent,
    downloadCsvFile,
    downloadTextFile,
    filterTableRows,
    loadTablePrefs,
    saveTablePrefs,
    sortTableRows,
    type DataTableColumn,
    type TableDensity,
    type TableFilterOption,
    type TableSortState,
  } from "./table-types";

  interface Props {
    caption: string;
    rows: readonly T[];
    columns: readonly DataTableColumn<T>[];
    getRowId: (row: T) => string;
    selectedId?: string | null;
    searchPlaceholder?: string;
    statusOptions?: readonly TableFilterOption[];
    getStatus?: (row: T) => string;
    exportFilename?: string;
    loading?: boolean;
    defaultVisibleKeys?: readonly string[];
    storageKey?: string;
    enableColumnPicker?: boolean;
    enableDensityToggle?: boolean;
    onRowSelect?: (row: T) => void;
    onCopyCell?: (value: string, columnLabel: string) => void;
  }

  let {
    caption,
    rows,
    columns,
    getRowId,
    selectedId = null,
    searchPlaceholder = "Rechercher…",
    statusOptions = [],
    getStatus,
    exportFilename = "export.csv",
    loading = false,
    defaultVisibleKeys,
    storageKey = "",
    enableColumnPicker = true,
    enableDensityToggle = true,
    onRowSelect,
    onCopyCell,
  }: Props = $props();

  const uid = $props.id();
  const captionId = `ds-table-cap-${uid}`;

  let query = $state("");
  let statusFilter = $state("all");
  let sort = $state<TableSortState | null>(null);
  let sortAnnouncement = $state("");
  let density = $state<TableDensity>("normal");
  let customVisibleKeys = $state<string[] | null>(null);
  let lastStorageKey = $state("");

  let fallbackKeys = $derived(
    defaultVisibleKeys && defaultVisibleKeys.length > 0
      ? [...defaultVisibleKeys]
      : columns.map((c) => c.key),
  );

  $effect(() => {
    const colKeySig = columns.map((c) => c.key).join("|");
    void colKeySig;
    if (storageKey && storageKey !== lastStorageKey) {
      lastStorageKey = storageKey;
      const saved = loadTablePrefs(storageKey);
      if (saved.density) density = saved.density;
      const validSet = new Set(columns.map((c) => c.key));
      const cleanSaved = (saved.visibleKeys ?? []).filter((k) => validSet.has(k));
      customVisibleKeys = cleanSaved.length > 0 ? cleanSaved : null;
    } else if (!storageKey) {
      lastStorageKey = "";
      customVisibleKeys = null;
    }
  });

  let activeVisibleKeys = $derived.by(() => {
    const valid = new Set(columns.map((c) => c.key));
    const source = customVisibleKeys ?? fallbackKeys;
    const filtered = source.filter((k) => valid.has(k));
    return filtered.length > 0 ? filtered : columns.map((c) => c.key);
  });

  let visibleColumns = $derived.by(() => {
    const set = new Set(activeVisibleKeys);
    return columns.filter((c) => set.has(c.key));
  });

  let filteredRows = $derived(
    filterTableRows({ rows, columns, query, statusFilter, getStatus }),
  );
  let sortedRows = $derived(sortTableRows(filteredRows, columns, sort));

  function persistPrefs(nextKeys: string[] | null, nextDensity: TableDensity): void {
    if (!storageKey) return;
    saveTablePrefs(storageKey, {
      visibleKeys: nextKeys ?? undefined,
      density: nextDensity,
    });
  }

  function handleToggleColumn(key: string): void {
    const current = [...activeVisibleKeys];
    const exists = current.includes(key);
    if (exists && current.length <= 1) return;
    const next = exists ? current.filter((k) => k !== key) : [...current, key];
    customVisibleKeys = next;
    persistPrefs(next, density);
  }

  function handleSetDensity(next: TableDensity): void {
    density = next;
    persistPrefs(customVisibleKeys, next);
  }

  function handleSort(col: DataTableColumn<T>): void {
    if (!col.sortable) return;
    const nextDirection =
      sort?.key === col.key && sort.direction === "ascending" ? "descending" : "ascending";
    sort = { key: col.key, direction: nextDirection };
    const dirLabel = nextDirection === "ascending" ? "croissant" : "décroissant";
    sortAnnouncement = `Trié par ${col.label}, ordre ${dirLabel}, ${sortedRows.length} lignes`;
  }

  function handleExportCsv(): void {
    downloadCsvFile(exportFilename, buildCsvContent(sortedRows, visibleColumns));
  }

  function handleExportJson(): void {
    const jsonName = `${exportFilename.replace(/\.csv$/i, "")}.json`;
    downloadTextFile(jsonName, buildJsonContent(sortedRows, visibleColumns), "application/json;charset=utf-8;");
  }

  function handleCopy(value: string, label: string): void {
    if (onCopyCell) {
      onCopyCell(value, label);
      return;
    }
    if (typeof navigator !== "undefined" && navigator.clipboard) {
      void navigator.clipboard.writeText(value);
    }
  }
</script>

<div class="ds-card ds-table-shell">
  <div class="table-toolbar">
    <div class="toolbar-filters">
      <div class="search-field-wrap">
        <span class="search-glyph" aria-hidden="true">
          <AppIcon name="search" size={14} />
        </span>
        <input
          type="search"
          class="ds-input search-control"
          placeholder={searchPlaceholder}
          aria-label={searchPlaceholder}
          bind:value={query}
        />
      </div>

      {#if statusOptions.length > 0 && getStatus}
        <select class="ds-select" aria-label="Filtrer par statut" bind:value={statusFilter}>
          {#each statusOptions as opt (opt.value)}
            <option value={opt.value}>{opt.label}</option>
          {/each}
        </select>
      {/if}
    </div>

    <div class="toolbar-meta">
      <span class="row-count tabular-nums">
        {sortedRows.length} résultat{sortedRows.length > 1 ? "s" : ""}
      </span>

      {#if enableDensityToggle}
        <div class="ds-segmented" role="group" aria-label="Densité du tableau">
          <button type="button" class="ds-seg-btn" class:is-active={density === "compact"} title="Compact" onclick={() => handleSetDensity("compact")}>S</button>
          <button type="button" class="ds-seg-btn" class:is-active={density === "normal"} title="Standard" onclick={() => handleSetDensity("normal")}>M</button>
          <button type="button" class="ds-seg-btn" class:is-active={density === "comfortable"} title="Confortable" onclick={() => handleSetDensity("comfortable")}>L</button>
        </div>
      {/if}

      {#if enableColumnPicker && columns.length > 1}
        <DataTableColumnPicker
          {columns}
          visibleKeys={activeVisibleKeys}
          defaultKeys={fallbackKeys}
          onToggleKey={handleToggleColumn}
          onResetKeys={() => {
            customVisibleKeys = null;
            persistPrefs(null, density);
          }}
          onShowAllKeys={() => {
            const all = columns.map((c) => c.key);
            customVisibleKeys = all;
            persistPrefs(all, density);
          }}
        />
      {/if}

      <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={handleExportCsv} disabled={sortedRows.length === 0}>
        <AppIcon name="download" size={14} />
        <span>CSV</span>
      </button>
      <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={handleExportJson} disabled={sortedRows.length === 0}>
        <span>JSON</span>
      </button>
    </div>
  </div>

  <div class="sr-only" role="status">{sortAnnouncement}</div>

  {#if loading}
    <Skeleton variant="table" rows={5} />
  {:else if sortedRows.length === 0}
    <EmptyState
      icon="filter"
      title="Aucun enregistrement trouvé"
      description="Modifiez la recherche ou réinitialisez le filtre de statut."
      actionLabel={query || statusFilter !== "all" ? "Réinitialiser les filtres" : ""}
      onAction={() => {
        query = "";
        statusFilter = "all";
      }}
    />
  {:else}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="table-scroll" role="region" aria-labelledby={captionId} tabindex="0">
      <table class="ds-table density-{density}">
        <caption id={captionId} class="sr-only">{caption}</caption>
        <thead>
          <tr>
            {#each visibleColumns as col, colIndex (col.key)}
              {@const isSorted = sort?.key === col.key}
              <th
                scope="col"
                class:sticky-col={colIndex === 0}
                class:align-right={col.align === "right"}
                aria-sort={isSorted ? sort?.direction : undefined}
                style:width={col.width}
              >
                {#if col.sortable}
                  <button
                    type="button"
                    class="sort-btn"
                    class:align-right={col.align === "right"}
                    onclick={() => handleSort(col)}
                  >
                    <span>{col.label}</span>
                    <span class="sort-indicator" aria-hidden="true">
                      <AppIcon name={isSorted && sort?.direction === "descending" ? "arrow-down" : "arrow-up"} size={12} />
                    </span>
                  </button>
                {:else}
                  <span class="th-label">{col.label}</span>
                {/if}
              </th>
            {/each}
            {#if onRowSelect}
              <th scope="col" class="align-right action-col">
                <span class="sr-only">Détails</span>
              </th>
            {/if}
          </tr>
        </thead>
        <tbody>
          {#snippet cellBody(col: DataTableColumn<T>, row: T, allowPrimary: boolean)}
            {@const isNullVal = col.isNull?.(row) ?? false}
            {@const tone = !isNullVal && col.badgeTone ? col.badgeTone(row) : undefined}
            {@const textVal = col.cellText(row)}
            {@const copyVal = !isNullVal && col.copyValue ? col.copyValue(row) : null}
            <div class="cell-wrap" class:align-right={!allowPrimary && col.align === "right"}>
              {#if isNullVal}
                <span class="null-chip">NULL</span>
              {:else if tone}
                <Badge {tone} dot size="sm">{textVal}</Badge>
              {:else if allowPrimary && onRowSelect}
                <button type="button" class="row-primary-btn" class:mono={col.mono} onclick={() => onRowSelect(row)}>
                  {textVal}
                </button>
              {:else}
                <span class="cell-main">{textVal}</span>
              {/if}
              {#if copyVal}
                <button type="button" class="cell-copy-btn" title="Copier" aria-label="Copier {col.label}" onclick={() => handleCopy(copyVal, col.label)}>
                  <AppIcon name="copy" size={11} />
                </button>
              {/if}
            </div>
            {#if col.cellSubtext}
              <div class="cell-sub">{col.cellSubtext(row)}</div>
            {/if}
          {/snippet}

          {#each sortedRows as row (getRowId(row))}
            {@const rowId = getRowId(row)}
            <tr class:is-selected={selectedId === rowId}>
              {#each visibleColumns as col, colIndex (col.key)}
                {@const tip = col.tooltip ? col.tooltip(row) : col.cellText(row)}
                {#if colIndex === 0}
                  <th scope="row" class="sticky-col" class:align-right={col.align === "right"} class:mono={col.mono} class:tabular-nums={!col.mono} title={tip}>
                    {@render cellBody(col, row, true)}
                  </th>
                {:else}
                  <td class:align-right={col.align === "right"} class:mono={col.mono} class:tabular-nums={!col.mono} title={tip}>
                    {@render cellBody(col, row, false)}
                  </td>
                {/if}
              {/each}

              {#if onRowSelect}
                <td class="align-right action-col">
                  <button
                    type="button"
                    class="ds-btn ds-btn-ghost ds-btn-sm row-inspect-btn"
                    onclick={() => onRowSelect(row)}
                    aria-label="Ouvrir le détail de {rowId}"
                  >
                    <span>Détail</span>
                    <AppIcon name="chevron-right" size={13} />
                  </button>
                </td>
              {/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>
