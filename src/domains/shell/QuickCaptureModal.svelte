<script lang="ts">
  import { tick } from "svelte";
  import { toIsoDate } from "../calendar/calendar-meta";
  import type { CreateBookingInput } from "../calendar/generated-types";
  import type { CreateDocPageInput } from "../docs/generated-types";
  import type { CreateIssueInput, IssuePriority } from "../issues/generated-types";
  import { ISSUE_PRIORITIES } from "../issues/issue-meta";
  import AppIcon from "./AppIcon.svelte";

  interface Props {
    open: boolean;
    projectOptions: readonly string[];
    onClose: () => void;
    onCreateIssue: (input: CreateIssueInput) => Promise<void>;
    onCreateDoc: (input: CreateDocPageInput) => Promise<void>;
    onCreateBooking: (input: CreateBookingInput) => Promise<void>;
  }

  let {
    open,
    projectOptions,
    onClose,
    onCreateIssue,
    onCreateDoc,
    onCreateBooking,
  }: Props = $props();

  let captureMode = $state<"issue" | "doc" | "booking">("issue");
  let title = $state("");
  let projectKey = $state("Personnel");
  let priority = $state<IssuePriority>("medium");
  let dueDate = $state("");
  let bookingDate = $state(toIsoDate(new Date()));
  let bookingTime = $state("10:00");
  let bookingDuration = $state(30);
  let notes = $state("");
  let submitting = $state(false);
  let titleEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (!open) return;
    title = "";
    notes = "";
    bookingDate = toIsoDate(new Date());
    void tick().then(() => titleEl?.focus());
  });

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (!open) return;
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
    } else if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
      event.preventDefault();
      void submitCapture();
    }
  }

  async function submitCapture(): Promise<void> {
    const cleanTitle = title.trim();
    if (!cleanTitle || submitting) return;
    submitting = true;
    try {
      if (captureMode === "issue") {
        await onCreateIssue({
          projectKey,
          title: cleanTitle,
          description: notes.trim() || null,
          state: "todo",
          priority,
          cycleId: null,
          labels: null,
          dueDate: dueDate.trim() || null,
        });
      } else if (captureMode === "doc") {
        await onCreateDoc({
          parentId: null,
          projectKey,
          title: cleanTitle,
          icon: "file-text",
        });
      } else {
        await onCreateBooking({
          eventTypeId: null,
          projectKey,
          title: cleanTitle,
          dateIso: bookingDate,
          startTime: bookingTime,
          durationMinutes: bookingDuration,
          attendeeName: null,
          attendeeContact: null,
          location: "Visio",
          notes: notes.trim() || null,
        });
      }
      onClose();
    } finally {
      submitting = false;
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="qc-backdrop" onclick={onClose}>
    <div
      class="qc-dialog popover-enter"
      role="dialog"
      aria-modal="true"
      aria-label="Capture rapide universelle"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
    >
      <header class="qc-head">
        <div class="qc-brand">
          <AppIcon name="plus" size={14} />
          <span>Capture rapide</span>
        </div>

        <div class="ds-segmented" role="tablist" aria-label="Type d'élément à capturer">
          <button type="button" class="ds-seg-btn" class:is-active={captureMode === "issue"} onclick={() => (captureMode = "issue")}>
            Tâche
          </button>
          <button type="button" class="ds-seg-btn" class:is-active={captureMode === "doc"} onclick={() => (captureMode = "doc")}>
            Note Doc
          </button>
          <button type="button" class="ds-seg-btn" class:is-active={captureMode === "booking"} onclick={() => (captureMode = "booking")}>
            RDV Agenda
          </button>
        </div>

        <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" aria-label="Fermer la capture rapide" onclick={onClose}>
          <AppIcon name="close" size={14} />
        </button>
      </header>

      <form
        class="qc-form"
        onsubmit={(e) => {
          e.preventDefault();
          void submitCapture();
        }}
      >
        <input
          bind:this={titleEl}
          type="text"
          class="ds-input qc-title-inp"
          required
          placeholder={captureMode === "issue"
            ? "Nouvelle tâche (ex: Corriger webhook checkout)…"
            : captureMode === "doc"
              ? "Titre de la note ou spec AppFlowy…"
              : "Intitulé du rendez-vous ou créneau…"}
          bind:value={title}
        />

        <div class="qc-row">
          <div class="qc-field">
            <label for="qc-proj">Projet</label>
            <select id="qc-proj" class="ds-select" bind:value={projectKey}>
              {#each projectOptions as opt (opt)}
                <option value={opt}>{opt}</option>
              {/each}
            </select>
          </div>

          {#if captureMode === "issue"}
            <div class="qc-field">
              <label for="qc-prio">Priorité</label>
              <select id="qc-prio" class="ds-select" bind:value={priority}>
                {#each ISSUE_PRIORITIES as p (p.id)}
                  <option value={p.id}>{p.label}</option>
                {/each}
              </select>
            </div>
            <div class="qc-field">
              <label for="qc-due">Échéance</label>
              <input id="qc-due" type="date" class="ds-input" bind:value={dueDate} />
            </div>
          {:else if captureMode === "booking"}
            <div class="qc-field">
              <label for="qc-bdate">Date</label>
              <input id="qc-bdate" type="date" class="ds-input" bind:value={bookingDate} />
            </div>
            <div class="qc-field">
              <label for="qc-btime">Heure & durée</label>
              <div class="time-pair">
                <input id="qc-btime" type="time" class="ds-input" bind:value={bookingTime} />
                <select class="ds-select" bind:value={bookingDuration} aria-label="Durée en minutes">
                  <option value={15}>15m</option>
                  <option value={30}>30m</option>
                  <option value={45}>45m</option>
                  <option value={60}>60m</option>
                </select>
              </div>
            </div>
          {/if}
        </div>

        {#if captureMode !== "doc"}
          <textarea
            class="ds-textarea qc-notes"
            rows={3}
            placeholder="Détails, liens ou contexte rapide (optionnel)…"
            bind:value={notes}
          ></textarea>
        {/if}

        <footer class="qc-foot">
          <span class="qc-hint mono">Ctrl+Entrée pour enregistrer · Échap pour fermer</span>
          <div class="qc-actions">
            <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={onClose}>Annuler</button>
            <button type="submit" class="ds-btn ds-btn-primary ds-btn-sm" disabled={submitting || !title.trim()}>
              <AppIcon name="check" size={14} />
              <span>{submitting ? "Enregistrement…" : "Créer"}</span>
            </button>
          </div>
        </footer>
      </form>
    </div>
  </div>
{/if}

<style>
  .qc-backdrop { position: fixed; inset: 0; z-index: 870; background: var(--overlay-bg); backdrop-filter: blur(4px); display: flex; align-items: flex-start; justify-content: center; padding: 11vh 20px 20px; }
  .qc-dialog { width: min(620px, 100%); background: var(--surface); border: 1px solid var(--border-strong); border-radius: 12px; box-shadow: var(--shadow-overlay); overflow: hidden; }
  .qc-head { padding: 12px 14px; border-bottom: 1px solid var(--border); display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; }
  .qc-brand { display: inline-flex; align-items: center; gap: 7px; font-size: 13px; font-weight: 600; color: var(--text); }
  .qc-form { padding: 14px; display: flex; flex-direction: column; gap: 12px; }
  .qc-title-inp { height: 38px; font-size: 14px; font-weight: 500; }
  .qc-row { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 10px; }
  .qc-field { display: flex; flex-direction: column; gap: 4px; }
  .qc-field label { font-size: 11.5px; color: var(--muted); font-weight: 500; }
  .time-pair { display: grid; grid-template-columns: 1fr 78px; gap: 6px; }
  .qc-notes { padding: 9px 11px; border-radius: 8px; border: 1px solid var(--border-strong); background: var(--bg-input); color: var(--text); font-family: inherit; font-size: 12.5px; resize: vertical; }
  .qc-foot { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; padding-top: 2px; }
  .qc-hint { font-size: 11px; color: var(--muted); }
  .qc-actions { display: flex; align-items: center; gap: 8px; }
</style>
