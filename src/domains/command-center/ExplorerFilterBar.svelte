<script lang="ts">
  import type { ColumnSchema, QueryFilter } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";

  interface Props {
    columns: readonly ColumnSchema[];
    sortBy: string;
    sortDir: "asc" | "desc";
    searchDraft: string;
    activeFilter: QueryFilter | null;
    onSortChange: (col: string, dir: "asc" | "desc") => void;
    onSearchSubmit: (value: string) => void;
    onApplyFilter: (filter: QueryFilter | null) => void;
  }

  let {
    columns,
    sortBy,
    sortDir,
    searchDraft = $bindable(""),
    activeFilter,
    onSortChange,
    onSearchSubmit,
    onApplyFilter,
  }: Props = $props();

  let filterCol = $state("");
  let filterOp = $state("eq");
  let filterVal = $state("");

  $effect(() => {
    if (activeFilter) {
      filterCol = activeFilter.column;
      filterOp = activeFilter.op;
      filterVal = activeFilter.value;
    } else if (!filterCol && columns.length > 0) {
      filterCol = columns[0].name;
    }
  });

  function handleFilterSubmit(event: Event): void {
    event.preventDefault();
    if (!filterCol) return;
    if (filterOp !== "is_null" && filterOp !== "not_null" && !filterVal.trim()) return;
    onApplyFilter({
      column: filterCol,
      op: filterOp,
      value: filterOp === "is_null" || filterOp === "not_null" ? "" : filterVal.trim(),
    });
  }
</script>

<div class="explorer-toolbar ds-card-nested">
  <form class="tool-group" onsubmit={handleFilterSubmit}>
    <select class="ds-select tool-select" bind:value={filterCol} aria-label="Colonne à filtrer">
      {#each columns as col (col.name)}
        <option value={col.name}>{col.name}</option>
      {/each}
    </select>

    <select class="ds-select tool-op" bind:value={filterOp} aria-label="Opérateur">
      <option value="eq">=</option>
      <option value="neq">!=</option>
      <option value="ilike">contient</option>
      <option value="is_null">est nul</option>
      <option value="not_null">non nul</option>
    </select>

    {#if filterOp !== "is_null" && filterOp !== "not_null"}
      <input
        type="text"
        class="ds-input tool-val"
        placeholder="Valeur…"
        bind:value={filterVal}
      />
    {/if}

    <button type="submit" class="ds-btn ds-btn-subtle ds-btn-sm">Filtrer</button>
    {#if activeFilter}
      <button
        type="button"
        class="ds-btn ds-btn-ghost ds-btn-sm"
        onclick={() => {
          filterVal = "";
          onApplyFilter(null);
        }}
      >
        Effacer
      </button>
    {/if}
  </form>

  <div class="tool-group">
    <select
      class="ds-select tool-select"
      value={sortBy}
      aria-label="Trier par colonne"
      onchange={(e) => onSortChange(e.currentTarget.value, sortDir)}
    >
      <option value="">Tri par défaut</option>
      {#each columns as col (col.name)}
        <option value={col.name}>Tri : {col.name}</option>
      {/each}
    </select>

    {#if sortBy}
      <button
        type="button"
        class="ds-btn ds-btn-subtle ds-btn-sm"
        onclick={() => onSortChange(sortBy, sortDir === "asc" ? "desc" : "asc")}
      >
        {sortDir === "asc" ? "ASC" : "DESC"}
      </button>
    {/if}

    <form
      class="tool-search"
      onsubmit={(e) => {
        e.preventDefault();
        onSearchSubmit(searchDraft);
      }}
    >
      <input
        type="search"
        class="ds-input search-input"
        placeholder="Recherche serveur…"
        bind:value={searchDraft}
      />
      <button type="submit" class="ds-btn ds-btn-subtle ds-btn-sm" aria-label="Rechercher">
        <AppIcon name="search" size={14} />
      </button>
    </form>
  </div>
</div>

<style>
  .explorer-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
    padding: 10px 12px;
  }

  .tool-group, .tool-search {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .tool-select { width: 150px; }
  .tool-op { width: 104px; }
  .tool-val { width: 140px; }
  .search-input { width: 180px; }
</style>
