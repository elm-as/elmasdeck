<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { addDaysToIsoDate, formatShortDayLabel } from "./studio-calendar";
  import { formatDueDate } from "./studio-service";
  import type { ProjectTodo, TodoPriority } from "./studio-types";

  type TodoListFilter = "open" | "unscheduled" | "done" | "all";

  interface Props {
    todos: readonly ProjectTodo[];
    todayIso: string;
    selectedDate: string | null;
    onClearSelectedDate: () => void;
    onFocusDate: (isoDate: string) => void;
    onChange: (next: ProjectTodo[]) => void;
  }

  let {
    todos,
    todayIso,
    selectedDate,
    onClearSelectedDate,
    onFocusDate,
    onChange,
  }: Props = $props();

  let title = $state("");
  let dueDate = $state("");
  let priority = $state<TodoPriority>("normal");
  let listFilter = $state<TodoListFilter>("open");

  $effect(() => {
    if (selectedDate) dueDate = selectedDate;
  });

  let tomorrowIso = $derived(addDaysToIsoDate(todayIso, 1));
  let nextWeekIso = $derived(addDaysToIsoDate(todayIso, 7));

  let filteredTodos = $derived.by(() => {
    const base = selectedDate
      ? todos.filter((t) => t.dueDate === selectedDate)
      : todos.filter((t) => {
          if (listFilter === "open") return !t.done;
          if (listFilter === "unscheduled") return !t.done && !t.dueDate;
          if (listFilter === "done") return t.done;
          return true;
        });

    return [...base].sort((a, b) => {
      if (a.done !== b.done) return a.done ? 1 : -1;
      const da = a.dueDate ?? "9999-12-31";
      const db = b.dueDate ?? "9999-12-31";
      if (da !== db) return da.localeCompare(db);
      if (a.priority !== b.priority) return a.priority === "high" ? -1 : 1;
      return a.title.localeCompare(b.title);
    });
  });

  function handleAdd(event: Event) {
    event.preventDefault();
    const cleaned = title.trim();
    if (!cleaned) return;
    const item: ProjectTodo = {
      id: crypto.randomUUID(),
      title: cleaned,
      done: false,
      dueDate: dueDate || null,
      priority,
      stage: "todo",
    };
    onChange([item, ...todos]);
    title = "";
    if (!selectedDate) dueDate = "";
    priority = "normal";
  }

  function handleToggle(id: string) {
    onChange(
      todos.map((t) => {
        if (t.id !== id) return t;
        const nextDone = !t.done;
        return { ...t, done: nextDone, stage: nextDone ? "done" : "todo" };
      }),
    );
  }

  function handleAssignDate(id: string, targetIso: string) {
    onChange(todos.map((t) => (t.id === id ? { ...t, dueDate: targetIso } : t)));
    onFocusDate(targetIso);
  }

  function handleRemove(id: string) {
    onChange(todos.filter((t) => t.id !== id));
  }
</script>

<section class="surface-card agenda-card" aria-labelledby="agenda-heading">
  <header class="agenda-head">
    <h3 id="agenda-heading">Agenda & Tâches</h3>
    {#if selectedDate}
      <div class="selected-day-pill">
        <span class="tabular">{formatShortDayLabel(selectedDate)}</span>
        <button type="button" class="clear-day" onclick={onClearSelectedDate}>Tout voir</button>
      </div>
    {/if}
  </header>

  <form class="composer" aria-labelledby="agenda-heading" onsubmit={handleAdd}>
    <div class="field-stack">
      <label class="sr-only" for="new-todo-title">Titre de la nouvelle tâche</label>
      <div class="composer-main">
        <input
          id="new-todo-title"
          name="title"
          class="studio-field task-input"
          bind:value={title}
          placeholder={selectedDate ? `Nouvelle tâche le ${formatShortDayLabel(selectedDate)}…` : "Ajouter une tâche…"}
        />
        <button type="submit" class="btn btn-accent" disabled={!title.trim()}>Ajouter</button>
      </div>
    </div>

    <div class="composer-presets">
      <div class="preset-chips" role="group" aria-label="Raccourcis d'échéance">
        <button type="button" class="chip" class:active={dueDate === todayIso} onclick={() => (dueDate = todayIso)}>
          Aujourd'hui
        </button>
        <button type="button" class="chip" class:active={dueDate === tomorrowIso} onclick={() => (dueDate = tomorrowIso)}>
          Demain
        </button>
        <button type="button" class="chip" class:active={dueDate === nextWeekIso} onclick={() => (dueDate = nextWeekIso)}>
          +7 j
        </button>
        <button type="button" class="chip" class:active={dueDate === ""} onclick={() => (dueDate = "")}>
          Sans date
        </button>
      </div>

      <div class="composer-right">
        <label class="sr-only" for="new-todo-date">Date d'échéance</label>
        <input id="new-todo-date" name="dueDate" class="studio-field date-input tabular" type="date" bind:value={dueDate} />
        <button
          type="button"
          class="prio-btn"
          class:high={priority === "high"}
          aria-pressed={priority === "high"}
          onclick={() => (priority = priority === "high" ? "normal" : "high")}
        >
          <span class="status-dot {priority === 'high' ? 'dot-err' : 'dot-idle'}"></span>
          <span>{priority === "high" ? "Haute" : "Normale"}</span>
        </button>
      </div>
    </div>
  </form>

  {#if !selectedDate}
    <div class="filter-bar">
      <div class="segmented" role="group" aria-label="Filtrer la liste des tâches">
        <button type="button" class:active={listFilter === "open"} onclick={() => (listFilter = "open")}>À faire</button>
        <button type="button" class:active={listFilter === "unscheduled"} onclick={() => (listFilter = "unscheduled")}>Sans date</button>
        <button type="button" class:active={listFilter === "done"} onclick={() => (listFilter = "done")}>Terminées</button>
        <button type="button" class:active={listFilter === "all"} onclick={() => (listFilter = "all")}>Toutes</button>
      </div>
    </div>
  {/if}

  {#if filteredTodos.length === 0}
    <div class="empty-agenda">
      <p class="empty-title">
        {selectedDate ? `Aucune tâche prévue le ${formatShortDayLabel(selectedDate)}` : "Aucune tâche dans cette vue"}
      </p>
      <p class="empty-sub">
        {selectedDate
          ? "Saisis un intitulé ci-dessus pour planifier directement sur ce jour."
          : "Clique sur une case du calendrier ou ajoute une action ci-dessus."}
      </p>
    </div>
  {:else}
    <ul class="todo-list">
      {#each filteredTodos as todo (todo.id)}
        {@const due = formatDueDate(todo.dueDate)}
        <li class="todo-row" class:done={todo.done}>
          <div class="todo-left">
            <input
              id={`todo-chk-${todo.id}`}
              type="checkbox"
              checked={todo.done}
              onchange={() => handleToggle(todo.id)}
            />
            <label for={`todo-chk-${todo.id}`} class="todo-label">{todo.title}</label>
          </div>

          <div class="todo-meta">
            {#if todo.priority === "high" && !todo.done}
              <span class="badge badge-err"><span class="status-dot dot-err"></span>Haute</span>
            {/if}

            {#if todo.dueDate && due.label}
              <button
                type="button"
                class="date-badge tabular {due.overdue && !todo.done ? 'overdue' : due.soon && !todo.done ? 'soon' : ''}"
                title="Voir sur le calendrier"
                onclick={() => onFocusDate(todo.dueDate!)}
              >
                {due.label}
              </button>
            {:else if !todo.done}
              <button
                type="button"
                class="plan-btn"
                title="Planifier sur le jour sélectionné ou aujourd'hui"
                onclick={() => handleAssignDate(todo.id, selectedDate ?? todayIso)}
              >
                Planifier
              </button>
            {/if}

            <button type="button" class="icon-btn del-btn" title="Supprimer" aria-label="Supprimer la tâche" onclick={() => handleRemove(todo.id)}>
              <AppIcon name="close" size={13} />
            </button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .agenda-card { display: flex; flex-direction: column; overflow: hidden; }
  .agenda-head { padding: 12px 16px; border-bottom: 1px solid var(--border-subtle); display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .agenda-head h3 { margin: 0; font-size: 14px; font-weight: 600; color: var(--text-primary); }
  .selected-day-pill { display: inline-flex; align-items: center; gap: 8px; padding: 2px 8px; border-radius: var(--radius-xs); background: var(--accent-dim); border: 1px solid var(--accent-border); color: var(--accent-text); font-size: 11.5px; font-weight: 600; }
  .clear-day { border: none; background: none; padding: 0; color: var(--text-secondary); font-size: 11px; cursor: pointer; text-decoration: underline; }
  .composer { padding: 12px 16px; background: var(--bg-subtle); border-bottom: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 9px; }
  .field-stack { display: flex; flex-direction: column; }
  .composer-main { display: flex; gap: 8px; }
  .task-input { flex: 1; height: 32px; background: var(--bg-surface); border-color: var(--border-subtle); }
  .composer-presets { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap; }
  .preset-chips { display: inline-flex; gap: 4px; flex-wrap: wrap; }
  .chip { height: 23px; padding: 0 8px; border-radius: var(--radius-xs); border: 1px solid var(--border-subtle); background: var(--bg-surface); color: var(--text-secondary); font-size: 11px; font-weight: 500; cursor: pointer; }
  .chip:hover { color: var(--text-primary); border-color: var(--border-strong); }
  .chip.active { background: var(--accent-dim); border-color: var(--accent); color: var(--accent-text); }
  .composer-right { display: inline-flex; align-items: center; gap: 6px; }
  .date-input { height: 24px; padding: 0 7px; font-size: 11px; background: var(--bg-surface); border-color: var(--border-subtle); }
  .prio-btn { height: 24px; padding: 0 8px; border-radius: var(--radius-xs); border: 1px solid var(--border-subtle); background: var(--bg-surface); color: var(--text-secondary); font-size: 11px; font-weight: 500; display: inline-flex; align-items: center; gap: 5px; cursor: pointer; }
  .prio-btn.high { background: var(--status-err-dim); border-color: var(--status-err-border); color: var(--status-err-text); }
  .filter-bar { padding: 10px 16px 6px; }
  .empty-agenda { padding: 28px 18px; text-align: center; }
  .empty-title { margin: 0 0 4px; font-size: 12.5px; font-weight: 500; color: var(--text-secondary); }
  .empty-sub { margin: 0; font-size: 11.5px; color: var(--text-muted); }
  .todo-list { list-style: none; margin: 0; padding: 6px 12px 14px; display: flex; flex-direction: column; gap: 4px; max-height: 440px; overflow-y: auto; }
  .todo-row { padding: 8px 10px; border-radius: var(--radius-sm); border: 1px solid var(--border-hairline); background: var(--bg-surface); display: flex; align-items: center; justify-content: space-between; gap: 10px; transition: border-color var(--transition-fast); }
  .todo-row:hover { border-color: var(--border-strong); }
  .todo-row.done { opacity: 0.55; }
  .todo-row.done .todo-label { text-decoration: line-through; color: var(--text-muted); }
  .todo-left { display: flex; align-items: center; gap: 9px; min-width: 0; flex: 1; }
  .todo-left input { accent-color: var(--accent); width: 15px; height: 15px; flex-shrink: 0; cursor: pointer; }
  .todo-label { font-size: 12.5px; color: var(--text-primary); cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .todo-meta { display: flex; align-items: center; gap: 5px; flex-shrink: 0; }
  .date-badge { height: 20px; padding: 0 7px; border-radius: var(--radius-xs); border: 1px solid var(--border-hairline); background: var(--bg-badge-neutral); color: var(--text-secondary); font-size: 11px; cursor: pointer; }
  .date-badge:hover { border-color: var(--accent); color: var(--accent-text); }
  .date-badge.overdue { background: var(--status-err-dim); border-color: var(--status-err-border); color: var(--status-err-text); }
  .date-badge.soon { background: var(--accent-dim); border-color: var(--accent-border); color: var(--accent-text); }
  .plan-btn { height: 20px; padding: 0 7px; border-radius: var(--radius-xs); border: 1px dashed var(--border-strong); background: transparent; color: var(--text-muted); font-size: 10.5px; cursor: pointer; }
  .plan-btn:hover { border-color: var(--accent); color: var(--accent-text); }
  .del-btn { opacity: 0; width: 22px; height: 22px; }
  .todo-row:hover .del-btn, .del-btn:focus-visible { opacity: 1; }
</style>
