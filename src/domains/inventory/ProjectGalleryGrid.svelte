<script lang="ts">
  import type { ProjectEntry } from "./inventory-types";
  import { formatDueDate, PROJECT_STATUS_META } from "../studio/studio-service";
  import type { ProjectMeta } from "../studio/studio-types";

  interface Props {
    projects: readonly ProjectEntry[];
    metaById: Readonly<Record<string, ProjectMeta>>;
    runningIds: ReadonlySet<string>;
    isLoading?: boolean;
    onOpenSheet: (project: ProjectEntry) => void;
    onOpenGit: (project: ProjectEntry) => void;
    onOpenIde: (path: string) => void;
  }

  let { projects, metaById, runningIds, isLoading = false, onOpenSheet, onOpenGit, onOpenIde }: Props = $props();

  function pickCoverTint(name: string): string {
    const palettes = [
      "var(--cover-tint-0)",
      "var(--cover-tint-1)",
      "var(--cover-tint-2)",
      "var(--cover-tint-3)",
    ];
    let hash = 0;
    for (let i = 0; i < name.length; i += 1) hash = (hash * 31 + name.charCodeAt(i)) | 0;
    return palettes[Math.abs(hash) % palettes.length];
  }
</script>

<div class="gallery" aria-busy={isLoading} data-skeleton={isLoading && projects.length === 0 ? "" : undefined}>
  {#if isLoading && projects.length === 0}
    {#each [0, 1, 2, 3, 4, 5] as idx (idx)}
      <article class="surface-card card skeleton">
        <div class="card-cover"></div>
        <div class="card-body">
          <div class="skeleton-line med"></div>
          <div class="skeleton-line short"></div>
          <div class="card-meta">
            <div class="skeleton-pill"></div>
            <div class="skeleton-line short"></div>
          </div>
        </div>
      </article>
    {/each}
  {:else if projects.length === 0}
    <p class="empty-note empty-span">Aucun projet trouvé.</p>
  {:else}
    {#each projects as project (project.id)}
    {@const meta = metaById[project.id]}
    {@const totalTodos = meta?.todos.length ?? 0}
    {@const doneTodos = (meta?.todos ?? []).filter((t) => t.done).length}
    {@const openTodos = totalTodos - doneTodos}
    {@const due = formatDueDate(meta?.dueDate ?? null)}
    {@const isRunning = runningIds.has(project.id)}
    <article class="surface-card card">
      <button type="button" class="card-cover" onclick={() => onOpenSheet(project)}>
        {#if meta?.coverImage}
          <img src={meta.coverImage} alt="" />
        {:else}
          <div class="cover-fallback" style="background: {pickCoverTint(project.name)};">
            <span class="cover-initial">{project.name.slice(0, 2).toUpperCase()}</span>
          </div>
        {/if}

        <div class="cover-badges">
          {#if isRunning}
            <span class="badge badge-ok">Actif</span>
          {:else if meta?.status}
            <span class="badge {PROJECT_STATUS_META[meta.status].tone}">
              {PROJECT_STATUS_META[meta.status].label}
            </span>
          {/if}
          {#if due.label}
            <span class="badge tabular {due.overdue ? 'badge-err' : due.soon ? 'badge-warn' : ''}">
              {due.label}
            </span>
          {/if}
        </div>
      </button>

      <div class="card-body">
        <button type="button" class="card-title-btn" onclick={() => onOpenSheet(project)}>
          <h3>{project.name}</h3>
          {#if meta?.summary}
            <p class="summary">{meta.summary}</p>
          {:else}
            <p class="summary muted tabular">{project.relativePath}</p>
          {/if}
        </button>

        <div class="card-meta">
          <div class="pills">
            {#each project.stacks.slice(0, 3) as stack (stack)}
              <span class="badge">{stack}</span>
            {/each}
          </div>

          <div class="counters tabular">
            {#if openTodos > 0}
              <span title="Tâches en cours">{openTodos} to-do</span>
            {/if}
            {#if (meta?.videos.length ?? 0) > 0}
              <span title="Vidéos">{meta.videos.length} vid.</span>
            {/if}
            {#if (meta?.photos.length ?? 0) > 0}
              <span title="Photos">{meta.photos.length} img.</span>
            {/if}
          </div>
        </div>

        {#if totalTodos > 0}
          <div class="todo-progress" title="{doneTodos}/{totalTodos} tâches terminées">
            <span class="todo-bar">
              <span class="todo-fill" style="width: {Math.round((doneTodos / totalTodos) * 100)}%;"></span>
            </span>
            <span class="tabular muted">{doneTodos}/{totalTodos}</span>
          </div>
        {/if}

        <div class="card-foot">
          <span class="git-mini tabular">
            {#if project.git}
              {project.git.branch}{#if project.git.dirtyCount > 0} · {project.git.dirtyCount} mod.{/if}
            {:else}
              Hors Git
            {/if}
          </span>
          <div class="foot-actions">
            <button type="button" class="btn btn-ghost" onclick={() => onOpenGit(project)}>Git</button>
            <button type="button" class="btn btn-ghost" onclick={() => onOpenIde(project.path)}>IDE</button>
          </div>
        </div>
      </div>
    </article>
    {/each}
  {/if}
</div>

<style>
  .gallery {
    padding: 18px 20px 28px;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(270px, 1fr));
    gap: 14px;
  }

  .card {
    overflow: hidden;
    display: flex;
    flex-direction: column;
    transition: border-color 0.14s ease, transform 0.12s ease;
  }

  .card:hover {
    border-color: var(--border-strong);
    transform: translateY(-1px);
  }

  .card-cover {
    position: relative;
    height: 112px;
    padding: 0;
    border: none;
    background: var(--bg-stage);
    cursor: pointer;
    overflow: hidden;
    width: 100%;
  }

  .card-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .cover-fallback {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .cover-initial {
    font-size: 26px;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: var(--cover-initial-fg);
  }

  .cover-badges {
    position: absolute;
    top: 8px;
    left: 8px;
    right: 8px;
    display: flex;
    justify-content: space-between;
    gap: 6px;
  }

  .cover-badges .badge {
    background: var(--bg-surface);
  }

  .card-body {
    padding: 12px 13px 10px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    flex: 1;
  }

  .card-title-btn {
    border: none;
    background: none;
    padding: 0;
    text-align: left;
    cursor: pointer;
    color: inherit;
  }

  .card-title-btn h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .summary {
    margin: 3px 0 0;
    font-size: 12px;
    color: var(--text-secondary);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .muted {
    color: var(--text-muted);
    font-size: 11px;
  }

  .card-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: auto;
  }

  .pills,
  .counters {
    display: flex;
    gap: 5px;
    flex-wrap: wrap;
    font-size: 11px;
    color: var(--text-muted);
  }

  .todo-progress {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .todo-bar {
    flex: 1;
    height: 4px;
    border-radius: 999px;
    background: var(--bg-track);
    overflow: hidden;
  }

  .todo-fill {
    display: block;
    height: 100%;
    border-radius: 999px;
    background: var(--status-ok);
  }

  .card-foot {
    padding-top: 8px;
    border-top: 1px solid var(--border-hairline);
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .git-mini {
    font-size: 11px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .foot-actions {
    display: flex;
    gap: 2px;
  }

  .empty-span {
    grid-column: 1 / -1;
  }
</style>
