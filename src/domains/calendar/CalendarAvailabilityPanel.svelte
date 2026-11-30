<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import { WEEKDAY_NAMES } from "./calendar-meta";
  import type { AvailabilityDayRecord } from "./generated-types";

  interface Props {
    availability: readonly AvailabilityDayRecord[];
    saving?: boolean;
    onSave: (days: AvailabilityDayRecord[]) => Promise<void>;
  }

  let { availability, saving = false, onSave }: Props = $props();

  let draftDays = $state<AvailabilityDayRecord[]>([]);

  $effect(() => {
    draftDays = availability.map((d) => ({ ...d }));
  });

  function updateDay(dayOfWeek: number, patch: Partial<AvailabilityDayRecord>): void {
    draftDays = draftDays.map((d) => (d.dayOfWeek === dayOfWeek ? { ...d, ...patch } : d));
  }
</script>

<div class="avail-card ds-card-nested">
  <div class="avail-head">
    <div>
      <h2>Plages hebdomadaires</h2>
      <p class="avail-sub">Définit les créneaux proposés automatiquement lors d'une prise de rendez-vous.</p>
    </div>
    <div class="avail-actions">
      <Badge tone="neutral" size="sm">Africa/Abidjan · GMT+0</Badge>
      <button
        type="button"
        class="ds-btn ds-btn-primary ds-btn-sm"
        disabled={saving}
        onclick={() => void onSave(draftDays)}
      >
        Enregistrer les horaires
      </button>
    </div>
  </div>

  <div class="ds-list-group">
    {#each draftDays as day (day.dayOfWeek)}
      <div class="ds-list-row day-row" class:is-disabled={!day.enabled}>
        <label class="day-toggle">
          <input
            type="checkbox"
            checked={day.enabled}
            onchange={(e) => updateDay(day.dayOfWeek, { enabled: (e.currentTarget as HTMLInputElement).checked })}
          />
          <span class="day-name">{WEEKDAY_NAMES[day.dayOfWeek] ?? `Jour ${day.dayOfWeek}`}</span>
        </label>

        {#if day.enabled}
          <div class="time-range">
            <input
              type="time"
              class="ds-input time-inp tabular-nums"
              value={day.startTime}
              aria-label={`Début ${WEEKDAY_NAMES[day.dayOfWeek]}`}
              onchange={(e) => updateDay(day.dayOfWeek, { startTime: (e.currentTarget as HTMLInputElement).value })}
            />
            <span class="sep">à</span>
            <input
              type="time"
              class="ds-input time-inp tabular-nums"
              value={day.endTime}
              aria-label={`Fin ${WEEKDAY_NAMES[day.dayOfWeek]}`}
              onchange={(e) => updateDay(day.dayOfWeek, { endTime: (e.currentTarget as HTMLInputElement).value })}
            />
          </div>
        {:else}
          <span class="off-label">Indisponible</span>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .avail-card { padding: 16px; display: flex; flex-direction: column; gap: 14px; }
  .avail-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  h2 { margin: 0; font-family: var(--font-heading, inherit); font-size: 15px; font-weight: 650; color: var(--text); }
  .avail-sub { margin: 4px 0 0; font-size: 12.5px; color: var(--muted); }
  .avail-actions { display: flex; align-items: center; gap: 8px; }

  .day-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .day-row.is-disabled { opacity: 0.65; }
  .day-toggle { display: inline-flex; align-items: center; gap: 10px; cursor: pointer; min-width: 140px; }
  .day-toggle input { width: 15px; height: 15px; accent-color: var(--text); }
  .day-name { font-size: 13px; font-weight: 550; color: var(--text); }

  .time-range { display: inline-flex; align-items: center; gap: 8px; }
  .time-inp { width: 112px; height: 30px; font-size: 12.5px; }
  .sep, .off-label { font-size: 12px; color: var(--muted); }
</style>
