<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { buildDocTree, filterDocPages, type DocTreeNode } from "./doc-meta";
  import type { DocPageSummary } from "./generated-types";

  interface Props {
    pages: readonly DocPageSummary[];
    activePageId: string | null;
    projectOptions: readonly string[];
    projectFilter: string;
    onProjectFilterChange: (projectKey: string) => void;
    onSelectPage: (pageId: string) => void;
    onCreatePage: (parentId: string | null) => void;
  }

  let {
    pages,
    activePageId,
    projectOptions,
    projectFilter,
    onProjectFilterChange,
    onSelectPage,
    onCreatePage,
  }: Props = $props();

  let searchQuery = $state("");
  let expandedIds = $state<Record<string, boolean>>({});

  let filteredPages = $derived(
    filterDocPages(pages, { projectKey: projectFilter, search: searchQuery }),
  );
  let pinnedPages = $derived(filteredPages.filter((p) => p.isPinned));
  let treeNodes = $derived(buildDocTree(filteredPages));

  function isExpanded(pageId: string): boolean {
    return expandedIds[pageId] !== false;
  }

  function toggleExpand(pageId: string): void {
    expandedIds = { ...expandedIds, [pageId]: !isExpanded(pageId) };
  }
</script>

<aside class="doc-rail" aria-label="Arborescence des pages">
  <div class="rail-head">
    <div class="rail-title-row">
      <span class="rail-heading">Pages</span>
      <span class="rail-count tabular-nums">{pages.length}</span>
    </div>
    <button
      type="button"
      class="ds-btn ds-btn-primary ds-btn-sm"
      title="Nouvelle page racine"
      onclick={() => onCreatePage(null)}
    >
      <AppIcon name="plus" size={13} />
      <span>Page</span>
    </button>
  </div>

  <div class="rail-filters">
    <select
      class="ds-select rail-select"
      value={projectFilter}
      aria-label="Filtrer les documents par projet"
      onchange={(e) => onProjectFilterChange((e.currentTarget as HTMLSelectElement).value)}
    >
      <option value="all">Tous les projets</option>
      {#each projectOptions as opt (opt)}
        <option value={opt}>{opt}</option>
      {/each}
    </select>

    <input
      type="search"
      class="ds-input rail-search"
      placeholder="Rechercher une page…"
      bind:value={searchQuery}
    />
  </div>

  {#if pinnedPages.length > 0}
    <div class="rail-group">
      <div class="group-caption">Épinglées</div>
      <div class="rail-list">
        {#each pinnedPages as pinned (pinned.id)}
          <button
            type="button"
            class="page-row"
            class:is-active={activePageId === pinned.id}
            onclick={() => onSelectPage(pinned.id)}
          >
            <span class="row-left">
              <AppIcon name="pin" size={12} />
              <span class="row-title">{pinned.title}</span>
            </span>
            <span class="row-meta tabular-nums">{pinned.blockCount}</span>
          </button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="rail-group rail-tree-wrap">
    <div class="group-caption">Espace wiki</div>

    {#if treeNodes.length === 0}
      <p class="rail-empty">Aucune page pour ce filtre.</p>
    {:else}
      {#snippet renderBranch(nodes: DocTreeNode[], depth: number)}
        {#each nodes as node (node.page.id)}
          {@const hasChildren = node.children.length > 0}
          {@const open = isExpanded(node.page.id)}
          <div class="tree-item" style:padding-left={`${depth * 14}px`}>
            <div class="tree-line" class:is-active={activePageId === node.page.id}>
              {#if hasChildren}
                <button
                  type="button"
                  class="chev-btn"
                  aria-label={open ? "Replier" : "Déplier"}
                  onclick={() => toggleExpand(node.page.id)}
                >
                  <AppIcon name={open ? "chevron-down" : "chevron-right"} size={12} />
                </button>
              {:else}
                <span class="chev-spacer"></span>
              {/if}

              <button
                type="button"
                class="tree-link"
                onclick={() => onSelectPage(node.page.id)}
              >
                <AppIcon name="file-text" size={13} />
                <span class="row-title">{node.page.title}</span>
              </button>

              <span class="row-actions">
                <button
                  type="button"
                  class="sub-add-btn"
                  title="Créer une sous-page"
                  aria-label={`Créer une sous-page dans ${node.page.title}`}
                  onclick={() => onCreatePage(node.page.id)}
                >
                  <AppIcon name="plus" size={12} />
                </button>
                <span class="row-meta tabular-nums">{node.page.blockCount}</span>
              </span>
            </div>

            {#if hasChildren && open}
              {@render renderBranch(node.children, depth + 1)}
            {/if}
          </div>
        {/each}
      {/snippet}

      {@render renderBranch(treeNodes, 0)}
    {/if}
  </div>
</aside>

<style>
  .doc-rail {
    width: 268px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px 12px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    min-height: 0;
  }

  .rail-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .rail-title-row { display: flex; align-items: center; gap: 6px; }
  .rail-heading { font-size: 13px; font-weight: 600; color: var(--text); }
  .rail-count { font-size: 11px; color: var(--muted); padding: 1px 6px; border-radius: 999px; background: var(--surface-2); border: 1px solid var(--border); }

  .rail-filters { display: flex; flex-direction: column; gap: 6px; }
  .rail-select, .rail-search { width: 100%; height: 30px; font-size: 12px; }

  .rail-group { display: flex; flex-direction: column; gap: 5px; }
  .rail-tree-wrap { flex: 1; min-height: 0; overflow-y: auto; }
  .group-caption { font-size: 11px; font-weight: 600; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; padding: 0 4px; }
  .rail-list { display: flex; flex-direction: column; gap: 2px; }

  .page-row, .tree-line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    height: 30px;
    padding: 0 6px;
    border-radius: 7px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12.5px;
    width: 100%;
    text-align: left;
  }

  .page-row { cursor: pointer; }
  .page-row:hover, .tree-line:hover { background: var(--bg-hover); color: var(--text); }
  .page-row.is-active, .tree-line.is-active { background: var(--surface-2); color: var(--text); font-weight: 500; }

  .row-left, .tree-link { display: flex; align-items: center; gap: 7px; flex: 1; min-width: 0; }
  .tree-link { border: none; background: transparent; color: inherit; font: inherit; cursor: pointer; padding: 0; height: 100%; text-align: left; }
  .row-title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .row-meta { font-size: 11px; color: var(--muted); flex-shrink: 0; }

  .chev-btn { width: 18px; height: 18px; border: none; border-radius: 4px; background: transparent; color: var(--muted); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .chev-btn:hover { background: var(--surface-2); color: var(--text); }
  .chev-spacer { width: 18px; flex-shrink: 0; }

  .row-actions { display: inline-flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .sub-add-btn { width: 20px; height: 20px; border: none; border-radius: 5px; background: transparent; color: var(--muted); cursor: pointer; opacity: 0; display: inline-flex; align-items: center; justify-content: center; }
  .tree-line:hover .sub-add-btn, .sub-add-btn:focus-visible { opacity: 1; }
  .sub-add-btn:hover { background: var(--surface); color: var(--text); }

  .rail-empty { margin: 8px 4px; font-size: 12px; color: var(--muted); }
</style>
