<script lang="ts">
  import { toIsoDate } from "../calendar/calendar-meta";
  import type { BookingRecord } from "../calendar/generated-types";
  import Badge from "../design-system/Badge.svelte";
  import type { DocPageSummary } from "../docs/generated-types";
  import { formatFocusDurationMinutes } from "../focus/focus-meta";
  import type { FocusSummary } from "../focus/generated-types";
  import type { IssuePriority, IssueRecord } from "../issues/generated-types";
  import { getPriorityMeta } from "../issues/issue-meta";
  import AppIcon from "../shell/AppIcon.svelte";

  interface Props {
    issues: readonly IssueRecord[];
    docPages: readonly DocPageSummary[];
    bookings: readonly BookingRecord[];
    focusSummary?: FocusSummary;
    onOpenIssues: () => void;
    onOpenDoc: (pageId: string | null) => void;
    onOpenCalendar: () => void;
    onOpenFocus?: () => void;
  }

  let {
    issues,
    docPages,
    bookings,
    focusSummary,
    onOpenIssues,
    onOpenDoc,
    onOpenCalendar,
    onOpenFocus,
  }: Props = $props();

  const PRIO_RANK: Record<IssuePriority, number> = {
    urgent: 0,
    high: 1,
    medium: 2,
    low: 3,
    none: 4,
  };

  let openIssues = $derived.by(() =>
    issues
      .filter((i) => i.state !== "done" && i.state !== "cancelled")
      .slice()
      .sort((a, b) => PRIO_RANK[a.priority] - PRIO_RANK[b.priority])
      .slice(0, 4),
  );

  let recentDocs = $derived.by(() =>
    docPages
      .slice()
      .sort((a, b) => Number(b.isPinned) - Number(a.isPinned) || b.updatedAt.localeCompare(a.updatedAt))
      .slice(0, 4),
  );

  let upcomingBookings = $derived.by(() => {
    const todayIso = toIsoDate(new Date());
    return bookings
      .filter((b) => b.status !== "cancelled" && b.dateIso >= todayIso)
      .slice(0, 4);
  });
</script>

<div class="ws-strip">
  <div class="strip-head">
    <h2 class="strip-title">Mon Workspace</h2>
    <div class="strip-meta">
      {#if onOpenFocus}
        <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm focus-chip" onclick={onOpenFocus}>
          <AppIcon name="clock" size={12} />
          <span class="tabular-nums">
            {#if focusSummary && focusSummary.todayMinutes > 0}
              {formatFocusDurationMinutes(focusSummary.todayMinutes)} Focus · Série {focusSummary.streakDays} j
            {:else}
              Lancer Focus (Ctrl+Shift+F)
            {/if}
          </span>
        </button>
      {/if}
      <span class="strip-sub">Plane · AppFlowy · Cal.diy dans <span class="mono">workspace.sqlite</span></span>
    </div>
  </div>

  <div class="ds-grid">
    <article class="ds-col-4 ds-card ws-card">
      <div class="ws-card-head">
        <span class="ws-card-title">
          <AppIcon name="check-circle" size={14} />
          <span>Tâches ouvertes</span>
        </span>
        <Badge tone="neutral" size="sm">{issues.filter((i) => i.state !== "done" && i.state !== "cancelled").length}</Badge>
      </div>

      {#if openIssues.length === 0}
        <p class="ws-empty">Aucune tâche ouverte pour le moment.</p>
      {:else}
        <div class="ds-list-group">
          {#each openIssues as issue (issue.id)}
            {@const prio = getPriorityMeta(issue.priority)}
            <button type="button" class="ds-list-row ws-row" onclick={onOpenIssues}>
              <span class="ws-row-left">
                <span class="mono ws-code">{issue.identifier}</span>
                <span class="ws-label">{issue.title}</span>
              </span>
              <Badge tone={prio.tone} size="sm">{prio.label}</Badge>
            </button>
          {/each}
        </div>
      {/if}

      <div class="ws-card-foot">
        <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={onOpenIssues}>
          <span>Ouvrir Tâches</span>
          <AppIcon name="chevron-right" size={13} />
        </button>
      </div>
    </article>

    <article class="ds-col-4 ds-card ws-card">
      <div class="ws-card-head">
        <span class="ws-card-title">
          <AppIcon name="file-text" size={14} />
          <span>Docs & Wiki</span>
        </span>
        <Badge tone="neutral" size="sm">{docPages.length}</Badge>
      </div>

      {#if recentDocs.length === 0}
        <p class="ws-empty">Aucune page créée pour le moment.</p>
      {:else}
        <div class="ds-list-group">
          {#each recentDocs as page (page.id)}
            <button type="button" class="ds-list-row ws-row" onclick={() => onOpenDoc(page.id)}>
              <span class="ws-row-left">
                <AppIcon name={page.isPinned ? "pin" : "file-text"} size={12} />
                <span class="ws-label">{page.title}</span>
              </span>
              <span class="ws-meta tabular-nums">{page.blockCount} blocs</span>
            </button>
          {/each}
        </div>
      {/if}

      <div class="ws-card-foot">
        <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => onOpenDoc(null)}>
          <span>Ouvrir Docs</span>
          <AppIcon name="chevron-right" size={13} />
        </button>
      </div>
    </article>

    <article class="ds-col-4 ds-card ws-card">
      <div class="ws-card-head">
        <span class="ws-card-title">
          <AppIcon name="calendar" size={14} />
          <span>Agenda à venir</span>
        </span>
        <Badge tone="neutral" size="sm">{upcomingBookings.length}</Badge>
      </div>

      {#if upcomingBookings.length === 0}
        <p class="ws-empty">Aucun rendez-vous planifié à venir.</p>
      {:else}
        <div class="ds-list-group">
          {#each upcomingBookings as bk (bk.id)}
            <button type="button" class="ds-list-row ws-row" onclick={onOpenCalendar}>
              <span class="ws-row-left">
                <span class="mono ws-code tabular-nums">{bk.dateIso.slice(5)} · {bk.startTime}</span>
                <span class="ws-label">{bk.title}</span>
              </span>
              <span class="ws-meta">{bk.projectKey}</span>
            </button>
          {/each}
        </div>
      {/if}

      <div class="ws-card-foot">
        <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={onOpenCalendar}>
          <span>Ouvrir Agenda</span>
          <AppIcon name="chevron-right" size={13} />
        </button>
      </div>
    </article>
  </div>
</div>

<style>
  .ws-strip { display: flex; flex-direction: column; gap: 12px; }
  .strip-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .strip-meta { display: inline-flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .focus-chip { height: 26px; font-size: 11.5px; }
  .strip-title { margin: 0; font-size: 14px; font-weight: 600; color: var(--text); }
  .strip-sub { font-size: 12px; color: var(--muted); }
  .ws-card { display: flex; flex-direction: column; gap: 10px; padding: 14px 16px; }
  .ws-card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .ws-card-title { display: inline-flex; align-items: center; gap: 7px; font-size: 13px; font-weight: 600; color: var(--text); }
  .ws-empty { margin: 6px 0; font-size: 12px; color: var(--muted); }
  .ws-row { padding: 8px 10px; font-size: 12.5px; }
  .ws-row-left { display: flex; align-items: center; gap: 8px; min-width: 0; flex: 1; }
  .ws-code { font-size: 11px; color: var(--muted); flex-shrink: 0; }
  .ws-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text); font-weight: 500; }
  .ws-meta { font-size: 11px; color: var(--muted); flex-shrink: 0; }
  .ws-card-foot { margin-top: auto; padding-top: 2px; display: flex; justify-content: flex-end; }
</style>
