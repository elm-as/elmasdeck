<script lang="ts">
  import { formatAbidjanDate } from "../design-system/formatters";
  import AppIcon from "../shell/AppIcon.svelte";
  import { formatFocusDurationMinutes } from "./focus-meta";
  import type { FocusSummary } from "./generated-types";

  interface Props {
    summary: FocusSummary;
    onDeleteSession: (id: string) => Promise<void>;
  }

  let { summary, onDeleteSession }: Props = $props();
</script>

<div class="stats-bar tabular-nums">
  <div class="stat-pill">
    <span class="stat-k">Aujourd'hui</span>
    <span class="stat-v">{formatFocusDurationMinutes(summary.todayMinutes)}</span>
  </div>
  <div class="stat-pill">
    <span class="stat-k">Sessions</span>
    <span class="stat-v">{summary.todaySessions}</span>
  </div>
  <div class="stat-pill">
    <span class="stat-k">Série</span>
    <span class="stat-v">{summary.streakDays} j</span>
  </div>
</div>

<div class="history-box">
  <div class="ctx-label-row">
    <span class="hist-title">Historique récent</span>
    <span class="hist-total tabular-nums">
      Cumul : {formatFocusDurationMinutes(summary.totalMinutes)}
    </span>
  </div>

  {#if summary.recentSessions.length === 0}
    <p class="hist-empty">Aucune session enregistrée pour l'instant.</p>
  {:else}
    <div class="hist-list">
      {#each summary.recentSessions.slice(0, 6) as item (item.id)}
        <div class="hist-row">
          <div class="hist-main">
            <span class="hist-name">{item.title}</span>
            <span class="hist-meta tabular-nums">
              {item.projectKey} · {formatFocusDurationMinutes(Math.max(1, Math.round(item.elapsedSeconds / 60)))} · {formatAbidjanDate(item.startedAt, "short")}
            </span>
          </div>
          <button
            type="button"
            class="hist-del"
            aria-label="Supprimer session"
            onclick={() => void onDeleteSession(item.id)}
          >
            <AppIcon name="trash" size={12} />
          </button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .stats-bar { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .stat-pill { padding: 10px; border-radius: 9px; border: 1px solid rgba(255, 255, 255, 0.09); background: #141418; display: flex; flex-direction: column; gap: 2px; }
  .stat-k { font-size: 11px; color: #a1a1aa; }
  .stat-v { font-size: 16px; font-weight: 700; }
  .history-box { display: flex; flex-direction: column; gap: 8px; }
  .ctx-label-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12px; color: #a1a1aa; }
  .hist-title { font-weight: 600; color: #e4e4e7; }
  .hist-total { font-size: 11.5px; color: #a1a1aa; }
  .hist-empty { margin: 0; font-size: 12px; color: #71717a; }
  .hist-list { display: flex; flex-direction: column; gap: 6px; max-height: 170px; overflow-y: auto; }
  .hist-row { padding: 8px 10px; border-radius: 8px; border: 1px solid rgba(255, 255, 255, 0.08); background: #141418; display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .hist-main { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .hist-name { font-size: 12px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hist-meta { font-size: 11px; color: #a1a1aa; }
  .hist-del { border: none; background: transparent; color: #71717a; cursor: pointer; padding: 4px; }
  .hist-del:hover { color: #f87171; }
</style>
