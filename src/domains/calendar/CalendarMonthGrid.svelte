<script lang="ts">
  import type { IssueRecord } from "../issues/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import {
    buildMonthGrid,
    formatMonthTitle,
    toIsoDate,
    WEEKDAY_SHORT_LABELS,
  } from "./calendar-meta";
  import type { BookingRecord } from "./generated-types";

  interface Props {
    year: number;
    monthIndex: number;
    selectedDateIso: string;
    bookings: readonly BookingRecord[];
    issues: readonly IssueRecord[];
    onSelectDate: (isoDate: string) => void;
    onShiftMonth: (delta: -1 | 1) => void;
    onGoToday: () => void;
  }

  let {
    year,
    monthIndex,
    selectedDateIso,
    bookings,
    issues,
    onSelectDate,
    onShiftMonth,
    onGoToday,
  }: Props = $props();

  let cells = $derived(buildMonthGrid(year, monthIndex));
  let monthLabel = $derived(formatMonthTitle(year, monthIndex));

  let countsByDate = $derived.by(() => {
    const map: Record<string, { bookings: number; dueIssues: number }> = {};
    for (const b of bookings) {
      if (b.status === "cancelled") continue;
      const cur = map[b.dateIso] ?? { bookings: 0, dueIssues: 0 };
      cur.bookings += 1;
      map[b.dateIso] = cur;
    }
    for (const iss of issues) {
      if (!iss.dueDate || iss.state === "done" || iss.state === "cancelled") continue;
      const cur = map[iss.dueDate] ?? { bookings: 0, dueIssues: 0 };
      cur.dueIssues += 1;
      map[iss.dueDate] = cur;
    }
    return map;
  });
</script>

<div class="month-card ds-card-nested">
  <div class="month-head">
    <h2>{monthLabel}</h2>
    <div class="month-nav">
      <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={onGoToday}>
        Aujourd'hui
      </button>
      <button
        type="button"
        class="nav-icon-btn"
        aria-label="Mois précédent"
        onclick={() => onShiftMonth(-1)}
      >
        <AppIcon name="chevron-left" size={14} />
      </button>
      <button
        type="button"
        class="nav-icon-btn"
        aria-label="Mois suivant"
        onclick={() => onShiftMonth(1)}
      >
        <AppIcon name="chevron-right" size={14} />
      </button>
    </div>
  </div>

  <div class="weekday-row" aria-hidden="true">
    {#each WEEKDAY_SHORT_LABELS as wd (wd)}
      <span class="wd-cell">{wd}</span>
    {/each}
  </div>

  <div class="days-grid" role="grid" aria-label={monthLabel}>
    {#each cells as cell (cell.isoDate)}
      {@const info = countsByDate[cell.isoDate]}
      {@const isSelected = cell.isoDate === selectedDateIso}
      <button
        type="button"
        class="day-cell"
        class:is-muted={!cell.inCurrentMonth}
        class:is-today={cell.isToday}
        class:is-selected={isSelected}
        aria-pressed={isSelected}
        aria-label={cell.isoDate}
        onclick={() => onSelectDate(cell.isoDate)}
      >
        <span class="day-num tabular-nums">{cell.dayNumber}</span>
        {#if info && (info.bookings > 0 || info.dueIssues > 0)}
          <span class="day-dots">
            {#if info.bookings > 0}
              <span class="dot-booking" title={`${info.bookings} rendez-vous`}></span>
            {/if}
            {#if info.dueIssues > 0}
              <span class="dot-issue" title={`${info.dueIssues} échéance(s) tâche`}></span>
            {/if}
          </span>
        {/if}
      </button>
    {/each}
  </div>

  <div class="legend-row">
    <span class="legend-item"><span class="dot-booking"></span>Rendez-vous</span>
    <span class="legend-item"><span class="dot-issue"></span>Échéance tâche</span>
    <span class="legend-today tabular-nums">Aujourd'hui : {toIsoDate(new Date())}</span>
  </div>
</div>

<style>
  .month-card { padding: 16px; display: flex; flex-direction: column; gap: 12px; }
  .month-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  h2 { margin: 0; font-family: var(--font-heading, inherit); font-size: 15px; font-weight: 650; color: var(--text); }
  .month-nav { display: flex; align-items: center; gap: 4px; }
  .nav-icon-btn { width: 28px; height: 28px; border: 1px solid var(--border); border-radius: 7px; background: var(--surface); color: var(--text-secondary); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
  .nav-icon-btn:hover { background: var(--bg-hover); color: var(--text); }

  .weekday-row, .days-grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 6px; }
  .wd-cell { text-align: center; font-size: 11px; font-weight: 600; color: var(--muted); padding: 4px 0; text-transform: uppercase; }

  .day-cell {
    height: 48px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    cursor: pointer;
    transition: background-color var(--transition-fast), border-color var(--transition-fast);
  }

  .day-cell:hover { background: var(--bg-hover); border-color: var(--border-strong); }
  .day-cell.is-muted { opacity: 0.42; }
  .day-cell.is-today { border-color: var(--text-secondary); }
  .day-cell.is-selected { background: var(--text); color: var(--bg); border-color: var(--text); }

  .day-num { font-size: 13px; font-weight: 550; }
  .day-dots { display: inline-flex; align-items: center; gap: 4px; }
  .dot-booking { width: 5px; height: 5px; border-radius: 50%; background: var(--ok); display: inline-block; }
  .dot-issue { width: 5px; height: 5px; border-radius: 50%; background: var(--warn); display: inline-block; }
  .day-cell.is-selected .dot-booking { background: var(--bg); }

  .legend-row { display: flex; align-items: center; gap: 14px; flex-wrap: wrap; padding-top: 6px; border-top: 1px solid var(--border); font-size: 11.5px; color: var(--muted); }
  .legend-item { display: inline-flex; align-items: center; gap: 5px; }
  .legend-today { margin-left: auto; }
</style>
