<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import Drawer from "../design-system/Drawer.svelte";
  import { formatAbidjanDate } from "../design-system/formatters";
  import AppIcon from "../shell/AppIcon.svelte";
  import type {
    IssueCycleRecord,
    IssuePriority,
    IssueRecord,
    IssueState,
    UpdateIssueInput,
  } from "./generated-types";
  import { ALL_ISSUE_STATES, getStateMeta, ISSUE_PRIORITIES } from "./issue-meta";

  interface Props {
    issue: IssueRecord | null;
    cycles: readonly IssueCycleRecord[];
    saving?: boolean;
    onClose: () => void;
    onSave: (input: UpdateIssueInput) => Promise<void>;
    onDelete: (issueId: string) => Promise<void>;
    onStartFocus?: (issue: IssueRecord) => void;
    onCreateSpecDoc?: (issue: IssueRecord) => Promise<void>;
    onScheduleInCalendar?: (issue: IssueRecord) => Promise<void>;
  }

  let {
    issue,
    cycles,
    saving = false,
    onClose,
    onSave,
    onDelete,
    onStartFocus,
    onCreateSpecDoc,
    onScheduleInCalendar,
  }: Props = $props();

  let title = $state("");
  let description = $state("");
  let issueState = $state<IssueState>("todo");
  let priority = $state<IssuePriority>("medium");
  let cycleId = $state("");
  let dueDate = $state("");
  let labelsText = $state("");
  let confirmDelete = $state(false);

  $effect(() => {
    if (!issue) return;
    title = issue.title;
    description = issue.description;
    issueState = issue.state;
    priority = issue.priority;
    cycleId = issue.cycleId ?? "";
    dueDate = issue.dueDate ?? "";
    labelsText = issue.labels.join(", ");
    confirmDelete = false;
  });

  async function handleSubmit(event: Event): Promise<void> {
    event.preventDefault();
    if (!issue || !title.trim()) return;
    const labels = labelsText
      .split(",")
      .map((s: string) => s.trim())
      .filter(Boolean);
    await onSave({
      id: issue.id,
      title: title.trim(),
      description,
      state: issueState,
      priority,
      cycleId: cycleId || null,
      clearCycle: cycleId === "",
      labels,
      dueDate: dueDate.trim() || null,
      clearDueDate: dueDate.trim() === "",
      position: null,
    });
  }
</script>

<Drawer
  open={issue !== null}
  title={issue ? issue.identifier : "Tâche"}
  subtitle={issue ? `${issue.projectKey} · maj ${formatAbidjanDate(issue.updatedAt, "datetime")}` : ""}
  {onClose}
>
  {#if issue}
    {@const st = getStateMeta(issueState)}
    <form class="drawer-form" onsubmit={(e) => void handleSubmit(e)}>
      <div class="meta-badges">
        <Badge tone={st.tone} dot size="sm">{st.label}</Badge>
        <Badge tone="neutral" size="sm">{issue.projectKey}</Badge>
      </div>

      {#if onStartFocus || onCreateSpecDoc || onScheduleInCalendar}
        <div class="bridge-strip" aria-label="Passerelles rapides">
          {#if onStartFocus}
            <button
              type="button"
              class="ds-btn ds-btn-subtle ds-btn-sm"
              onclick={() => {
                const targetIssue = issue;
                onClose();
                if (targetIssue) onStartFocus(targetIssue);
              }}
            >
              <AppIcon name="clock" size={12} />
              <span>Lancer Focus</span>
            </button>
          {/if}
          {#if onCreateSpecDoc}
            <button
              type="button"
              class="ds-btn ds-btn-subtle ds-btn-sm"
              onclick={() => {
                const targetIssue = issue;
                onClose();
                if (targetIssue) void onCreateSpecDoc(targetIssue);
              }}
            >
              <AppIcon name="file-text" size={12} />
              <span>Spec Doc</span>
            </button>
          {/if}
          {#if onScheduleInCalendar}
            <button
              type="button"
              class="ds-btn ds-btn-subtle ds-btn-sm"
              onclick={() => void onScheduleInCalendar(issue)}
            >
              <AppIcon name="calendar" size={12} />
              <span>Bloquer Agenda</span>
            </button>
          {/if}
        </div>
      {/if}

      <label class="field-label" for="iss-title">Titre</label>
      <input id="iss-title" type="text" class="ds-input" required bind:value={title} />

      <label class="field-label" for="iss-desc">Description</label>
      <textarea
        id="iss-desc"
        class="ds-textarea"
        rows={5}
        placeholder="Notes techniques, contexte, critères d'acceptation…"
        bind:value={description}
      ></textarea>

      <div class="two-cols">
        <div class="col-box">
          <label class="field-label" for="iss-state">Statut</label>
          <select id="iss-state" class="ds-select" bind:value={issueState}>
            {#each ALL_ISSUE_STATES as opt (opt.id)}
              <option value={opt.id}>{opt.label}</option>
            {/each}
          </select>
        </div>

        <div class="col-box">
          <label class="field-label" for="iss-prio">Priorité</label>
          <select id="iss-prio" class="ds-select" bind:value={priority}>
            {#each ISSUE_PRIORITIES as opt (opt.id)}
              <option value={opt.id}>{opt.label}</option>
            {/each}
          </select>
        </div>
      </div>

      <div class="two-cols">
        <div class="col-box">
          <label class="field-label" for="iss-cycle">Cycle</label>
          <select id="iss-cycle" class="ds-select" bind:value={cycleId}>
            <option value="">Aucun cycle</option>
            {#each cycles as cyc (cyc.id)}
              <option value={cyc.id}>{cyc.name}</option>
            {/each}
          </select>
        </div>

        <div class="col-box">
          <label class="field-label" for="iss-due">Échéance</label>
          <input id="iss-due" type="date" class="ds-input" bind:value={dueDate} />
        </div>
      </div>

      <label class="field-label" for="iss-labels">Labels (séparés par virgule)</label>
      <input id="iss-labels" type="text" class="ds-input" placeholder="backend, urgent, ui" bind:value={labelsText} />

      <div class="drawer-actions">
        <button type="submit" class="ds-btn ds-btn-primary ds-btn-sm" disabled={saving || !title.trim()}>
          Enregistrer
        </button>

        {#if confirmDelete}
          <div class="del-group">
            <button type="button" class="ds-btn ds-btn-danger ds-btn-sm" disabled={saving} onclick={() => void onDelete(issue.id)}>
              Confirmer suppression
            </button>
            <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => (confirmDelete = false)}>
              Annuler
            </button>
          </div>
        {:else}
          <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => (confirmDelete = true)}>
            Supprimer
          </button>
        {/if}
      </div>
    </form>
  {/if}
</Drawer>

<style>
  .drawer-form { display: flex; flex-direction: column; gap: 10px; }
  .meta-badges { display: flex; gap: 6px; flex-wrap: wrap; margin-bottom: 4px; }
  .bridge-strip { display: flex; gap: 6px; flex-wrap: wrap; padding: 8px; border-radius: 8px; border: 1px solid var(--border); background: var(--bg-sidebar); }
  .field-label { font-size: 12px; font-weight: 500; color: var(--muted); }
  .ds-textarea { padding: 10px 12px; border-radius: 8px; border: 1px solid var(--border-strong); background: var(--bg-input); color: var(--text); resize: vertical; font-family: inherit; font-size: 13px; }
  .two-cols { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .col-box { display: flex; flex-direction: column; gap: 5px; }
  .col-box .ds-select, .col-box .ds-input { width: 100%; }
  .drawer-actions, .del-group { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-top: 8px; flex-wrap: wrap; }
</style>
