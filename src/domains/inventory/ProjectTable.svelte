<script lang="ts">
  import type { NetlifySiteSummary } from "../netlify/netlify-types";
  import type { RunningProcess } from "../runner/runner-types";
  import type { PreferencesSession } from "../settings/preferences-session.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import ProjectSheet from "../studio/ProjectSheet.svelte";
  import type { ProjectMeta } from "../studio/studio-types";
  import ConfirmDialog from "../shell/ConfirmDialog.svelte";
  import EmptyState from "../shell/EmptyState.svelte";
  import { filterProjects } from "./inventory-service";
  import type { ProjectEntry, ProjectScopeFilter } from "./inventory-types";
  import ProjectGalleryGrid from "./ProjectGalleryGrid.svelte";

  type ExtendedScope = ProjectScopeFilter | "favorites";
  type ProjectSort = "default" | "name" | "dirty" | "running";

  interface Props {
    projects: readonly ProjectEntry[]; sites?: readonly NetlifySiteSummary[];
    metaById: Readonly<Record<string, ProjectMeta>>; runningProcesses: readonly RunningProcess[];
    preferences?: PreferencesSession; activeSheetId: string | null; isLoading?: boolean;
    onSelectSheet: (projectId: string | null) => void;
    onSaveMeta: (projectId: string, meta: ProjectMeta) => void;
    onOpenIde: (path: string) => void; onOpenFolder: (path: string) => void;
    onRunProject: (project: ProjectEntry) => void; onStopProject: (projectId: string) => void;
    onOpenGit: (project: ProjectEntry) => void; onOpenExternal: (url: string) => void;
  }

  let {
    projects, sites = [], metaById, runningProcesses, preferences, activeSheetId,
    isLoading = false, onSelectSheet, onSaveMeta, onOpenIde, onOpenFolder,
    onRunProject, onStopProject, onOpenGit, onOpenExternal,
  }: Props = $props();

  let query = $state("");
  let scope = $state<ExtendedScope>("all");
  let sortBy = $state<ProjectSort>("default");
  let modeOverride = $state<"cards" | "table" | null>(null);
  let pendingStopProject = $state<ProjectEntry | null>(null);

  let mode = $derived(modeOverride ?? preferences?.prefs.defaultProjectsView ?? "table");
  let runningIds = $derived(new Set(runningProcesses.map((p) => p.projectId)));
  let siteById = $derived(new Map(sites.map((s) => [s.id, s])));
  let favoriteIds = $derived(
    new Set((preferences?.prefs.favorites ?? []).filter((f) => f.kind === "project").map((f) => f.id)),
  );

  let visibleProjects = $derived.by(() => {
    const baseScope: ProjectScopeFilter = scope === "favorites" ? "all" : scope;
    const filtered = filterProjects(projects, query, baseScope).filter((p) =>
      scope === "favorites" ? favoriteIds.has(`proj-${p.id}`) : true,
    );
    if (sortBy === "default") return filtered;
    return [...filtered].sort((a, b) => {
      if (sortBy === "running") {
        const diff = (runningIds.has(b.id) ? 1 : 0) - (runningIds.has(a.id) ? 1 : 0);
        if (diff !== 0) return diff;
      }
      if (sortBy === "dirty") {
        const diff = (b.git?.dirtyCount ?? -1) - (a.git?.dirtyCount ?? -1);
        if (diff !== 0) return diff;
      }
      return a.name.localeCompare(b.name);
    });
  });

  let activeProject = $derived(
    activeSheetId ? (projects.find((p) => p.id === activeSheetId) ?? null) : null,
  );

  const scopes: { id: ExtendedScope; label: string }[] = [
    { id: "all", label: "Tous" },
    { id: "favorites", label: "Favoris" },
    { id: "git", label: "Dépôts Git" },
    { id: "dirty", label: "Modifiés" },
    { id: "runnable", label: "Lançables" },
  ];

  function requestStop(proj: ProjectEntry) {
    if (preferences?.prefs.confirmStopRunner) {
      pendingStopProject = proj;
      return;
    }
    onStopProject(proj.id);
  }

  function stopEvt(event: Event, fn: () => void) {
    event.stopPropagation();
    fn();
  }
</script>

{#if activeProject}
  <ProjectSheet
    project={activeProject}
    meta={metaById[activeProject.id] ?? {
      summary: "", status: "active", dueDate: null, coverImage: null,
      accentColor: null, todos: [], videos: [], photos: [],
    }}
    isRunning={runningIds.has(activeProject.id)}
    onSave={(next) => onSaveMeta(activeProject.id, next)}
    onBack={() => onSelectSheet(null)}
    {onOpenIde}
    {onOpenFolder}
    {onRunProject}
    {onStopProject}
    {onOpenGit}
    {onOpenExternal}
  />
{:else}
  <section class="view">
    <header class="view-toolbar">
      <div class="view-toolbar-group">
        <h2 class="sr-only">Projets & Git</h2>
        <div class="segmented" role="group" aria-label="Filtres projets">
          {#each scopes as item (item.id)}
            <button type="button" class:active={scope === item.id} onclick={() => (scope = item.id)}>
              {item.label}
            </button>
          {/each}
        </div>
        <span class="count-label tabular">{visibleProjects.length} sur {projects.length}</span>
      </div>

      <div class="view-toolbar-group">
        <div class="search-wrap">
          <AppIcon name="search" size={13} class="search-icon" />
          <input class="search-field" type="search" bind:value={query} placeholder="Rechercher un projet…" />
        </div>

        <select class="field-select" bind:value={sortBy} aria-label="Trier les projets">
          <option value="default">Tri : Par défaut</option>
          <option value="name">Tri : Nom</option>
          <option value="dirty">Tri : Modifications</option>
          <option value="running">Tri : En cours</option>
        </select>

        <div class="segmented" role="group" aria-label="Mode d'affichage">
          <button type="button" class:active={mode === "table"} onclick={() => (modeOverride = "table")}>
            <AppIcon name="list" size={13} />
            <span>Liste</span>
          </button>
          <button type="button" class:active={mode === "cards"} onclick={() => (modeOverride = "cards")}>
            <AppIcon name="grid" size={13} />
            <span>Grille</span>
          </button>
        </div>
      </div>
    </header>

    <div class="view-body" aria-busy={isLoading}>
      {#if mode === "cards"}
        <ProjectGalleryGrid
          projects={visibleProjects}
          {metaById}
          {runningIds}
          {isLoading}
          onOpenSheet={(p) => onSelectSheet(p.id)}
          {onOpenGit}
          {onOpenIde}
        />
      {:else if isLoading && projects.length === 0}
        <table class="data-table" data-skeleton>
          <thead>
            <tr><th>Projet</th><th>Stack</th><th>Git</th><th></th></tr>
          </thead>
          <tbody>
            {#each [0, 1, 2, 3, 4] as idx (idx)}
              <tr>
                <td><div class="skeleton skeleton-line med"></div></td>
                <td><div class="skeleton skeleton-pill"></div></td>
                <td><div class="skeleton skeleton-line short"></div></td>
                <td></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else if visibleProjects.length === 0}
        <EmptyState
          icon="projects"
          title="Aucun projet correspondant"
          description="Ajustez le filtre ou la recherche pour afficher vos projets."
        />
      {:else}
        <table class="data-table">
          <thead>
            <tr>
              <th>Projet</th>
              <th>Stack</th>
              <th>Git</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {#each visibleProjects as project (project.id)}
              {@const isRunning = runningIds.has(project.id)}
              {@const favKey = `proj-${project.id}`}
              {@const isFav = favoriteIds.has(favKey)}
              {@const linkedSite = project.netlifySiteId ? siteById.get(project.netlifySiteId) : undefined}
              <tr class="clickable" onclick={() => onSelectSheet(project.id)}>
                <td>
                  <div class="proj-cell">
                    {#if preferences}
                      <button
                        type="button"
                        class="icon-btn star-btn"
                        class:active={isFav}
                        title={isFav ? "Retirer des favoris" : "Épingler"}
                        aria-label={`Épingler ${project.name}`}
                        onclick={(e) =>
                          stopEvt(e, () =>
                            preferences.toggleFavorite({
                              id: favKey, kind: "project", label: project.name, target: project.id,
                            }))}
                      >
                        <AppIcon name={isFav ? "star-filled" : "star"} size={12} />
                      </button>
                    {/if}
                    <div class="proj-texts">
                      <div class="cell-title">
                        <span>{project.name}</span>
                        {#if isRunning}
                          <span class="status-dot dot-ok" title="Serveur actif"></span>
                        {/if}
                      </div>
                      {#if project.relativePath !== project.name}
                        <div class="cell-sub tabular path-trunc" title={project.path}>{project.relativePath}</div>
                      {/if}
                    </div>
                  </div>
                </td>
                <td class="nowrap">
                  {#if project.stacks[0]}
                    <span class="badge">{project.stacks[0]}</span>
                    {#if project.stacks.length > 1}
                      <span class="extra-stack tabular">+{project.stacks.length - 1}</span>
                    {/if}
                  {:else}
                    <span class="cell-sub">—</span>
                  {/if}
                </td>
                <td>
                  {#if project.git}
                    <div class="git-inline">
                      <span class="branch-line tabular">
                        <AppIcon name="git-branch" size={11} />
                        <span>{project.git.branch}</span>
                        {#if project.git.dirtyCount > 0}
                          <span class="dirty-pill tabular">+{project.git.dirtyCount}</span>
                        {/if}
                      </span>
                      {#if project.git.lastCommitMessage}
                        <span class="commit-msg" title={project.git.lastCommitMessage}>
                          {project.git.lastCommitMessage}
                        </span>
                      {/if}
                      {#if linkedSite?.repoUrl}
                        <button
                          type="button"
                          class="link-text tabular"
                          onclick={(e) => stopEvt(e, () => onOpenExternal(linkedSite.repoUrl!))}
                        >
                          Dépôt
                        </button>
                      {/if}
                    </div>
                  {:else}
                    <span class="cell-sub">—</span>
                  {/if}
                </td>
                <td class="actions-td">
                  <div class="hover-actions">
                    <button type="button" class="btn btn-ghost btn-sm" onclick={(e) => stopEvt(e, () => onOpenGit(project))}>Git</button>
                    <button type="button" class="btn btn-ghost btn-sm" onclick={(e) => stopEvt(e, () => onOpenIde(project.path))}>IDE</button>
                    <button type="button" class="icon-btn" title="Ouvrir le dossier" aria-label="Ouvrir le dossier" onclick={(e) => stopEvt(e, () => onOpenFolder(project.path))}>
                      <AppIcon name="folder" size={13} />
                    </button>
                    {#if isRunning}
                      <button type="button" class="btn btn-danger btn-sm" onclick={(e) => stopEvt(e, () => requestStop(project))}>Stop</button>
                    {:else if project.devCommand}
                      <button type="button" class="btn btn-sm" onclick={(e) => stopEvt(e, () => onRunProject(project))}>Lancer</button>
                    {/if}
                  </div>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </section>
{/if}

<ConfirmDialog
  open={pendingStopProject !== null}
  title="Arrêter le serveur local ?"
  description={pendingStopProject ? `Le processus actif de ${pendingStopProject.name} sera interrompu.` : ""}
  confirmLabel="Arrêter le processus"
  danger
  onCancel={() => (pendingStopProject = null)}
  onConfirm={() => {
    if (pendingStopProject) onStopProject(pendingStopProject.id);
    pendingStopProject = null;
  }}
/>

<style>
  .count-label { font-size: 11.5px; color: var(--text-muted); }
  .proj-cell { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .proj-texts { min-width: 0; }
  .path-trunc { max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .nowrap { white-space: nowrap; }
  .extra-stack { font-size: 11px; color: var(--text-muted); margin-left: 4px; }
  .git-inline { display: flex; align-items: center; gap: 10px; max-width: 340px; min-width: 0; }
  .branch-line { display: inline-flex; align-items: center; gap: 4px; font-size: 12px; color: var(--text-secondary); flex-shrink: 0; }
  .dirty-pill { font-size: 11px; color: var(--accent-text); font-weight: 500; }
  .commit-msg { font-size: 11.5px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .actions-td { white-space: nowrap; width: 1%; }
  .star-btn { width: 22px; height: 22px; opacity: 0.45; }
  .star-btn.active, tr:hover .star-btn { opacity: 1; }
</style>
