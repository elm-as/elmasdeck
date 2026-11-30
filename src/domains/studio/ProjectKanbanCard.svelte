<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { KANBAN_COLUMNS } from "./studio-kanban";
  import { formatDueDate } from "./studio-service";
  import type { ProjectTodo } from "./studio-types";

  interface Props {
    todo: ProjectTodo;
    colIdx: number;
    isLifted: boolean;
    translateStyle?: string;
    onPointerDownHandle: (event: PointerEvent) => void;
    onPointerMoveHandle: (event: PointerEvent) => void;
    onPointerUpHandle: (event: PointerEvent) => void;
    onPointerCancelHandle: () => void;
    onHandleKeydown: (event: KeyboardEvent) => void;
    onTogglePriority: () => void;
    onStepStage: (direction: -1 | 1) => void;
    onRemove: () => void;
  }

  let {
    todo,
    colIdx,
    isLifted,
    translateStyle,
    onPointerDownHandle,
    onPointerMoveHandle,
    onPointerUpHandle,
    onPointerCancelHandle,
    onHandleKeydown,
    onTogglePriority,
    onStepStage,
    onRemove,
  }: Props = $props();

  let due = $derived(formatDueDate(todo.dueDate));
</script>

<article
  class="kanban-card"
  class:lifted={isLifted}
  class:done-card={todo.done}
  data-kanban-card={todo.id}
  role="listitem"
  style={translateStyle}
>
  <div class="card-top">
    <button
      type="button"
      class="drag-handle"
      title="Glisser pour déplacer (ou Alt + Flèches)"
      aria-label={`Déplacer ${todo.title}`}
      onpointerdown={onPointerDownHandle}
      onpointermove={onPointerMoveHandle}
      onpointerup={onPointerUpHandle}
      onpointercancel={onPointerCancelHandle}
      onkeydown={onHandleKeydown}
    >
      <AppIcon name="grip" size={13} />
    </button>

    <span class="card-title">{todo.title}</span>

    <button
      type="button"
      class="icon-btn card-del"
      title="Supprimer"
      aria-label={`Supprimer ${todo.title}`}
      onclick={onRemove}
    >
      <AppIcon name="close" size={12} />
    </button>
  </div>

  <div class="card-bottom">
    <div class="card-badges">
      <button
        type="button"
        class="prio-tag"
        class:high={todo.priority === "high"}
        title="Basculer la priorité"
        onclick={onTogglePriority}
      >
        {todo.priority === "high" ? "Haute" : "Normale"}
      </button>
      {#if due.label}
        <span class="due-tag tabular {due.overdue && !todo.done ? 'overdue' : due.soon && !todo.done ? 'soon' : ''}">
          {due.label}
        </span>
      {/if}
    </div>

    <div class="card-tools">
      {#if colIdx > 0}
        <button
          type="button"
          class="icon-btn step-btn"
          title={`Reculer vers ${KANBAN_COLUMNS[colIdx - 1].label}`}
          aria-label={`Déplacer vers ${KANBAN_COLUMNS[colIdx - 1].label}`}
          onclick={() => onStepStage(-1)}
        >
          <AppIcon name="chevron-left" size={12} />
        </button>
      {/if}
      {#if colIdx < KANBAN_COLUMNS.length - 1}
        <button
          type="button"
          class="icon-btn step-btn"
          title={`Avancer vers ${KANBAN_COLUMNS[colIdx + 1].label}`}
          aria-label={`Déplacer vers ${KANBAN_COLUMNS[colIdx + 1].label}`}
          onclick={() => onStepStage(1)}
        >
          <AppIcon name="chevron-right" size={12} />
        </button>
      {/if}
    </div>
  </div>
</article>

<style>
  .kanban-card { position: relative; padding: 10px; border-radius: var(--radius-sm); background: var(--bg-elevated); border: 1px solid var(--border-subtle); display: flex; flex-direction: column; gap: 9px; transition: border-color var(--transition-fast), box-shadow var(--transition-fast); }
  .kanban-card:hover { border-color: var(--border-strong); }
  .kanban-card:has(.drag-handle:focus-visible) { outline: 2px solid var(--accent); outline-offset: 1px; }
  .kanban-card.lifted { z-index: 35; scale: 1.02; box-shadow: var(--shadow-floating); border-color: var(--accent); pointer-events: none; }
  .kanban-card.lifted .drag-handle { pointer-events: auto; }
  .kanban-card.done-card .card-title { text-decoration: line-through; color: var(--text-muted); }
  .card-top { display: flex; align-items: flex-start; gap: 6px; }
  .drag-handle { width: 20px; height: 20px; padding: 0; border: none; border-radius: var(--radius-xs); background: transparent; color: var(--text-muted); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; cursor: grab; touch-action: none; -webkit-user-select: none; user-select: none; }
  .drag-handle:is(:hover, :focus-visible) { background: var(--bg-hover); color: var(--text-primary); outline: none; }
  .card-title { flex: 1; font-size: 12.5px; font-weight: 500; color: var(--text-primary); line-height: 1.35; word-break: break-word; }
  .card-bottom { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .card-badges { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
  .prio-tag { height: 19px; padding: 0 6px; border-radius: var(--radius-xs); border: 1px solid var(--border-hairline); background: var(--bg-badge-neutral); color: var(--text-muted); font-size: 10.5px; font-weight: 500; cursor: pointer; }
  .prio-tag.high { background: var(--status-err-dim); border-color: var(--status-err-border); color: var(--status-err-text); }
  .due-tag { height: 19px; padding: 0 6px; border-radius: var(--radius-xs); background: var(--bg-badge-neutral); color: var(--text-secondary); font-size: 10.5px; display: inline-flex; align-items: center; }
  .due-tag.overdue { background: var(--status-err-dim); color: var(--status-err-text); }
  .due-tag.soon { background: var(--accent-dim); color: var(--accent-text); }
  .card-tools, .card-del { opacity: 0; transition: opacity var(--transition-fast); }
  .card-tools { display: inline-flex; gap: 2px; }
  .step-btn, .card-del { width: 20px; height: 20px; }
  .kanban-card:hover .card-tools, .kanban-card:focus-within .card-tools, .kanban-card:hover .card-del, .kanban-card:focus-within .card-del { opacity: 1; }
  @media (hover: none) { .card-tools, .card-del { opacity: 1; } }
</style>
