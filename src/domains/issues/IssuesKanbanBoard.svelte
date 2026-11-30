<script lang="ts">
  import { onDestroy } from "svelte";
  import { flip } from "svelte/animate";
  import { fly } from "svelte/transition";
  import Badge from "../design-system/Badge.svelte";
  import { formatAbidjanDate } from "../design-system/formatters";
  import AppIcon from "../shell/AppIcon.svelte";
  import type { IssueRecord, IssueState } from "./generated-types";
  import { BOARD_STATES, getPriorityMeta, groupIssuesByState } from "./issue-meta";
  import { resolveKanbanDropTarget } from "./kanban-drag";

  interface Props {
    issues: readonly IssueRecord[];
    onSelectIssue: (issue: IssueRecord) => void;
    onMoveState: (issueId: string, state: IssueState) => void;
    onQuickCreate: (title: string, state: IssueState) => Promise<void>;
  }

  interface DragSnapshot {
    issue: IssueRecord;
    startX: number;
    startY: number;
    offsetX: number;
    offsetY: number;
    width: number;
  }

  let { issues, onSelectIssue, onMoveState, onQuickCreate }: Props = $props();

  let grouped = $derived(groupIssuesByState(issues));
  let pendingDrag = $state<DragSnapshot | null>(null);
  let activeDrag = $state<DragSnapshot | null>(null);
  let dragX = $state(0);
  let dragY = $state(0);
  let dragOverState = $state<IssueState | null>(null);
  let dropTargetCardId = $state<string | null>(null);
  let dropPosition = $state<"before" | "after">("before");
  let suppressClickId = $state<string | null>(null);
  let addingCol = $state<IssueState | null>(null);
  let quickTitle = $state("");

  const motionDuration = (ms: number): number =>
    typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
      ? 0
      : ms;

  function resetDragState(): void {
    pendingDrag = null;
    activeDrag = null;
    dragOverState = null;
    dropTargetCardId = null;
    if (typeof document !== "undefined") {
      document.body.classList.remove("is-pointer-dragging");
    }
  }

  onDestroy(resetDragState);

  function handleCardPointerDown(issue: IssueRecord, event: PointerEvent): void {
    if (event.button !== 0) return;
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    pendingDrag = {
      issue,
      startX: event.clientX,
      startY: event.clientY,
      offsetX: event.clientX - rect.left,
      offsetY: event.clientY - rect.top,
      width: rect.width,
    };
    dragX = event.clientX;
    dragY = event.clientY;
  }

  function handleWindowPointerMove(event: PointerEvent): void {
    if (!pendingDrag && !activeDrag) return;
    if (!activeDrag && pendingDrag) {
      if (Math.hypot(event.clientX - pendingDrag.startX, event.clientY - pendingDrag.startY) < 6) {
        return;
      }
      activeDrag = pendingDrag;
      suppressClickId = pendingDrag.issue.id;
      document.body.classList.add("is-pointer-dragging");
    }
    if (!activeDrag) return;
    dragX = event.clientX;
    dragY = event.clientY;
    const target = resolveKanbanDropTarget(event.clientX, event.clientY, activeDrag.issue.id);
    dragOverState = target.colState;
    dropTargetCardId = target.cardId;
    dropPosition = target.position;
  }

  function handleWindowPointerUp(): void {
    if (!pendingDrag && !activeDrag) return;
    const droppedIssue = activeDrag?.issue ?? null;
    const targetState = dragOverState;
    resetDragState();
    if (suppressClickId) {
      const clearId = suppressClickId;
      queueMicrotask(() => {
        if (suppressClickId === clearId) suppressClickId = null;
      });
    }
    if (droppedIssue && targetState && targetState !== droppedIssue.state) {
      onMoveState(droppedIssue.id, targetState);
    }
  }

  function handleCardClick(issue: IssueRecord): void {
    if (suppressClickId === issue.id) {
      suppressClickId = null;
      return;
    }
    onSelectIssue(issue);
  }

  function handleCardKeydown(issue: IssueRecord, event: KeyboardEvent): void {
    if (!event.altKey || (event.key !== "ArrowLeft" && event.key !== "ArrowRight")) return;
    event.preventDefault();
    const idx = BOARD_STATES.findIndex((c) => c.id === issue.state);
    if (idx < 0) return;
    const nextIdx = event.key === "ArrowRight" ? idx + 1 : idx - 1;
    const nextCol = BOARD_STATES[nextIdx];
    if (nextCol) onMoveState(issue.id, nextCol.id);
  }

  async function submitInlineAdd(colState: IssueState, event: Event): Promise<void> {
    event.preventDefault();
    const title = quickTitle.trim();
    if (!title) return;
    quickTitle = "";
    addingCol = null;
    await onQuickCreate(title, colState);
  }
</script>

<svelte:window
  onpointermove={handleWindowPointerMove}
  onpointerup={handleWindowPointerUp}
  onpointercancel={resetDragState}
/>

<div class="kanban-board" role="region" aria-label="Tableau Kanban des tâches">
  {#each BOARD_STATES as col (col.id)}
    {@const colItems = grouped[col.id]}
    <div
      class="kanban-col"
      class:is-drop={dragOverState === col.id && activeDrag !== null}
      data-kanban-col={col.id}
      role="list"
      aria-label={col.label}
    >
      <header class="col-head">
        <div class="col-title">
          <Badge tone={col.tone} dot size="sm">{col.label}</Badge>
          <span class="tabular-nums col-count">{colItems.length}</span>
        </div>
        <button
          type="button"
          class="col-add-btn"
          title="Ajouter dans {col.label}"
          aria-label="Ajouter dans {col.label}"
          onclick={() => {
            addingCol = addingCol === col.id ? null : col.id;
            quickTitle = "";
          }}
        >
          <AppIcon name="plus" size={13} />
        </button>
      </header>

      {#if addingCol === col.id}
        <form class="inline-form popover-enter" onsubmit={(e) => void submitInlineAdd(col.id, e)}>
          <input
            type="text"
            class="ds-input inline-input"
            placeholder="Titre de la tâche…"
            bind:value={quickTitle}
          />
          <div class="inline-actions">
            <button type="submit" class="ds-btn ds-btn-primary ds-btn-sm">Ajouter</button>
            <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => (addingCol = null)}>
              Annuler
            </button>
          </div>
        </form>
      {/if}

      <div class="cards-stack">
        {#if colItems.length === 0 && addingCol !== col.id}
          <div class="col-empty-hint" class:is-drop-ready={dragOverState === col.id && activeDrag !== null}>
            Glisser une tâche ici
          </div>
        {/if}

        {#each colItems as issue (issue.id)}
          {@const prio = getPriorityMeta(issue.priority)}
          {@const isDropBefore = dropTargetCardId === issue.id && dropPosition === "before"}
          {@const isDropAfter = dropTargetCardId === issue.id && dropPosition === "after"}
          <div
            class="card-slot"
            animate:flip={{ duration: motionDuration(190) }}
            in:fly={{ y: 6, duration: motionDuration(150) }}
          >
            {#if isDropBefore}
              <div class="drop-line" aria-hidden="true"></div>
            {/if}

            <button
              type="button"
              class="issue-card"
              class:is-dragging={activeDrag?.issue.id === issue.id}
              data-kanban-card={issue.id}
              title="Glisser ou Alt+Flèches pour déplacer"
              onpointerdown={(e) => handleCardPointerDown(issue, e)}
              onkeydown={(e) => handleCardKeydown(issue, e)}
              onclick={() => handleCardClick(issue)}
            >
              <div class="card-top">
                <span class="id-grip">
                  <span class="grip-glyph" aria-hidden="true"><AppIcon name="grip" size={11} /></span>
                  <span class="mono issue-id">{issue.identifier}</span>
                </span>
                <Badge tone={prio.tone} size="sm">{prio.label}</Badge>
              </div>
              <div class="card-title">{issue.title}</div>
              <div class="card-foot">
                <span class="proj-tag">{issue.projectKey}</span>
                {#if issue.dueDate}
                  <span class="tabular-nums due-tag">{formatAbidjanDate(issue.dueDate, "short")}</span>
                {/if}
              </div>
            </button>

            {#if isDropAfter}
              <div class="drop-line" aria-hidden="true"></div>
            {/if}
          </div>
        {/each}
      </div>
    </div>
  {/each}
</div>

{#if activeDrag}
  {@const ghostIssue = activeDrag.issue}
  {@const ghostPrio = getPriorityMeta(ghostIssue.priority)}
  <div
    class="issue-card kanban-drag-ghost"
    style={`left:${dragX - activeDrag.offsetX}px;top:${dragY - activeDrag.offsetY}px;width:${activeDrag.width}px;`}
    aria-hidden="true"
  >
    <div class="card-top">
      <span class="id-grip">
        <span class="grip-glyph"><AppIcon name="grip" size={11} /></span>
        <span class="mono issue-id">{ghostIssue.identifier}</span>
      </span>
      <Badge tone={ghostPrio.tone} size="sm">{ghostPrio.label}</Badge>
    </div>
    <div class="card-title">{ghostIssue.title}</div>
    <div class="card-foot">
      <span class="proj-tag">{ghostIssue.projectKey}</span>
    </div>
  </div>
{/if}

<style>
  .kanban-board { display: grid; grid-template-columns: repeat(5, minmax(220px, 1fr)); gap: 12px; align-items: start; overflow-x: auto; padding-bottom: 8px; }
  .kanban-col { border: 1px solid var(--border); border-radius: var(--radius-card); background: var(--bg-sidebar); padding: 10px; min-height: 360px; display: flex; flex-direction: column; gap: 8px; transition: border-color var(--transition-fast), background-color var(--transition-fast); }
  .kanban-col.is-drop { border-color: var(--accent); border-style: dashed; background: var(--bg-hover-subtle); }
  .col-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 2px; }
  .col-title { display: flex; align-items: center; gap: 7px; }
  .col-count { font-size: 11.5px; color: var(--muted); }
  .col-add-btn { width: 24px; height: 24px; border: none; border-radius: 6px; background: transparent; color: var(--muted); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
  .col-add-btn:hover { background: var(--surface-2); color: var(--text); }
  .inline-form { display: flex; flex-direction: column; gap: 6px; padding: 8px; border-radius: 8px; background: var(--surface); border: 1px solid var(--border); }
  .inline-input { height: 30px; font-size: 12.5px; }
  .inline-actions { display: flex; gap: 6px; }
  .cards-stack { display: flex; flex-direction: column; gap: 7px; }
  .card-slot { display: flex; flex-direction: column; }
  .col-empty-hint { padding: 18px 10px; border-radius: 8px; border: 1px dashed var(--border); text-align: center; font-size: 11.5px; color: var(--muted); transition: border-color var(--transition-fast), color var(--transition-fast); }
  .col-empty-hint.is-drop-ready { border-color: var(--accent); color: var(--text); }

  .issue-card {
    width: 100%;
    text-align: left;
    padding: 10px 11px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    cursor: grab;
    touch-action: none;
    user-select: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
    transition: border-color var(--transition-fast), background-color var(--transition-fast), opacity var(--transition-fast), transform var(--transition-fast);
  }
  .issue-card:hover {
    border-color: var(--border-strong);
    @media (prefers-reduced-motion: no-preference) {
      transform: translateY(-1px);
    }
  }
  .issue-card:active { cursor: grabbing; }
  .issue-card.is-dragging { opacity: 0.32; transform: scale(0.98); }

  .kanban-drag-ghost {
    position: fixed;
    pointer-events: none;
    z-index: 900;
    border-color: var(--border-strong);
    box-shadow: var(--shadow-lg);
    transform: rotate(1.2deg) scale(1.02);
    opacity: 0.96;
  }

  .card-top, .card-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .id-grip { display: inline-flex; align-items: center; gap: 5px; }
  .grip-glyph { color: var(--muted); opacity: 0.45; display: inline-flex; transition: opacity var(--transition-fast); }
  .issue-card:hover .grip-glyph { opacity: 1; }
  .issue-id { font-size: 11px; color: var(--muted); }
  .card-title { font-size: 13px; font-weight: 500; line-height: 1.35; }
  .proj-tag, .due-tag { font-size: 11px; color: var(--muted); }
</style>
