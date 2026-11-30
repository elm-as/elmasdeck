<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { IssueRecord } from "../issues/generated-types";
  import { getStateMeta } from "../issues/issue-meta";
  import AppIcon from "../shell/AppIcon.svelte";
  import CalendarAvailabilityPanel from "./CalendarAvailabilityPanel.svelte";
  import CalendarBookingDrawer from "./CalendarBookingDrawer.svelte";
  import CalendarEventTypesPanel from "./CalendarEventTypesPanel.svelte";
  import CalendarMonthGrid from "./CalendarMonthGrid.svelte";
  import { BOOKING_STATUS_META, filterBookings, toIsoDate } from "./calendar-meta";
  import type { CalendarSession } from "./calendar-session.svelte";
  import type {
    AvailabilityDayRecord,
    BookingStatus,
    CreateBookingInput,
    CreateEventTypeInput,
    EventTypeRecord,
  } from "./generated-types";

  interface Props {
    session: CalendarSession;
    issues: readonly IssueRecord[];
    projectNames: readonly string[];
    toasts: ToastController;
  }

  let { session, issues, projectNames, toasts }: Props = $props();

  const today = new Date();
  let viewTab = $state<"agenda" | "types" | "availability">("agenda");
  let year = $state(today.getFullYear());
  let monthIndex = $state(today.getMonth());
  let selectedDateIso = $state(toIsoDate(today));
  let projectFilter = $state("all");
  let searchQuery = $state("");
  let drawerOpen = $state(false);
  let presetEventType = $state<EventTypeRecord | null>(null);

  let projectOptions = $derived([
    "Personnel",
    ...new Set([
      ...projectNames,
      ...session.eventTypes.map((e) => e.projectKey),
      ...session.bookings.map((b) => b.projectKey),
    ].filter((n) => n && n !== "Personnel")),
  ]);

  let filteredBookings = $derived(
    filterBookings(session.bookings, { projectKey: projectFilter, search: searchQuery }),
  );
  let dayBookings = $derived(filteredBookings.filter((b) => b.dateIso === selectedDateIso));
  let dayDueIssues = $derived(
    issues.filter((i) => i.dueDate === selectedDateIso && i.state !== "done" && i.state !== "cancelled"),
  );
  let upcomingBookings = $derived(
    filteredBookings.filter((b) => b.status !== "cancelled" && b.dateIso >= toIsoDate(new Date())).slice(0, 6),
  );

  function shiftMonth(delta: -1 | 1): void {
    const shifted = new Date(year, monthIndex + delta, 1);
    year = shifted.getFullYear();
    monthIndex = shifted.getMonth();
  }

  function goToday(): void {
    const now = new Date();
    year = now.getFullYear();
    monthIndex = now.getMonth();
    selectedDateIso = toIsoDate(now);
  }

  function openNewBooking(evt: EventTypeRecord | null = null): void {
    presetEventType = evt;
    drawerOpen = true;
  }

  async function handleCreateBooking(input: CreateBookingInput): Promise<void> {
    const created = await session.addBooking(input);
    if (created) {
      drawerOpen = false;
      selectedDateIso = created.dateIso;
      toasts.push({ tone: "ok", title: "Rendez-vous planifié", description: `${created.dateIso} · ${created.startTime}` });
    }
  }

  async function handleCreateEventType(input: CreateEventTypeInput): Promise<void> {
    const created = await session.addEventType(input);
    if (created) toasts.push({ tone: "ok", title: "Créneau créé", description: created.title });
  }

  async function handleSaveAvailability(days: AvailabilityDayRecord[]): Promise<void> {
    const ok = await session.updateAvailability(days);
    if (ok) toasts.push({ tone: "ok", title: "Disponibilités enregistrées" });
  }

  async function handleBookingStatus(id: string, nextStatus: BookingStatus): Promise<void> {
    await session.setBookingStatus(id, nextStatus);
  }
</script>

<section class="cal-page">
  <header class="cal-head">
    <div>
      <div class="title-line">
        <h1>Agenda & Créneaux</h1>
        <Badge tone="neutral" size="sm">{session.upcomingCount} à venir</Badge>
      </div>
      <p class="cal-sub">
        Planification offline-first style Cal.diy liée aux échéances Tâches dans <span class="mono">workspace.sqlite</span>.
      </p>
    </div>

    <div class="head-controls">
      <div class="ds-segmented" role="tablist" aria-label="Vues agenda">
        <button type="button" class="ds-seg-btn" class:is-active={viewTab === "agenda"} onclick={() => (viewTab = "agenda")}>
          Agenda
        </button>
        <button type="button" class="ds-seg-btn" class:is-active={viewTab === "types"} onclick={() => (viewTab = "types")}>
          Types ({session.eventTypes.length})
        </button>
        <button type="button" class="ds-seg-btn" class:is-active={viewTab === "availability"} onclick={() => (viewTab = "availability")}>
          Disponibilités
        </button>
      </div>

      <button type="button" class="ds-btn ds-btn-primary ds-btn-sm" onclick={() => openNewBooking(null)}>
        <AppIcon name="plus" size={14} />
        <span>Nouveau RDV</span>
      </button>
      <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => void session.refresh()}>
        <AppIcon name="refresh" size={14} />
        <span>Actualiser</span>
      </button>
    </div>
  </header>

  {#if session.error}
    <div class="err-box" role="alert">{session.error}</div>
  {/if}

  {#if viewTab === "agenda"}
    <div class="filter-bar ds-card-nested">
      <select class="ds-select compact-sel" bind:value={projectFilter} aria-label="Filtrer par projet">
        <option value="all">Tous les projets</option>
        {#each projectOptions as opt (opt)}
          <option value={opt}>{opt}</option>
        {/each}
      </select>
      <input type="search" class="ds-input search-inp" placeholder="Filtrer par participant, titre ou lieu…" bind:value={searchQuery} />
    </div>

    <div class="agenda-split">
      <CalendarMonthGrid
        {year}
        {monthIndex}
        {selectedDateIso}
        bookings={filteredBookings}
        {issues}
        onSelectDate={(iso) => (selectedDateIso = iso)}
        onShiftMonth={shiftMonth}
        onGoToday={goToday}
      />

      <div class="day-column">
        <div class="ds-card-nested day-panel">
          <div class="panel-head">
            <h2 class="tabular-nums">Journée du {selectedDateIso}</h2>
            <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => openNewBooking(null)}>
              <AppIcon name="plus" size={12} />
              <span>Planifier ce jour</span>
            </button>
          </div>

          {#if dayBookings.length === 0 && dayDueIssues.length === 0}
            <EmptyState
              icon="calendar"
              title="Journée libre"
              description="Aucun rendez-vous ni échéance de tâche sur cette date."
              actionLabel="Ajouter un rendez-vous"
              onAction={() => openNewBooking(null)}
            />
          {:else}
            <div class="ds-list-group">
              {#each dayBookings as bk (bk.id)}
                {@const meta = BOOKING_STATUS_META[bk.status]}
                <div class="ds-list-row bk-row">
                  <div class="bk-main">
                    <div class="bk-top">
                      <span class="bk-time tabular-nums">{bk.startTime} – {bk.endTime}</span>
                      <span class="bk-title">{bk.title}</span>
                      <Badge tone={meta.tone} size="sm">{meta.label}</Badge>
                    </div>
                    <div class="bk-sub">
                      <span>{bk.projectKey}</span>
                      {#if bk.attendeeName}<span>· {bk.attendeeName}</span>{/if}
                      {#if bk.location}<span>· {bk.location}</span>{/if}
                    </div>
                  </div>
                  <div class="bk-actions">
                    {#if bk.status !== "cancelled"}
                      <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => void handleBookingStatus(bk.id, "cancelled")}>
                        Annuler
                      </button>
                    {:else}
                      <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => void handleBookingStatus(bk.id, "confirmed")}>
                        Rétablir
                      </button>
                    {/if}
                    <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" aria-label={`Supprimer ${bk.title}`} onclick={() => void session.removeBooking(bk.id)}>
                      <AppIcon name="trash" size={12} />
                    </button>
                  </div>
                </div>
              {/each}

              {#each dayDueIssues as iss (iss.id)}
                {@const st = getStateMeta(iss.state)}
                <div class="ds-list-row bk-row">
                  <div class="bk-main">
                    <div class="bk-top">
                      <span class="mono-id tabular-nums">{iss.identifier}</span>
                      <span class="bk-title">{iss.title}</span>
                      <Badge tone={st.tone} size="sm">Échéance</Badge>
                    </div>
                    <div class="bk-sub">{iss.projectKey} · Statut : {st.label}</div>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>

        {#if upcomingBookings.length > 0}
          <div class="ds-card-nested day-panel">
            <h2>Prochains rendez-vous</h2>
            <div class="ds-list-group">
              {#each upcomingBookings as item (item.id)}
                <div class="ds-list-row up-row">
                  <span class="mono-id tabular-nums">{item.dateIso} · {item.startTime}</span>
                  <span class="up-title">{item.title}</span>
                  <Badge tone="neutral" size="sm">{item.projectKey}</Badge>
                </div>
              {/each}
            </div>
          </div>
        {/if}
      </div>
    </div>
  {:else if viewTab === "types"}
    <CalendarEventTypesPanel
      eventTypes={session.eventTypes}
      {projectOptions}
      mutating={session.isMutating}
      onCreate={handleCreateEventType}
      onToggleActive={(id, next) => session.setEventTypeActive(id, next)}
      onDelete={async (id) => {
        await session.removeEventType(id);
      }}
      onBookWithType={openNewBooking}
    />
  {:else}
    <CalendarAvailabilityPanel
      availability={session.availability}
      saving={session.isMutating}
      onSave={handleSaveAvailability}
    />
  {/if}

  <CalendarBookingDrawer
    open={drawerOpen}
    initialDateIso={selectedDateIso}
    {presetEventType}
    eventTypes={session.eventTypes}
    availability={session.availability}
    bookings={session.bookings}
    {projectOptions}
    saving={session.isMutating}
    onClose={() => (drawerOpen = false)}
    onSubmit={handleCreateBooking}
  />
</section>

<style>
  .cal-page { display: flex; flex-direction: column; gap: 14px; padding: 20px 24px 24px; height: 100%; overflow-y: auto; }
  .cal-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .title-line { display: flex; align-items: center; gap: 10px; }
  h1 { margin: 0; font-family: var(--font-heading, inherit); font-size: 21px; font-weight: 700; letter-spacing: -0.02em; color: var(--text); }
  h2 { margin: 0; font-family: var(--font-heading, inherit); font-size: 14px; font-weight: 650; color: var(--text); }
  .cal-sub { margin: 4px 0 0; font-size: 12.5px; color: var(--muted); }
  .mono, .mono-id { font-family: var(--font-mono, monospace); font-size: 11.5px; color: var(--muted); }
  .head-controls { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .err-box { padding: 10px 12px; border-radius: 8px; background: var(--danger-soft); border: 1px solid var(--danger); color: var(--danger-text); font-size: 12.5px; }

  .filter-bar { padding: 10px 12px; display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .compact-sel { height: 32px; font-size: 12.5px; }
  .search-inp { flex: 1; min-width: 220px; height: 32px; }

  .agenda-split { display: grid; grid-template-columns: minmax(340px, 430px) minmax(0, 1fr); gap: 14px; align-items: start; }
  .day-column { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
  .day-panel { padding: 16px; display: flex; flex-direction: column; gap: 12px; }
  .panel-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; }

  .bk-row, .up-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-wrap: wrap; }
  .bk-main { display: flex; flex-direction: column; gap: 3px; min-width: 0; flex: 1; }
  .bk-top { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .bk-time { font-family: var(--font-mono, monospace); font-size: 12px; color: var(--text-secondary); }
  .bk-title, .up-title { font-size: 13px; font-weight: 550; color: var(--text); }
  .up-title { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .bk-sub { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; font-size: 12px; color: var(--muted); }
  .bk-actions { display: flex; align-items: center; gap: 4px; }

  @media (max-width: 980px) {
    .agenda-split { grid-template-columns: 1fr; }
  }
</style>
