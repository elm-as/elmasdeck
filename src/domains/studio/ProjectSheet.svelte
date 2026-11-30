<script lang="ts">
  import "./studio-panels.css";
  import type { ProjectEntry } from "../inventory/inventory-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import ProjectCalendarGrid from "./ProjectCalendarGrid.svelte";
  import ProjectKanbanBoard from "./ProjectKanbanBoard.svelte";
  import ProjectMediaSection from "./ProjectMediaSection.svelte";
  import ProjectSheetHero from "./ProjectSheetHero.svelte";
  import ProjectTodosSection from "./ProjectTodosSection.svelte";
  import {
    computeTodoStats,
    getTodayIsoDate,
    parseIsoPlainDate,
    shiftCalendarMonth,
    type PlainYearMonth,
  } from "./studio-calendar";
  import { resolveTodoStage } from "./studio-kanban";
  import type { ProjectMeta, ProjectTodo } from "./studio-types";

  type ProjectTab = "planner" | "board" | "resources";

  interface Props {
    project: ProjectEntry;
    meta: ProjectMeta;
    isRunning: boolean;
    onSave: (next: ProjectMeta) => void;
    onBack: () => void;
    onOpenIde: (path: string) => void;
    onOpenFolder: (path: string) => void;
    onRunProject: (project: ProjectEntry) => void;
    onStopProject: (projectId: string) => void;
    onOpenGit: (project: ProjectEntry) => void;
    onOpenExternal: (url: string) => void;
  }

  let {
    project,
    meta,
    isRunning,
    onSave,
    onBack,
    onOpenIde,
    onOpenFolder,
    onRunProject,
    onStopProject,
    onOpenGit,
    onOpenExternal,
  }: Props = $props();

  const todayIso = getTodayIsoDate();
  const initialParts = parseIsoPlainDate(todayIso) ?? { year: 2026, month: 11, day: 27 };

  let activeTab = $state<ProjectTab>("planner");
  let yearMonth = $state<PlainYearMonth>({ year: initialParts.year, month: initialParts.month });
  let selectedDate = $state<string | null>(null);
  let summaryDraft = $state("");

  $effect(() => {
    summaryDraft = meta.summary;
  });

  let stats = $derived(computeTodoStats(meta.todos, todayIso));
  let inProgressCount = $derived(
    meta.todos.filter((t) => {
      const st = resolveTodoStage(t);
      return st === "in_progress" || st === "review";
    }).length,
  );
  let resourcesCount = $derived(meta.videos.length + meta.photos.length + (meta.summary.trim() ? 1 : 0));

  function patch(partial: Partial<ProjectMeta>) {
    onSave({ ...meta, ...partial });
  }

  function handleToggleTodo(todoId: string) {
    const todos: ProjectTodo[] = meta.todos.map((t) => {
      if (t.id !== todoId) return t;
      const nextDone = !t.done;
      return { ...t, done: nextDone, stage: nextDone ? "done" : "todo" };
    });
    patch({ todos });
  }

  function handleMoveTodoDate(todoId: string, dueDate: string) {
    const todos: ProjectTodo[] = meta.todos.map((t) =>
      t.id === todoId ? { ...t, dueDate } : t,
    );
    patch({ todos });
  }

  function handleFocusDate(isoDate: string) {
    const parsed = parseIsoPlainDate(isoDate);
    if (parsed) yearMonth = { year: parsed.year, month: parsed.month };
    selectedDate = isoDate;
  }

  function handleJumpToday() {
    const parsed = parseIsoPlainDate(todayIso);
    if (parsed) yearMonth = { year: parsed.year, month: parsed.month };
    selectedDate = todayIso;
  }
</script>

<section class="sheet">
  <ProjectSheetHero
    {project}
    status={meta.status}
    coverImage={meta.coverImage}
    {isRunning}
    {onBack}
    onStatusChange={(status) => patch({ status })}
    onCoverChange={(coverImage) => patch({ coverImage })}
    {onOpenIde}
    {onOpenFolder}
    {onRunProject}
    {onStopProject}
    {onOpenGit}
  />

  <div class="underline-tabs" role="tablist" aria-label="Espaces du projet">
    <button
      type="button"
      role="tab"
      class="underline-tab"
      aria-selected={activeTab === "planner"}
      onclick={() => (activeTab = "planner")}
    >
      <AppIcon name="calendar" size={13} />
      <span>Calendrier</span>
      <span class="badge tabular">{stats.openCount}</span>
    </button>

    <button
      type="button"
      role="tab"
      class="underline-tab"
      aria-selected={activeTab === "board"}
      onclick={() => (activeTab = "board")}
    >
      <AppIcon name="kanban" size={13} />
      <span>Tableau</span>
      {#if inProgressCount > 0}
        <span class="badge badge-accent tabular">{inProgressCount}</span>
      {/if}
    </button>

    <button
      type="button"
      role="tab"
      class="underline-tab"
      aria-selected={activeTab === "resources"}
      onclick={() => (activeTab = "resources")}
    >
      <span>Notes & Ressources</span>
      {#if resourcesCount > 0}
        <span class="badge tabular">{resourcesCount}</span>
      {/if}
    </button>
  </div>

  <div class="sheet-scroll">
    {#if activeTab === "planner" || activeTab === "board"}
      <div class="planner-shell">
        <div class="surface-card stats-strip">
          <div class="stat-cell">
            <span class="stat-label">À faire</span>
            <strong class="stat-val tabular">{stats.openCount}</strong>
          </div>
          <div class="stat-cell">
            <span class="stat-label">En cours</span>
            <strong class="stat-val tabular accent-val">{inProgressCount}</strong>
          </div>
          <div class="stat-cell">
            <span class="stat-label">Aujourd'hui</span>
            <strong class="stat-val tabular">{stats.todayCount}</strong>
          </div>
          <div class="stat-cell">
            <span class="stat-label">En retard</span>
            <strong class="stat-val tabular {stats.overdueCount > 0 ? 'err-val' : ''}">{stats.overdueCount}</strong>
          </div>
          <div class="stat-cell">
            <span class="stat-label">Avancement</span>
            <strong class="stat-val tabular">{stats.doneCount}/{stats.totalCount} <small>({stats.completionPercent}%)</small></strong>
          </div>
          {#if meta.summary.trim()}
            <button type="button" class="note-preview" onclick={() => (activeTab = "resources")}>
              <span class="note-tag">Objectif</span>
              <span class="note-text">{meta.summary}</span>
            </button>
          {/if}
        </div>

        {#if activeTab === "planner"}
          <div class="planner-grid">
            <ProjectCalendarGrid
              {yearMonth}
              {todayIso}
              {selectedDate}
              projectDueDate={meta.dueDate}
              todos={meta.todos}
              onShiftMonth={(delta) => (yearMonth = shiftCalendarMonth(yearMonth, delta))}
              onJumpToday={handleJumpToday}
              onSelectDate={(iso) => (selectedDate = iso)}
              onToggleTodo={handleToggleTodo}
              onMoveTodoDate={handleMoveTodoDate}
              onProjectDueChange={(dueDate) => patch({ dueDate })}
            />

            <ProjectTodosSection
              todos={meta.todos}
              {todayIso}
              {selectedDate}
              onClearSelectedDate={() => (selectedDate = null)}
              onFocusDate={handleFocusDate}
              onChange={(todos) => patch({ todos })}
            />
          </div>
        {:else}
          <ProjectKanbanBoard
            todos={meta.todos}
            {todayIso}
            onChange={(todos) => patch({ todos })}
          />
        {/if}
      </div>
    {:else}
      <div class="resources-shell">
        <div class="studio-card notes-card">
          <label class="notes-label" for="project-summary">Notes & objectif d'architecture</label>
          <textarea
            id="project-summary"
            name="summary"
            class="summary-input"
            rows="5"
            bind:value={summaryDraft}
            onblur={() => {
              if (summaryDraft !== meta.summary) patch({ summary: summaryDraft });
            }}
            placeholder="Objectif du projet, décisions techniques, liens utiles…"
          ></textarea>
        </div>

        <ProjectMediaSection
          videos={meta.videos}
          photos={meta.photos}
          onVideosChange={(videos) => patch({ videos })}
          onPhotosChange={(photos) => patch({ photos })}
          {onOpenExternal}
        />
      </div>
    {/if}
  </div>
</section>

<style>
  .sheet { height: 100%; display: flex; flex-direction: column; min-height: 0; background: var(--bg-canvas); }
  .sheet-scroll { flex: 1; min-height: 0; overflow-y: auto; padding: 20px 24px 48px; }
  .planner-shell, .resources-shell { max-width: 1360px; margin: 0 auto; display: flex; flex-direction: column; gap: 16px; }
  .stats-strip { display: flex; align-items: stretch; flex-wrap: wrap; overflow: hidden; }
  .stat-cell { padding: 10px 18px; border-right: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 2px; min-width: 110px; }
  .stat-cell:last-child { border-right: none; }
  .stat-label { font-size: 11px; font-weight: 500; color: var(--text-muted); }
  .stat-val { font-size: 16px; font-weight: 600; color: var(--text-primary); }
  .stat-val small { font-size: 11.5px; font-weight: 400; color: var(--text-muted); }
  .accent-val { color: var(--accent-text); }
  .err-val { color: var(--status-err-text); }
  .note-preview { flex: 1; min-width: 220px; padding: 10px 16px; border: none; background: transparent; display: flex; align-items: center; gap: 9px; text-align: left; cursor: pointer; color: var(--text-secondary); }
  .note-preview:hover { background: var(--bg-surface-hover); color: var(--text-primary); }
  .note-tag { padding: 1px 6px; border-radius: var(--radius-xs); background: var(--accent-dim); color: var(--accent-text); font-size: 10.5px; font-weight: 600; flex-shrink: 0; }
  .note-text { font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .planner-grid { display: grid; grid-template-columns: minmax(0, 1.38fr) minmax(320px, 1fr); gap: 16px; align-items: start; }
  @media (max-width: 1020px) { .planner-grid { grid-template-columns: 1fr; } }
  .notes-card { gap: 8px; padding: 16px 18px; }
  .notes-card:focus-within { border-color: var(--accent); }
  .notes-label { font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .summary-input { width: 100%; padding: 8px 10px; border-radius: var(--radius-sm); border: 1px solid var(--border-subtle); background: var(--bg-input); color: var(--text-primary); font-family: inherit; font-size: 13px; line-height: 1.55; resize: vertical; outline: none; }
  .summary-input:focus { border-color: var(--accent); }
</style>
