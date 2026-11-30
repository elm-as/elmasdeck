<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import { formatAbidjanDate } from "../design-system/formatters";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { IssueRecord } from "../issues/generated-types";
  import type { AudioLevels } from "../media/audio-levels-session.svelte";
  import type { MediaAction } from "../media/media-service";
  import type { NowPlayingDisplay } from "../media/now-playing-display";
  import AppIcon from "../shell/AppIcon.svelte";
  import {
    computeRingDashOffset,
    FOCUS_PRESETS,
    formatFocusDurationMinutes,
  } from "./focus-meta";
  import type { FocusSession } from "./focus-session.svelte";

  interface Props {
    session: FocusSession;
    issues: readonly IssueRecord[];
    nowPlaying: NowPlayingDisplay;
    audioLevels: AudioLevels;
    hasAudioSignal: boolean;
    toasts: ToastController;
    onMediaAction: (action: MediaAction) => void;
    onCompleteIssue?: (issueId: string) => Promise<void>;
    onAppendIssueNotes?: (issueId: string, notes: string) => Promise<void>;
  }

  const RING_RADIUS = 88;
  const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS;

  let {
    session,
    issues,
    nowPlaying,
    audioLevels,
    hasAudioSignal,
    toasts,
    onMediaAction,
    onCompleteIssue,
    onAppendIssueNotes,
  }: Props = $props();

  let openIssues = $derived(
    issues.filter((i) => i.state !== "done" && i.state !== "cancelled"),
  );
  let dashOffset = $derived(computeRingDashOffset(session.progress, RING_CIRCUMFERENCE));
  let bars = $derived([
    audioLevels[0] * 0.78,
    audioLevels[0],
    audioLevels[1],
    audioLevels[2],
    audioLevels[2] * 0.78,
  ]);
  let completingIssue = $state(false);
  let appendingNotes = $state(false);

  function handleBindIssue(issueId: string): void {
    const found = openIssues.find((i) => i.id === issueId) ?? null;
    if (!found) {
      session.bindContext({ issueId: null, issueIdentifier: "", projectKey: "Personnel" });
      return;
    }
    session.bindContext({
      issueId: found.id,
      issueIdentifier: found.identifier,
      projectKey: found.projectKey,
      title: found.title,
    });
  }

  async function handleFinishAndToast(): Promise<void> {
    const status = session.remainingSeconds === 0 ? "completed" : "interrupted";
    const logged = await session.finishAndLog(status);
    if (!logged) return;
    const mins = Math.max(1, Math.round(logged.elapsedSeconds / 60));
    toasts.push({
      tone: "ok",
      title: "Session Focus enregistrée",
      description: `${logged.title} · ${formatFocusDurationMinutes(mins)}`,
    });
  }

  async function handleCompleteLinkedIssue(): Promise<void> {
    if (!session.activeIssueId || !onCompleteIssue || completingIssue) return;
    completingIssue = true;
    try {
      await onCompleteIssue(session.activeIssueId);
      toasts.push({ tone: "ok", title: `${session.activeIssueIdentifier || "Tâche"} terminée` });
    } finally {
      completingIssue = false;
    }
  }

  async function handleAppendNotes(): Promise<void> {
    if (!session.activeIssueId || !session.sessionNotes.trim() || !onAppendIssueNotes || appendingNotes) return;
    appendingNotes = true;
    try {
      await onAppendIssueNotes(session.activeIssueId, session.sessionNotes.trim());
      toasts.push({ tone: "ok", title: `Notes ajoutées à ${session.activeIssueIdentifier}` });
    } finally {
      appendingNotes = false;
    }
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (!session.isCockpitOpen || event.key !== "Escape") return;
    event.preventDefault();
    session.closeCockpit();
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

{#if session.isCockpitOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="focus-backdrop" onclick={() => session.closeCockpit()}>
    <div
      class="focus-dialog popover-enter"
      role="dialog"
      aria-modal="true"
      aria-label="Cockpit Deep Work Focus"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
    >
      <header class="focus-head">
        <div class="head-left">
          <span class="focus-brand">
            <AppIcon name="clock" size={15} />
            <span>Cockpit Deep Work</span>
          </span>
          <Badge tone={session.isRunning ? "ok" : session.isPaused ? "warn" : "neutral"} dot size="sm">
            {session.isRunning ? "Session active" : session.isPaused ? "En pause" : "Prêt"}
          </Badge>
          {#if session.activeIssueIdentifier}
            <Badge tone="neutral" size="sm">{session.activeIssueIdentifier} · {session.activeProjectKey}</Badge>
          {/if}
        </div>

        <div class="head-right">
          <button
            type="button"
            class="fc-btn fc-btn-ghost"
            title="Réduire vers la barre supérieure (le minuteur reste actif)"
            onclick={() => session.closeCockpit()}
          >
            <AppIcon name="minimize" size={13} />
            <span>Réduire</span>
          </button>
        </div>
      </header>

      <div class="focus-grid">
        <section class="reactor-col">
          <div class="preset-strip" role="group" aria-label="Durée Focus">
            {#each FOCUS_PRESETS as preset (preset.id)}
              <button
                type="button"
                class="preset-pill"
                class:is-active={session.presetMinutes === preset.minutes}
                disabled={session.isActive}
                title={preset.subtitle}
                onclick={() => session.selectPreset(preset.minutes)}
              >
                {preset.label}
              </button>
            {/each}
          </div>

          <div class="ring-stage" class:is-running={session.isRunning}>
            <div class="ring-halo" aria-hidden="true"></div>
            <svg class="focus-ring" width="204" height="204" viewBox="0 0 204 204" aria-hidden="true">
              <circle class="ring-track" cx="102" cy="102" r={RING_RADIUS} />
              <circle
                class="ring-fill"
                cx="102"
                cy="102"
                r={RING_RADIUS}
                stroke-dasharray={RING_CIRCUMFERENCE}
                stroke-dashoffset={dashOffset}
              />
            </svg>
            <div class="ring-center">
              <span class="clock-digits tabular-nums">{session.clockLabel}</span>
              <span class="clock-sub">
                {session.isRunning ? "Concentration" : session.isPaused ? "Pause" : `${session.presetMinutes} min`}
              </span>
            </div>
          </div>

          <input
            type="text"
            class="intent-input"
            placeholder="Sur quoi tu avances maintenant ?"
            bind:value={session.activeTitle}
          />

          <div class="transport-row">
            <button
              type="button"
              class="fc-btn fc-btn-primary"
              onclick={() => (session.isActive ? session.togglePause() : session.startSession())}
            >
              <AppIcon name={session.isRunning ? "pause" : "play"} size={14} />
              <span>{session.isRunning ? "Pause" : session.isPaused ? "Reprendre" : "Démarrer"}</span>
            </button>

            {#if session.isActive || session.elapsedSeconds > 0}
              <button
                type="button"
                class="fc-btn fc-btn-subtle"
                disabled={session.isSaving}
                onclick={() => void handleFinishAndToast()}
              >
                <AppIcon name="check" size={14} />
                <span>Terminer & logger</span>
              </button>
              <button type="button" class="fc-btn fc-btn-ghost" onclick={() => session.abandon()}>
                Annuler
              </button>
            {/if}
          </div>

          <div class="spotify-deck">
            <div class="deck-track">
              <AppIcon name="spotify" size={15} />
              <div class="deck-copy">
                <span class="deck-title">{nowPlaying.active ? nowPlaying.title : "Audio système"}</span>
                <span class="deck-artist">{nowPlaying.active ? nowPlaying.artist || "En lecture" : "Prêt"}</span>
              </div>
              <div class="deck-eq" aria-hidden="true">
                {#each bars as val}
                  <span
                    class="eq-bar"
                    style={`height:${Math.max(4, Math.round((nowPlaying.isPlaying && hasAudioSignal ? val : nowPlaying.isPlaying ? 0.35 : 0.12) * 18))}px`}
                  ></span>
                {/each}
              </div>
            </div>
            <div class="deck-controls">
              <button type="button" class="deck-btn" aria-label="Piste précédente" onclick={() => onMediaAction("previous")}>
                <AppIcon name="prev" size={12} />
              </button>
              <button type="button" class="deck-btn" aria-label="Lecture / Pause" onclick={() => onMediaAction("play_pause")}>
                <AppIcon name={nowPlaying.isPlaying ? "pause" : "play"} size={12} />
              </button>
              <button type="button" class="deck-btn" aria-label="Piste suivante" onclick={() => onMediaAction("next")}>
                <AppIcon name="next" size={12} />
              </button>
            </div>
          </div>
        </section>

        <aside class="context-col">
          <div class="stats-bar tabular-nums">
            <div class="stat-pill">
              <span class="stat-k">Aujourd'hui</span>
              <span class="stat-v">{formatFocusDurationMinutes(session.summary.todayMinutes)}</span>
            </div>
            <div class="stat-pill">
              <span class="stat-k">Sessions</span>
              <span class="stat-v">{session.summary.todaySessions}</span>
            </div>
            <div class="stat-pill">
              <span class="stat-k">Série</span>
              <span class="stat-v">{session.summary.streakDays} j</span>
            </div>
          </div>

          <div class="ctx-block">
            <div class="ctx-label-row">
              <label for="fc-issue-sel">Tâche liée</label>
              {#if session.activeIssueId && onCompleteIssue}
                <button type="button" class="mini-link" disabled={completingIssue} onclick={() => void handleCompleteLinkedIssue()}>
                  <AppIcon name="check-circle" size={12} />
                  <span>Marquer terminée</span>
                </button>
              {/if}
            </div>
            <select
              id="fc-issue-sel"
              class="fc-select"
              value={session.activeIssueId ?? ""}
              onchange={(e) => handleBindIssue((e.currentTarget as HTMLSelectElement).value)}
            >
              <option value="">Session libre ({session.activeProjectKey})</option>
              {#each openIssues as iss (iss.id)}
                <option value={iss.id}>{iss.identifier} · {iss.title} ({iss.projectKey})</option>
              {/each}
            </select>
          </div>

          <div class="ctx-block">
            <div class="ctx-label-row">
              <label for="fc-notes">Notes de session</label>
              {#if session.activeIssueId && session.sessionNotes.trim() && onAppendIssueNotes}
                <button type="button" class="mini-link" disabled={appendingNotes} onclick={() => void handleAppendNotes()}>
                  <span>Ajouter à la tâche</span>
                </button>
              {/if}
            </div>
            <textarea
              id="fc-notes"
              class="fc-textarea"
              rows={4}
              placeholder="Décisions, blocages ou prochaines actions capturés pendant la session…"
              bind:value={session.sessionNotes}
            ></textarea>
          </div>

          <div class="history-box">
            <div class="ctx-label-row">
              <span class="hist-title">Historique récent</span>
              <span class="hist-total tabular-nums">Cumul : {formatFocusDurationMinutes(session.summary.totalMinutes)}</span>
            </div>

            {#if session.summary.recentSessions.length === 0}
              <p class="hist-empty">Aucune session enregistrée pour l'instant.</p>
            {:else}
              <div class="hist-list">
                {#each session.summary.recentSessions.slice(0, 6) as item (item.id)}
                  <div class="hist-row">
                    <div class="hist-main">
                      <span class="hist-name">{item.title}</span>
                      <span class="hist-meta tabular-nums">
                        {item.projectKey} · {formatFocusDurationMinutes(Math.max(1, Math.round(item.elapsedSeconds / 60)))} · {formatAbidjanDate(item.startedAt, "short")}
                      </span>
                    </div>
                    <button type="button" class="hist-del" aria-label="Supprimer session" onclick={() => void session.removeSession(item.id)}>
                      <AppIcon name="trash" size={12} />
                    </button>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </aside>
      </div>
    </div>
  </div>
{/if}

<style>
  .focus-backdrop { position: fixed; inset: 0; z-index: 900; background: rgba(7, 7, 9, 0.88); backdrop-filter: blur(8px); display: flex; align-items: center; justify-content: center; padding: 20px; }
  .focus-dialog { width: min(940px, 100%); max-height: 90vh; overflow-y: auto; background: #0c0c0e; color: #fafafa; border: 1px solid rgba(255, 255, 255, 0.14); border-radius: 14px; box-shadow: 0 30px 90px rgba(0, 0, 0, 0.72); display: flex; flex-direction: column; }
  .focus-head { padding: 14px 18px; border-bottom: 1px solid rgba(255, 255, 255, 0.08); display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .head-left { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .focus-brand { display: inline-flex; align-items: center; gap: 7px; font-size: 13.5px; font-weight: 650; }
  .focus-grid { display: grid; grid-template-columns: minmax(0, 1.05fr) minmax(0, 0.95fr); gap: 20px; padding: 20px; }
  .reactor-col { display: flex; flex-direction: column; align-items: center; gap: 16px; }
  .preset-strip { display: inline-flex; gap: 4px; padding: 3px; border-radius: 8px; border: 1px solid rgba(255, 255, 255, 0.1); background: #141418; }
  .preset-pill { border: none; background: transparent; color: #a1a1aa; border-radius: 6px; padding: 4px 11px; font-size: 12px; font-weight: 600; cursor: pointer; }
  .preset-pill.is-active { background: #fafafa; color: #09090b; }
  .preset-pill:disabled { opacity: 0.5; cursor: default; }
  .ring-stage { position: relative; width: 204px; height: 204px; display: flex; align-items: center; justify-content: center; }
  .ring-halo { position: absolute; inset: -16px; border-radius: 50%; background: radial-gradient(circle, rgba(255, 255, 255, 0.08) 0%, transparent 68%); opacity: 0; transition: opacity 320ms ease; pointer-events: none; }
  .ring-stage.is-running .ring-halo { opacity: 1; }
  .focus-ring { transform: rotate(-90deg); }
  .ring-track { fill: none; stroke: rgba(255, 255, 255, 0.1); stroke-width: 6; }
  .ring-fill { fill: none; stroke: #fafafa; stroke-width: 6; stroke-linecap: round; transition: stroke-dashoffset 280ms linear; }
  .ring-center { position: absolute; display: flex; flex-direction: column; align-items: center; gap: 4px; }
  .clock-digits { font-size: 40px; font-weight: 700; letter-spacing: -0.03em; line-height: 1; }
  .clock-sub { font-size: 11.5px; color: #a1a1aa; }
  .intent-input { width: 100%; height: 36px; padding: 0 12px; border-radius: 8px; border: 1px solid rgba(255, 255, 255, 0.12); background: #141418; color: #fafafa; font-size: 13px; text-align: center; outline: none; }
  .intent-input:focus { border-color: rgba(255, 255, 255, 0.36); }
  .transport-row { display: flex; align-items: center; justify-content: center; gap: 8px; flex-wrap: wrap; }
  .fc-btn { height: 32px; padding: 0 12px; border-radius: 8px; font-size: 12.5px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; gap: 6px; border: 1px solid transparent; }
  .fc-btn-primary { background: #fafafa; color: #09090b; }
  .fc-btn-subtle { background: #1c1c21; border-color: rgba(255, 255, 255, 0.14); color: #fafafa; }
  .fc-btn-ghost { background: transparent; border-color: rgba(255, 255, 255, 0.12); color: #d4d4d8; }
  .spotify-deck { width: 100%; padding: 10px 12px; border-radius: 10px; border: 1px solid rgba(255, 255, 255, 0.1); background: #141418; display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .deck-track { display: flex; align-items: center; gap: 9px; min-width: 0; flex: 1; color: #fafafa; }
  .deck-copy { display: flex; flex-direction: column; min-width: 0; flex: 1; }
  .deck-title { font-size: 12px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .deck-artist { font-size: 11px; color: #a1a1aa; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .deck-eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 18px; }
  .eq-bar { width: 2.5px; border-radius: 99px; background: #1db954; transition: height 110ms linear; }
  .deck-controls { display: inline-flex; align-items: center; gap: 4px; }
  .deck-btn { width: 26px; height: 26px; border-radius: 6px; border: 1px solid rgba(255, 255, 255, 0.12); background: #1c1c21; color: #fafafa; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
  .context-col { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
  .stats-bar { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .stat-pill { padding: 10px; border-radius: 9px; border: 1px solid rgba(255, 255, 255, 0.09); background: #141418; display: flex; flex-direction: column; gap: 2px; }
  .stat-k { font-size: 11px; color: #a1a1aa; }
  .stat-v { font-size: 16px; font-weight: 700; }
  .ctx-block { display: flex; flex-direction: column; gap: 6px; }
  .ctx-label-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 12px; color: #a1a1aa; }
  .mini-link { border: none; background: transparent; color: #fafafa; font-size: 11.5px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; gap: 4px; padding: 0; }
  .fc-select, .fc-textarea { width: 100%; border-radius: 8px; border: 1px solid rgba(255, 255, 255, 0.12); background: #141418; color: #fafafa; font-family: inherit; font-size: 12.5px; }
  .fc-select { height: 34px; padding: 0 10px; }
  .fc-textarea { padding: 9px 11px; resize: vertical; }
  .history-box { display: flex; flex-direction: column; gap: 8px; }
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
  @media (max-width: 820px) { .focus-grid { grid-template-columns: 1fr; } }
</style>
