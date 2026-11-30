<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import {
    buildCalendarMonthGrid,
    formatMonthYearLabel,
    WEEKDAY_LABELS,
    type PlainYearMonth,
  } from "./studio-calendar";
  import type { ProjectTodo } from "./studio-types";

  interface Props {
    yearMonth: PlainYearMonth;
    todayIso: string;
    selectedDate: string | null;
    projectDueDate: string | null;
    todos: readonly ProjectTodo[];
    onShiftMonth: (delta: number) => void;
    onJumpToday: () => void;
    onSelectDate: (isoDate: string | null) => void;
    onToggleTodo: (todoId: string) => void;
    onMoveTodoDate?: (todoId: string, targetIso: string) => void;
    onProjectDueChange: (isoDate: string | null) => void;
  }

  let {
    yearMonth,
    todayIso,
    selectedDate,
    projectDueDate,
    todos,
    onShiftMonth,
    onJumpToday,
    onSelectDate,
    onToggleTodo,
    onMoveTodoDate,
    onProjectDueChange,
  }: Props = $props();

  let dropTargetIso = $state<string | null>(null);

  let cells = $derived(
    buildCalendarMonthGrid({
      yearMonth,
      todayIso,
      projectDueDate,
      todos,
    }),
  );

  let monthTasksCount = $derived(
    cells.reduce((sum, c) => (c.inCurrentMonth ? sum + c.todos.filter((t) => !t.done).length : sum), 0),
  );

  function handleCellClick(isoDate: string) {
    onSelectDate(selectedDate === isoDate ? null : isoDate);
  }

  function stopAndToggle(event: Event, todoId: string) {
    event.stopPropagation();
    onToggleTodo(todoId);
  }
</script>

<section class="surface-card calendar-card" aria-label="Calendrier des tâches">
  <header class="cal-head">
    <div class="cal-title-group">
      <AppIcon name="calendar" size={15} />
      <h2>{formatMonthYearLabel(yearMonth)}</h2>
      {#if monthTasksCount > 0}
        <span class="badge badge-accent tabular">{monthTasksCount} à faire</span>
      {/if}
    </div>

    <div class="cal-controls">
      <div class="milestone-field">
        <label for="project-milestone-date">Jalon projet</label>
        <input
          id="project-milestone-date"
          type="date"
          class="studio-field milestone-input tabular"
          value={projectDueDate ?? ""}
          onchange={(e) => onProjectDueChange((e.currentTarget as HTMLInputElement).value || null)}
        />
      </div>

      <div class="month-nav">
        <button
          type="button"
          class="icon-btn"
          title="Mois précédent"
          aria-label="Mois précédent"
          onclick={() => onShiftMonth(-1)}
        >
          <AppIcon name="chevron-left" size={14} />
        </button>
        <button type="button" class="btn btn-sm" onclick={onJumpToday}>
          Aujourd'hui
        </button>
        <button
          type="button"
          class="icon-btn"
          title="Mois suivant"
          aria-label="Mois suivant"
          onclick={() => onShiftMonth(1)}
        >
          <AppIcon name="chevron-right" size={14} />
        </button>
      </div>
    </div>
  </header>

  <div class="weekday-row" role="row">
    {#each WEEKDAY_LABELS as dayLabel (dayLabel)}
      <div class="weekday-cell" role="columnheader">{dayLabel}</div>
    {/each}
  </div>

  <div class="month-grid">
    {#each cells as cell (cell.isoDate)}
      {@const isSelected = selectedDate === cell.isoDate}
      {@const visibleTodos = cell.todos.slice(0, 2)}
      {@const overflowCount = cell.todos.length - visibleTodos.length}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="day-cell"
        class:outside={!cell.inCurrentMonth}
        class:weekend={cell.isWeekend && cell.inCurrentMonth}
        class:selected={isSelected}
        class:drop-target={dropTargetIso === cell.isoDate}
        onclick={() => handleCellClick(cell.isoDate)}
        ondragover={(e) => {
          e.preventDefault();
          dropTargetIso = cell.isoDate;
        }}
        ondragleave={() => {
          if (dropTargetIso === cell.isoDate) dropTargetIso = null;
        }}
        ondrop={(e) => {
          e.preventDefault();
          const todoId = e.dataTransfer?.getData("text/plain");
          dropTargetIso = null;
          if (todoId) onMoveTodoDate?.(todoId, cell.isoDate);
        }}
      >
        <div class="day-top">
          <span class="day-num tabular" class:today-pill={cell.isToday}>
            {cell.dayNumber}
          </span>
          {#if cell.isProjectMilestone}
            <span class="milestone-tag" title="Date jalon du projet">Jalon</span>
          {:else}
            <span class="quick-add-hint" aria-hidden="true">+</span>
          {/if}
        </div>

        <div class="day-events">
          {#each visibleTodos as todo (todo.id)}
            <button
              type="button"
              class="event-chip"
              class:done={todo.done}
              class:high={todo.priority === "high" && !todo.done}
              draggable="true"
              title={`${todo.title} (glisser vers un autre jour ou cliquer pour cocher)`}
              ondragstart={(e) => e.dataTransfer?.setData("text/plain", todo.id)}
              onclick={(e) => stopAndToggle(e, todo.id)}
            >
              <span class="chip-dot"></span>
              <span class="chip-text">{todo.title}</span>
            </button>
          {/each}

          {#if overflowCount > 0}
            <span class="more-count tabular">+{overflowCount} autre{overflowCount > 1 ? "s" : ""}</span>
          {/if}
        </div>
      </div>
    {/each}
  </div>
</section>

<style>
  .calendar-card { overflow: hidden; display: flex; flex-direction: column; }
  .cal-head { padding: 12px 16px; border-bottom: 1px solid var(--border-subtle); display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .cal-title-group { display: inline-flex; align-items: center; gap: 8px; color: var(--accent-text); }
  .cal-title-group h2 { margin: 0; font-size: 15px; font-weight: 600; letter-spacing: -0.015em; color: var(--text-primary); }
  .cal-controls { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
  .milestone-field { display: inline-flex; align-items: center; gap: 7px; font-size: 11.5px; color: var(--text-secondary); }
  .milestone-field label { font-weight: 500; }
  .milestone-input { height: 26px; padding: 0 8px; font-size: 11.5px; }
  .month-nav { display: inline-flex; align-items: center; gap: 3px; }
  .weekday-row { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); background: var(--bg-subtle); border-bottom: 1px solid var(--border-subtle); }
  .weekday-cell { padding: 7px 10px; font-size: 11px; font-weight: 600; color: var(--text-muted); text-align: left; }
  .month-grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); }
  .day-cell { min-height: 86px; padding: 6px 7px; border-right: 1px solid var(--border-hairline); border-bottom: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 5px; cursor: pointer; background: var(--bg-surface); transition: background-color var(--transition-fast), box-shadow var(--transition-fast); }
  .day-cell:nth-child(7n) { border-right: none; }
  .day-cell:hover { background: var(--bg-surface-hover); }
  .day-cell.weekend { background: var(--bg-subtle); }
  .day-cell.outside { opacity: 0.42; background: var(--bg-canvas); }
  .day-cell.selected { background: var(--accent-glow); box-shadow: inset 0 0 0 1.5px var(--accent); }
  .day-cell.drop-target { background: var(--accent-dim); box-shadow: inset 0 0 0 1.5px var(--accent); }
  .day-top { display: flex; align-items: center; justify-content: space-between; gap: 4px; }
  .day-num { width: 22px; height: 22px; border-radius: 50%; display: inline-flex; align-items: center; justify-content: center; font-size: 11.5px; font-weight: 500; color: var(--text-secondary); }
  .day-num.today-pill { background: var(--accent); color: var(--text-on-accent); font-weight: 700; }
  .milestone-tag { padding: 0 5px; height: 16px; border-radius: var(--radius-xs); background: var(--accent-dim); border: 1px solid var(--accent-border); color: var(--accent-text); font-size: 9.5px; font-weight: 600; display: inline-flex; align-items: center; }
  .quick-add-hint { font-size: 12px; color: var(--text-muted); opacity: 0; padding-right: 2px; transition: opacity var(--transition-fast); }
  .day-cell:hover .quick-add-hint { opacity: 0.7; }
  .day-events { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
  .event-chip { width: 100%; padding: 2px 6px; border-radius: var(--radius-xs); border: 1px solid var(--accent-border); background: var(--accent-dim); color: var(--text-primary); font-size: 10.5px; text-align: left; display: flex; align-items: center; gap: 5px; cursor: pointer; min-width: 0; }
  .event-chip:hover { border-color: var(--accent); }
  .event-chip.high { background: var(--status-err-dim); border-color: var(--status-err-border); }
  .event-chip.done { background: var(--bg-badge-neutral); border-color: var(--border-hairline); color: var(--text-muted); opacity: 0.65; }
  .event-chip.done .chip-text { text-decoration: line-through; }
  .chip-dot { width: 5px; height: 5px; border-radius: 50%; background: var(--accent); flex-shrink: 0; }
  .event-chip.high .chip-dot { background: var(--status-err); }
  .event-chip.done .chip-dot { background: var(--text-muted); }
  .chip-text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; }
  .more-count { font-size: 10px; color: var(--accent-text); padding-left: 4px; font-weight: 500; }
</style>
