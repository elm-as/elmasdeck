<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import { formatNumber } from "../design-system/formatters";
  import AppIcon from "../shell/AppIcon.svelte";
  import type { CycleStatus, IssueCycleRecord } from "./generated-types";
  import { CYCLE_STATUS_META } from "./issue-meta";
  import type { IssuesSession } from "./issues-session.svelte";

  interface Props {
    session: IssuesSession;
    projectOptions: readonly string[];
    defaultProjectKey: string;
    onOpenCycleIssues: (cycleId: string) => void;
  }

  let { session, projectOptions, defaultProjectKey, onOpenCycleIssues }: Props = $props();

  let name = $state("");
  let goal = $state("");
  let projectKey = $state("Personnel");
  let startDate = $state(new Date().toISOString().slice(0, 10));
  let endDate = $state(new Date(Date.now() + 14 * 86_400_000).toISOString().slice(0, 10));

  $effect(() => {
    if (defaultProjectKey && defaultProjectKey !== "all") {
      projectKey = defaultProjectKey;
    }
  });

  async function handleCreate(event: Event): Promise<void> {
    event.preventDefault();
    if (!name.trim()) return;
    const created = await session.createCycle({
      name: name.trim(),
      goal: goal.trim() || null,
      projectKey,
      startDate,
      endDate,
    });
    if (created) {
      name = "";
      goal = "";
    }
  }
</script>

<div class="cycles-stack">
  <form class="ds-card cycle-form" onsubmit={(e) => void handleCreate(e)}>
    <div class="form-title">Nouveau cycle / sprint</div>
    <div class="form-grid">
      <input type="text" class="ds-input" placeholder="Nom (ex. Sprint 4 · Paiements)" bind:value={name} />
      <input type="text" class="ds-input" placeholder="Objectif court…" bind:value={goal} />
      <select class="ds-select" bind:value={projectKey} aria-label="Projet du cycle">
        {#each projectOptions as opt (opt)}
          <option value={opt}>{opt}</option>
        {/each}
      </select>
      <input type="date" class="ds-input" bind:value={startDate} aria-label="Date de début" />
      <input type="date" class="ds-input" bind:value={endDate} aria-label="Date de fin" />
      <button type="submit" class="ds-btn ds-btn-primary ds-btn-sm" disabled={session.isMutating || !name.trim()}>
        <AppIcon name="plus" size={14} />
        <span>Créer</span>
      </button>
    </div>
  </form>

  {#if session.cycles.length === 0}
    <div class="ds-card">
      <EmptyState
        icon="history"
        title="Aucun cycle planifié"
        description="Regroupez vos tâches par sprint ou livraison pour suivre l'avancement."
      />
    </div>
  {:else}
    <div class="ds-list-group">
      {#each session.cycles as cycle (cycle.id)}
        {@const meta = CYCLE_STATUS_META[cycle.status]}
        {@const pct = cycle.totalIssues > 0 ? Math.round((cycle.completedIssues / cycle.totalIssues) * 100) : 0}
        <div class="ds-list-row cycle-row">
          <div class="cyc-main">
            <div class="cyc-title-line">
              <strong>{cycle.name}</strong>
              <Badge tone={meta.tone} dot size="sm">{meta.label}</Badge>
              <Badge tone="neutral" size="sm">{cycle.projectKey}</Badge>
            </div>
            {#if cycle.goal}
              <p class="cyc-goal">{cycle.goal}</p>
            {/if}
            <div class="cyc-meta tabular-nums">
              <span>{cycle.startDate} → {cycle.endDate}</span>
              <span>· {formatNumber(cycle.completedIssues)}/{formatNumber(cycle.totalIssues)} terminées ({pct}%)</span>
            </div>
            <div class="pct-track">
              <div class="pct-fill" style="width: {pct}%"></div>
            </div>
          </div>

          <div class="cyc-actions">
            <select
              class="ds-select status-select"
              aria-label="Statut cycle {cycle.name}"
              value={cycle.status}
              onchange={(e) => void session.setCycleStatus(cycle.id, e.currentTarget.value as CycleStatus)}
            >
              <option value="draft">Brouillon</option>
              <option value="active">Actif</option>
              <option value="completed">Terminé</option>
            </select>
            <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => onOpenCycleIssues(cycle.id)}>
              Voir les tâches
            </button>
            <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => void session.removeCycle(cycle.id)}>
              Supprimer
            </button>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .cycles-stack { display: flex; flex-direction: column; gap: 14px; }
  .cycle-form { display: flex; flex-direction: column; gap: 10px; }
  .form-title { font-size: 13.5px; font-weight: 600; }
  .form-grid { display: grid; grid-template-columns: 1.4fr 1.5fr 1fr auto auto auto; gap: 8px; align-items: center; }
  @media (max-width: 1080px) { .form-grid { grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); } }
  .cycle-row { flex-wrap: wrap; align-items: center; }
  .cyc-main { flex: 1; min-width: 240px; display: flex; flex-direction: column; gap: 5px; }
  .cyc-title-line, .cyc-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .cyc-goal { margin: 0; font-size: 12.5px; color: var(--text-secondary); }
  .cyc-meta { font-size: 11.5px; color: var(--muted); display: flex; gap: 6px; flex-wrap: wrap; }
  .pct-track { height: 5px; max-width: 260px; border-radius: 999px; background: var(--surface-2); overflow: hidden; }
  .pct-fill { height: 100%; border-radius: 999px; background: var(--ok); }
  .status-select { height: 28px; font-size: 12px; }
</style>
