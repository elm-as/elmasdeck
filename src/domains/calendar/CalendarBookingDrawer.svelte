<script lang="ts">
  import Drawer from "../design-system/Drawer.svelte";
  import { computeAvailableSlots, DURATION_OPTIONS } from "./calendar-meta";
  import type {
    AvailabilityDayRecord,
    BookingRecord,
    CreateBookingInput,
    EventTypeRecord,
  } from "./generated-types";

  interface Props {
    open: boolean;
    initialDateIso: string;
    presetEventType: EventTypeRecord | null;
    eventTypes: readonly EventTypeRecord[];
    availability: readonly AvailabilityDayRecord[];
    bookings: readonly BookingRecord[];
    projectOptions: readonly string[];
    saving?: boolean;
    onClose: () => void;
    onSubmit: (input: CreateBookingInput) => Promise<void>;
  }

  let {
    open,
    initialDateIso,
    presetEventType,
    eventTypes,
    availability,
    bookings,
    projectOptions,
    saving = false,
    onClose,
    onSubmit,
  }: Props = $props();

  let eventTypeId = $state("");
  let projectKey = $state("Personnel");
  let title = $state("");
  let dateIso = $state("");
  let startTime = $state("09:00");
  let durationMinutes = $state(30);
  let attendeeName = $state("");
  let attendeeContact = $state("");
  let location = $state("Google Meet");
  let notes = $state("");

  $effect(() => {
    if (!open) return;
    dateIso = initialDateIso;
    if (presetEventType) {
      eventTypeId = presetEventType.id;
      projectKey = presetEventType.projectKey;
      title = presetEventType.title;
      durationMinutes = presetEventType.durationMinutes;
      location = presetEventType.location;
    } else {
      eventTypeId = "";
      projectKey = "Personnel";
      title = "";
      durationMinutes = 30;
      location = "Google Meet";
    }
    attendeeName = "";
    attendeeContact = "";
    notes = "";
  });

  let freeSlots = $derived(
    computeAvailableSlots({
      dateIso,
      durationMinutes,
      availability,
      bookings,
    }),
  );

  function applyEventType(nextId: string): void {
    eventTypeId = nextId;
    const found = eventTypes.find((e) => e.id === nextId);
    if (!found) return;
    projectKey = found.projectKey;
    title = found.title;
    durationMinutes = found.durationMinutes;
    location = found.location;
  }

  async function handleFormSubmit(event: Event): Promise<void> {
    event.preventDefault();
    if (!title.trim() || !dateIso.trim() || !startTime.trim()) return;
    await onSubmit({
      eventTypeId: eventTypeId || null,
      projectKey,
      title: title.trim(),
      dateIso,
      startTime,
      durationMinutes,
      attendeeName: attendeeName.trim() || null,
      attendeeContact: attendeeContact.trim() || null,
      location: location.trim() || null,
      notes: notes.trim() || null,
    });
  }
</script>

<Drawer {open} title="Nouveau rendez-vous" subtitle="Planifier un créneau dans workspace.sqlite" {onClose}>
  <form class="booking-form" onsubmit={(e) => void handleFormSubmit(e)}>
    {#if eventTypes.length > 0}
      <div class="field-col">
        <label class="field-label" for="bk-evt">Modèle de créneau</label>
        <select
          id="bk-evt"
          class="ds-select"
          value={eventTypeId}
          onchange={(e) => applyEventType((e.currentTarget as HTMLSelectElement).value)}
        >
          <option value="">Rendez-vous libre</option>
          {#each eventTypes as evt (evt.id)}
            <option value={evt.id}>{evt.title} ({evt.durationMinutes} min)</option>
          {/each}
        </select>
      </div>
    {/if}

    <div class="field-col">
      <label class="field-label" for="bk-title">Titre</label>
      <input
        id="bk-title"
        type="text"
        class="ds-input"
        required
        placeholder="Ex. Démo client, Point produit…"
        bind:value={title}
      />
    </div>

    <div class="two-cols">
      <div class="field-col">
        <label class="field-label" for="bk-date">Date</label>
        <input id="bk-date" type="date" class="ds-input tabular-nums" required bind:value={dateIso} />
      </div>
      <div class="field-col">
        <label class="field-label" for="bk-dur">Durée</label>
        <select id="bk-dur" class="ds-select" bind:value={durationMinutes}>
          {#each DURATION_OPTIONS as dur (dur)}
            <option value={dur}>{dur} min</option>
          {/each}
        </select>
      </div>
    </div>

    <div class="field-col">
      <span class="field-label">Créneaux disponibles ({freeSlots.length})</span>
      {#if freeSlots.length > 0}
        <div class="slots-grid">
          {#each freeSlots.slice(0, 12) as slot (slot)}
            <button
              type="button"
              class="slot-pill tabular-nums"
              class:is-picked={startTime === slot}
              onclick={() => (startTime = slot)}
            >
              {slot}
            </button>
          {/each}
        </div>
      {:else}
        <p class="slot-hint">Aucun créneau libre selon vos horaires — saisie manuelle possible ci-dessous.</p>
      {/if}
    </div>

    <div class="two-cols">
      <div class="field-col">
        <label class="field-label" for="bk-time">Heure de début</label>
        <input id="bk-time" type="time" class="ds-input tabular-nums" required bind:value={startTime} />
      </div>
      <div class="field-col">
        <label class="field-label" for="bk-proj">Projet</label>
        <select id="bk-proj" class="ds-select" bind:value={projectKey}>
          {#each projectOptions as opt (opt)}
            <option value={opt}>{opt}</option>
          {/each}
        </select>
      </div>
    </div>

    <div class="two-cols">
      <div class="field-col">
        <label class="field-label" for="bk-att">Participant</label>
        <input id="bk-att" type="text" class="ds-input" placeholder="Nom ou équipe" bind:value={attendeeName} />
      </div>
      <div class="field-col">
        <label class="field-label" for="bk-contact">Email / Téléphone</label>
        <input id="bk-contact" type="text" class="ds-input" placeholder="contact@…" bind:value={attendeeContact} />
      </div>
    </div>

    <div class="field-col">
      <label class="field-label" for="bk-loc">Lieu ou lien visio</label>
      <input id="bk-loc" type="text" class="ds-input" bind:value={location} />
    </div>

    <div class="field-col">
      <label class="field-label" for="bk-notes">Notes</label>
      <textarea id="bk-notes" class="ds-textarea" rows={3} bind:value={notes}></textarea>
    </div>

    <div class="drawer-foot">
      <button type="submit" class="ds-btn ds-btn-primary ds-btn-sm" disabled={saving || !title.trim()}>
        Confirmer le rendez-vous
      </button>
      <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={onClose}>
        Annuler
      </button>
    </div>
  </form>
</Drawer>

<style>
  .booking-form { display: flex; flex-direction: column; gap: 11px; }
  .field-col { display: flex; flex-direction: column; gap: 5px; }
  .field-label { font-size: 12px; font-weight: 500; color: var(--muted); }
  .two-cols { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .two-cols .ds-input, .two-cols .ds-select { width: 100%; }
  .ds-textarea { padding: 9px 11px; border-radius: 8px; border: 1px solid var(--border-strong); background: var(--bg-input); color: var(--text); resize: vertical; font-family: inherit; font-size: 13px; }

  .slots-grid { display: flex; flex-wrap: wrap; gap: 6px; }
  .slot-pill { padding: 4px 10px; border-radius: 7px; border: 1px solid var(--border-strong); background: var(--surface); color: var(--text); font-size: 12px; cursor: pointer; }
  .slot-pill:hover { background: var(--bg-hover); }
  .slot-pill.is-picked { background: var(--text); color: var(--bg); border-color: var(--text); font-weight: 600; }
  .slot-hint { margin: 0; font-size: 11.5px; color: var(--muted); }

  .drawer-foot { display: flex; align-items: center; gap: 8px; margin-top: 6px; }
</style>
