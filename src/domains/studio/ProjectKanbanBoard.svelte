<script lang="ts">
  import { onDestroy } from "svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import ProjectKanbanCard from "./ProjectKanbanCard.svelte";
  import {
    groupTodosByStage,
    KANBAN_COLUMNS,
    moveKanbanTodo,
    reorderWithinStage,
    stepTodoStage,
  } from "./studio-kanban";
  import type { ProjectTodo, TodoPriority, TodoStage } from "./studio-types";

  interface Props {
    todos: readonly ProjectTodo[];
    todayIso: string;
    onChange: (next: ProjectTodo[]) => void;
  }

  let { todos, todayIso, onChange }: Props = $props();

  let grouped = $derived(groupTodosByStage(todos));
  let composerStage = $state<TodoStage | null>(null);
  let draftTitle = $state("");
  let draftDue = $state("");
  let liveAnnouncement = $state("");

  interface ActiveDrag {
    pointerId: number;
    todoId: string;
    startX: number;
    startY: number;
    dx: number;
    dy: number;
    hoverStage: TodoStage;
    hoverIndex: number;
  }

  let drag = $state<ActiveDrag | null>(null);

  function setGrabbingCursor(active: boolean) {
    if (typeof document === "undefined") return;
    document.documentElement.classList.toggle("kanban-grabbing", active);
  }

  onDestroy(() => setGrabbingCursor(false));

  function announce(msg: string) {
    liveAnnouncement = "";
    setTimeout(() => (liveAnnouncement = msg), 60);
  }

  function startPointerDrag(event: PointerEvent, todo: ProjectTodo, stage: TodoStage, idx: number) {
    if (event.button !== 0 || drag !== null) return;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    setGrabbingCursor(true);
    drag = {
      pointerId: event.pointerId,
      todoId: todo.id,
      startX: event.clientX,
      startY: event.clientY,
      dx: 0,
      dy: 0,
      hoverStage: stage,
      hoverIndex: idx,
    };
  }

  function handlePointerMove(event: PointerEvent) {
    if (!drag || event.pointerId !== drag.pointerId) return;
    const dx = event.clientX - drag.startX;
    const dy = event.clientY - drag.startY;

    const colEl = document
      .elementFromPoint(event.clientX, event.clientY)
      ?.closest<HTMLElement>("[data-kanban-col]");
    let hoverStage = drag.hoverStage;
    let hoverIndex = drag.hoverIndex;

    if (colEl?.dataset.kanbanCol) {
      hoverStage = colEl.dataset.kanbanCol as TodoStage;
      const cards = Array.from(colEl.querySelectorAll<HTMLElement>("[data-kanban-card]")).filter(
        (el) => el.dataset.kanbanCard !== drag?.todoId,
      );
      let slot = cards.length;
      for (let i = 0; i < cards.length; i++) {
        const rect = cards[i].getBoundingClientRect();
        if (event.clientY < rect.top + rect.height / 2) {
          slot = i;
          break;
        }
      }
      hoverIndex = slot;
    }

    drag = { ...drag, dx, dy, hoverStage, hoverIndex };
  }

  function commitPointerDrag(event: PointerEvent) {
    if (!drag || event.pointerId !== drag.pointerId) return;
    const finished = drag;
    drag = null;
    setGrabbingCursor(false);
    if (Math.abs(finished.dx) <= 4 && Math.abs(finished.dy) <= 4) return;

    const card = todos.find((t) => t.id === finished.todoId);
    onChange(
      moveKanbanTodo({
        todos,
        todoId: finished.todoId,
        targetStage: finished.hoverStage,
        targetIndex: finished.hoverIndex,
      }),
    );
    const colLabel = KANBAN_COLUMNS.find((c) => c.id === finished.hoverStage)?.label ?? finished.hoverStage;
    if (card) announce(`${card.title} déplacé vers ${colLabel}`);
  }

  function cancelDrag() {
    if (!drag) return;
    drag = null;
    setGrabbingCursor(false);
    announce("Déplacement annulé");
  }

  function handleHandleKeydown(event: KeyboardEvent, todo: ProjectTodo) {
    if (event.key === "Escape" && drag) {
      event.preventDefault();
      cancelDrag();
      return;
    }
    if (!event.altKey) return;
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      onChange(stepTodoStage(todos, todo.id, event.key === "ArrowLeft" ? -1 : 1));
      announce(`${todo.title} déplacé`);
    } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      event.preventDefault();
      onChange(reorderWithinStage(todos, todo.id, event.key === "ArrowUp" ? -1 : 1));
      announce(`${todo.title} réordonné`);
    }
  }

  function openComposer(stage: TodoStage) {
    composerStage = composerStage === stage ? null : stage;
    draftTitle = "";
    draftDue = stage === "in_progress" ? todayIso : "";
  }

  function handleAddCard(event: Event, stage: TodoStage) {
    event.preventDefault();
    const cleaned = draftTitle.trim();
    if (!cleaned) return;
    const item: ProjectTodo = {
      id: crypto.randomUUID(),
      title: cleaned,
      done: stage === "done",
      dueDate: draftDue || null,
      priority: "normal",
      stage,
    };
    onChange([item, ...todos]);
    draftTitle = "";
    composerStage = null;
  }

  function togglePriority(todo: ProjectTodo) {
    const nextPrio: TodoPriority = todo.priority === "high" ? "normal" : "high";
    onChange(todos.map((t) => (t.id === todo.id ? { ...t, priority: nextPrio } : t)));
  }
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape" && drag) { e.preventDefault(); cancelDrag(); } }} />

<div class="sr-only" aria-live="polite">{liveAnnouncement}</div>

<section class="kanban-board" aria-label="Tableau Kanban des tâches">
  {#each KANBAN_COLUMNS as col, colIdx (col.id)}
    {@const items = grouped[col.id]}
    {@const isDropColumn = drag !== null && drag.hoverStage === col.id}
    <div class="kanban-col surface-card" class:drop-col={isDropColumn} data-kanban-col={col.id}>
      <header class="col-head">
        <div class="col-title">
          <span class="status-dot {col.dotClass}"></span>
          <h3>{col.label}</h3>
          <span class="badge tabular">{items.length}</span>
        </div>
        <button
          type="button"
          class="icon-btn"
          title={`Ajouter dans ${col.label}`}
          aria-label={`Ajouter une tâche dans ${col.label}`}
          onclick={() => openComposer(col.id)}
        >
          <AppIcon name="plus" size={13} />
        </button>
      </header>

      {#if composerStage === col.id}
        <form class="col-composer" onsubmit={(e) => handleAddCard(e, col.id)}>
          <label class="sr-only" for={`kb-input-${col.id}`}>Nouvelle tâche ({col.label})</label>
          <input id={`kb-input-${col.id}`} class="studio-field kb-input" bind:value={draftTitle} placeholder="Titre de la carte…" />
          <div class="kb-comp-foot">
            <input class="studio-field kb-date tabular" type="date" aria-label="Échéance" bind:value={draftDue} />
            <div class="kb-comp-btns">
              <button type="button" class="btn btn-ghost btn-sm" onclick={() => (composerStage = null)}>Annuler</button>
              <button type="submit" class="btn btn-accent btn-sm" disabled={!draftTitle.trim()}>Ajouter</button>
            </div>
          </div>
        </form>
      {/if}

      <div class="col-list" role="list">
        {#each items as todo, idx (todo.id)}
          {@const isLifted = drag?.todoId === todo.id}
          {#if isDropColumn && drag?.hoverIndex === idx && drag?.todoId !== todo.id}
            <div class="drop-indicator" aria-hidden="true"></div>
          {/if}

          <ProjectKanbanCard
            {todo}
            {colIdx}
            {isLifted}
            translateStyle={isLifted && drag ? `translate: ${drag.dx}px ${drag.dy}px;` : undefined}
            onPointerDownHandle={(e) => startPointerDrag(e, todo, col.id, idx)}
            onPointerMoveHandle={handlePointerMove}
            onPointerUpHandle={commitPointerDrag}
            onPointerCancelHandle={cancelDrag}
            onHandleKeydown={(e) => handleHandleKeydown(e, todo)}
            onTogglePriority={() => togglePriority(todo)}
            onStepStage={(dir) => onChange(stepTodoStage(todos, todo.id, dir))}
            onRemove={() => onChange(todos.filter((t) => t.id !== todo.id))}
          />
        {/each}

        {#if isDropColumn && drag && drag.hoverIndex >= items.filter((t) => t.id !== drag?.todoId).length}
          <div class="drop-indicator" aria-hidden="true"></div>
        {/if}

        {#if items.length === 0 && !isDropColumn}
          <div class="col-empty">Glisse une carte ici</div>
        {/if}
      </div>
    </div>
  {/each}
</section>

<style>
  :global(html.kanban-grabbing), :global(html.kanban-grabbing *) { cursor: grabbing !important; }
  .kanban-board { display: grid; grid-template-columns: repeat(4, minmax(235px, 1fr)); gap: 14px; align-items: start; overflow-x: auto; padding-bottom: 8px; }
  .kanban-col { background: var(--bg-surface); display: flex; flex-direction: column; min-height: 360px; overflow: visible; transition: border-color var(--transition-fast), background-color var(--transition-fast); }
  .kanban-col.drop-col { border-color: var(--accent); background: var(--accent-glow); }
  .col-head { padding: 11px 12px; border-bottom: 1px solid var(--border-hairline); display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .col-title { display: inline-flex; align-items: center; gap: 7px; }
  .col-title h3 { margin: 0; font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .col-composer { padding: 10px 12px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-subtle); display: flex; flex-direction: column; gap: 7px; }
  .kb-input { width: 100%; height: 28px; font-size: 12px; background: var(--bg-surface); }
  .kb-comp-foot { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .kb-date { height: 24px; padding: 0 6px; font-size: 11px; background: var(--bg-surface); }
  .kb-comp-btns { display: flex; gap: 4px; }
  .col-list { padding: 10px; display: flex; flex-direction: column; gap: 8px; flex: 1; }
  .drop-indicator { height: 2px; border-radius: 2px; background: var(--accent); margin: 1px 2px; pointer-events: none; }
  .col-empty { margin: auto 0; padding: 24px 8px; text-align: center; font-size: 11.5px; color: var(--text-muted); border: 1px dashed var(--border-hairline); border-radius: var(--radius-sm); }
</style>
