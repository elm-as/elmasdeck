<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import type {
    IssuePriority,
    IssueRecord,
    IssueState,
    UpdateIssueInput,
  } from "./generated-types";
  import { filterIssues, ISSUE_PRIORITIES } from "./issue-meta";
  import IssueDetailDrawer from "./IssueDetailDrawer.svelte";
  import IssuesCyclesPanel from "./IssuesCyclesPanel.svelte";
  import IssuesKanbanBoard from "./IssuesKanbanBoard.svelte";
  import IssuesListView from "./IssuesListView.svelte";
  import type { IssuesSession } from "./issues-session.svelte";

  interface Props {
    session: IssuesSession;
    projectNames: readonly string[];
    toasts: ToastController;
    onStartFocus?: (issue: IssueRecord) => void;
    onCreateSpecDoc?: (issue: IssueRecord) => Promise<void>;
    onScheduleInCalendar?: (issue: IssueRecord) => Promise<void>;
  }

  let {
    session,
    projectNames,
    toasts,
    onStartFocus,
    onCreateSpecDoc,
    onScheduleInCalendar,
  }: Props = $props();

  let viewMode = $state<"board" | "list" | "cycles">("board");
  let projectFilter = $state("all");
  let priorityFilter = $state<IssuePriority | "all">("all");
  let cycleFilter = $state("all");
  let searchQuery = $state("");
  let quickTitle = $state("");
  let quickPriority = $state<IssuePriority>("medium");
  let selectedIssue = $state<IssueRecord | null>(null);

  let projectOptions = $derived(
    ["Personnel", ...new Set([...projectNames, ...session.issues.map((i) => i.projectKey)].filter((n) => n && n !== "Personnel"))],
  );

  let filteredIssues = $derived(
    filterIssues(session.issues, {
      projectKey: projectFilter,
      priority: priorityFilter,
      cycleId: cycleFilter,
      search: searchQuery,
    }),
  );

  let activeTargetProject = $derived(projectFilter === "all" ? "Personnel" : projectFilter);

  async function handleQuickCreate(event: Event): Promise<void> {
    event.preventDefault();
    if (!quickTitle.trim()) return;
    const created = await session.create({
      projectKey: activeTargetProject,
      title: quickTitle.trim(),
      description: null,
      state: "todo",
      priority: quickPriority,
      cycleId: cycleFilter === "all" ? null : cycleFilter,
      labels: null,
      dueDate: null,
    });
    if (created) {
      quickTitle = "";
      toasts.push({ tone: "ok", title: `${created.identifier} créée`, description: created.title });
    }
  }

  async function handleInlineBoardCreate(title: string, state: IssueState): Promise<void> {
    const created = await session.create({
      projectKey: activeTargetProject,
      title,
      description: null,
      state,
      priority: quickPriority,
      cycleId: cycleFilter === "all" ? null : cycleFilter,
      labels: null,
      dueDate: null,
    });
    if (created) {
      toasts.push({ tone: "ok", title: `${created.identifier} créée`, description: created.title });
    }
  }

  async function handleDrawerSave(input: UpdateIssueInput): Promise<void> {
    const updated = await session.update(input);
    if (updated) {
      selectedIssue = updated;
      toasts.push({ tone: "ok", title: `${updated.identifier} enregistrée` });
    }
  }

  async function handleDrawerDelete(id: string): Promise<void> {
    const ok = await session.remove(id);
    if (ok) {
      selectedIssue = null;
      toasts.push({ tone: "neutral", title: "Tâche supprimée" });
    }
  }
</script>

<section class="issues-page">
  <header class="issues-head">
    <div>
      <div class="title-line">
        <h1>Tâches & Cycles</h1>
        <Badge tone="neutral" size="sm">{session.openCount} ouvertes</Badge>
      </div>
      <p class="issues-sub">
        Suivi offline-first style Plane persisté dans <span class="mono">workspace.sqlite</span>.
      </p>
    </div>

    <div class="head-controls">
      <div class="ds-segmented" role="tablist" aria-label="Mode d'affichage des tâches">
        <button type="button" class="ds-seg-btn" class:is-active={viewMode === "board"} onclick={() => (viewMode = "board")}>
          Kanban
        </button>
        <button type="button" class="ds-seg-btn" class:is-active={viewMode === "list"} onclick={() => (viewMode = "list")}>
          Liste
        </button>
        <button type="button" class="ds-seg-btn" class:is-active={viewMode === "cycles"} onclick={() => (viewMode = "cycles")}>
          Cycles ({session.cycles.length})
        </button>
      </div>

      <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => void session.refresh()}>
        <AppIcon name="refresh" size={14} />
        <span>Actualiser</span>
      </button>
    </div>
  </header>

  {#if session.error}
    <div class="err-box" role="alert">{session.error}</div>
  {/if}

  <div class="toolbar ds-card-nested">
    <form class="create-bar" onsubmit={(e) => void handleQuickCreate(e)}>
      <input
        type="text"
        class="ds-input create-input"
        placeholder="Nouvelle tâche dans {activeTargetProject}…"
        bind:value={quickTitle}
      />
      <select class="ds-select compact-sel" bind:value={quickPriority} aria-label="Priorité par défaut">
        {#each ISSUE_PRIORITIES as p (p.id)}
          <option value={p.id}>{p.label}</option>
        {/each}
      </select>
      <button type="submit" class="ds-btn ds-btn-primary ds-btn-sm" disabled={session.isMutating || !quickTitle.trim()}>
        <AppIcon name="plus" size={14} />
        <span>Nouvelle issue</span>
      </button>
    </form>

    <div class="filter-bar">
      <select class="ds-select compact-sel" bind:value={projectFilter} aria-label="Filtrer par projet">
        <option value="all">Tous les projets</option>
        {#each projectOptions as opt (opt)}
          <option value={opt}>{opt}</option>
        {/each}
      </select>

      <select class="ds-select compact-sel" bind:value={priorityFilter} aria-label="Filtrer par priorité">
        <option value="all">Toutes priorités</option>
        {#each ISSUE_PRIORITIES as p (p.id)}
          <option value={p.id}>{p.label}</option>
        {/each}
      </select>

      <select class="ds-select compact-sel" bind:value={cycleFilter} aria-label="Filtrer par cycle">
        <option value="all">Tous les cycles</option>
        {#each session.cycles as cyc (cyc.id)}
          <option value={cyc.id}>{cyc.name}</option>
        {/each}
      </select>

      <input type="search" class="ds-input search-sel" placeholder="Filtrer…" bind:value={searchQuery} />
    </div>
  </div>

  {#if viewMode === "board"}
    <IssuesKanbanBoard
      issues={filteredIssues}
      onSelectIssue={(iss) => (selectedIssue = iss)}
      onMoveState={(id, st) => void session.moveState(id, st)}
      onQuickCreate={handleInlineBoardCreate}
    />
  {:else if viewMode === "list"}
    <IssuesListView
      issues={filteredIssues}
      onSelectIssue={(iss) => (selectedIssue = iss)}
      onMoveState={(id, st) => void session.moveState(id, st)}
    />
  {:else}
    <IssuesCyclesPanel
      {session}
      {projectOptions}
      defaultProjectKey={projectFilter}
      onOpenCycleIssues={(cid) => {
        cycleFilter = cid;
        viewMode = "board";
      }}
    />
  {/if}
</section>

<IssueDetailDrawer
  issue={selectedIssue}
  cycles={session.cycles}
  saving={session.isMutating}
  onClose={() => (selectedIssue = null)}
  onSave={handleDrawerSave}
  onDelete={handleDrawerDelete}
  {onStartFocus}
  {onCreateSpecDoc}
  {onScheduleInCalendar}
/>

<style>
  .issues-page { height: 100%; overflow-y: auto; padding: var(--page-margin); display: flex; flex-direction: column; gap: 16px; }
  .issues-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .title-line, .head-controls, .create-bar, .filter-bar { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .title-line h1 { margin: 0; font-size: 20px; font-weight: 600; }
  .issues-sub { margin: 4px 0 0; font-size: 13px; color: var(--muted); }
  .err-box { padding: 10px 14px; border-radius: 8px; background: var(--danger-dim); border: 1px solid var(--danger-border); color: var(--danger-text); font-size: 13px; }
  .toolbar { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; padding: 10px 12px; }
  .create-input { width: 250px; }
  .compact-sel { min-width: 125px; }
  .search-sel { width: 150px; }
</style>
