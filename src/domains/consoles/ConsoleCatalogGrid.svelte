<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import EmptyState from "../shell/EmptyState.svelte";
  import {
    CONSOLE_GROUP_META,
    type ConsoleCandidate,
    type ConsoleGroupId,
    type ConsoleHistoryEntry,
  } from "./console-types";

  type FilterScope = "all" | "favorites" | ConsoleGroupId | "history";

  interface Props {
    candidates: readonly ConsoleCandidate[];
    history: readonly ConsoleHistoryEntry[];
    favoriteIds: ReadonlySet<string>;
    isProbing: boolean;
    onOpenCandidate: (item: ConsoleCandidate) => void;
    onOpenCustomUrl: (url: string, group: ConsoleGroupId) => void;
    onToggleFavorite: (item: ConsoleCandidate) => void;
    onOpenExternal: (url: string) => void;
    onOpenIde: (path: string) => void;
    onReprobe: () => void;
    onClearHistory: () => void;
  }

  let {
    candidates,
    history,
    favoriteIds,
    isProbing,
    onOpenCandidate,
    onOpenCustomUrl,
    onToggleFavorite,
    onOpenExternal,
    onReprobe,
    onClearHistory,
  }: Props = $props();

  let scope = $state<FilterScope>("all");
  let query = $state("");

  let visible = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return candidates.filter((c) => {
      if (scope === "favorites" && !favoriteIds.has(c.id)) return false;
      if ((scope === "admin" || scope === "cloud" || scope === "local" || scope === "custom") && c.group !== scope) {
        return false;
      }
      return !q || c.title.toLowerCase().includes(q) || c.url.toLowerCase().includes(q);
    });
  });

  function looksLikeDirectUrl(text: string): boolean {
    const v = text.trim();
    return /^https?:\/\//i.test(v) || /^localhost:\d+/i.test(v) || /^[a-z0-9-]+\.[a-z]{2,}/i.test(v);
  }

  function handleSearchSubmit(event: Event) {
    event.preventDefault();
    const raw = query.trim();
    if (!raw) return;
    if (visible.length === 1) {
      onOpenCandidate(visible[0]);
      return;
    }
    if (looksLikeDirectUrl(raw)) {
      const grp: ConsoleGroupId = /^localhost/i.test(raw) ? "local" : "custom";
      onOpenCustomUrl(raw, grp);
      query = "";
    }
  }
</script>

<div class="catalog-wrap">
  <header class="view-toolbar">
    <div class="view-toolbar-group">
      <h2 class="sr-only">Consoles</h2>
      <div class="segmented" role="group" aria-label="Groupes de consoles">
        <button type="button" class:active={scope === "all"} onclick={() => (scope = "all")}>
          Toutes <span class="tabular">{candidates.length}</span>
        </button>
        <button type="button" class:active={scope === "admin"} onclick={() => (scope = "admin")}>Admin</button>
        <button type="button" class:active={scope === "cloud"} onclick={() => (scope = "cloud")}>Cloud</button>
        <button type="button" class:active={scope === "local"} onclick={() => (scope = "local")}>Localhost</button>
        <button type="button" class:active={scope === "favorites"} onclick={() => (scope = "favorites")}>Favoris</button>
        <button type="button" class:active={scope === "history"} onclick={() => (scope = "history")}>Historique</button>
      </div>
    </div>

    <form class="view-toolbar-group" onsubmit={handleSearchSubmit}>
      <div class="search-wrap">
        <AppIcon name="search" size={13} class="search-icon" />
        <input
          class="search-field wide-search"
          type="search"
          bind:value={query}
          placeholder="Filtrer ou saisir une URL (Entrée)…"
        />
      </div>
      {#if looksLikeDirectUrl(query)}
        <button type="submit" class="btn btn-accent">Charger l'URL</button>
      {/if}
      <button type="button" class="btn btn-ghost" disabled={isProbing} title="Sonder les portails /admin" onclick={onReprobe}>
        <AppIcon name="refresh" size={13} />
        <span>{isProbing ? "Sondage…" : "Sonder"}</span>
      </button>
    </form>
  </header>

  <div class="view-body">
    {#if scope === "history"}
      {#if history.length === 0}
        <EmptyState
          icon="history"
          title="Historique de navigation vide"
          description="Les consoles ouvertes sont conservées ici pour un réaccès rapide."
        />
      {:else}
        <div class="history-head">
          <span class="cell-sub">{history.length} session(s) récente(s)</span>
          <button type="button" class="btn btn-ghost btn-sm" onclick={onClearHistory}>Effacer</button>
        </div>
        <table class="data-table">
          <thead>
            <tr>
              <th>Console</th>
              <th>Groupe</th>
              <th>Adresse</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {#each history as h (h.url + h.visitedAt)}
              <tr>
                <td class="cell-title">{h.title}</td>
                <td class="cell-sub">{CONSOLE_GROUP_META[h.group].label}</td>
                <td class="cell-sub tabular">{h.url}</td>
                <td>
                  <div class="hover-actions">
                    <button type="button" class="btn btn-sm" onclick={() => onOpenCustomUrl(h.url, h.group)}>
                      Rouvrir
                    </button>
                  </div>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {:else if visible.length === 0}
      <EmptyState
        icon="consoles"
        title="Aucune console dans ce filtre"
        description="Saisissez une URL dans la barre ci-dessus ou changez de groupe."
      />
    {:else}
      <div class="console-grid">
        {#each visible as item (item.id)}
          {@const isFav = favoriteIds.has(item.id)}
          <article class="surface-card console-card">
            <button type="button" class="card-open" onclick={() => onOpenCandidate(item)}>
              <span class="status-dot {item.reachable === true ? 'dot-ok' : item.reachable === false ? 'dot-idle' : 'dot-info'}"></span>
              <div class="card-titles">
                <span class="card-name">{item.title}</span>
                <span class="card-url tabular">{item.url.replace(/^https?:\/\//, "")}</span>
              </div>
            </button>

            <div class="card-actions">
              <button
                type="button"
                class="icon-btn subtle-act"
                title="Navigateur externe"
                aria-label="Ouvrir externe"
                onclick={() => onOpenExternal(item.url)}
              >
                <AppIcon name="external-link" size={13} />
              </button>
              <button
                type="button"
                class="icon-btn"
                class:active={isFav}
                title={isFav ? "Retirer des favoris" : "Ajouter aux favoris"}
                aria-label="Favori"
                onclick={() => onToggleFavorite(item)}
              >
                <AppIcon name={isFav ? "star-filled" : "star"} size={13} />
              </button>
              <button type="button" class="btn btn-sm open-btn" onclick={() => onOpenCandidate(item)}>
                Ouvrir
              </button>
            </div>
          </article>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .catalog-wrap { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .wide-search { width: 250px; }
  .history-head { padding: 8px 20px; border-bottom: 1px solid var(--border-hairline); display: flex; align-items: center; justify-content: space-between; }
  .console-grid { padding: 20px 24px 32px; display: grid; grid-template-columns: repeat(auto-fill, minmax(310px, 1fr)); gap: 10px; }
  .console-card { padding: 11px 14px; display: flex; align-items: center; justify-content: space-between; gap: 10px; transition: border-color var(--transition-fast), background-color var(--transition-fast); }
  .console-card:hover { border-color: var(--border-strong); background: var(--bg-surface-hover); }
  .card-open { flex: 1; min-width: 0; border: none; background: none; padding: 0; text-align: left; display: flex; align-items: center; gap: 11px; cursor: pointer; color: inherit; }
  .card-titles { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .card-name { font-size: 13px; font-weight: 500; color: var(--text-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .card-url { font-size: 11.5px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .card-actions { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .subtle-act, .open-btn { opacity: 0; transition: opacity var(--transition-fast); }
  .console-card:hover .subtle-act, .console-card:hover .open-btn, .card-actions:focus-within .open-btn { opacity: 1; }
</style>
