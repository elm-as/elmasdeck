import { formatFocusClock } from "./focus-meta";
import {
  deleteFocusSession,
  EMPTY_FOCUS_SUMMARY,
  fetchFocusSummary,
  logFocusSession,
} from "./focus-service";
import type {
  FocusSessionRecord,
  FocusSessionStatus,
  FocusSummary,
} from "./generated-types";

export interface StartFocusOptions {
  title?: string;
  projectKey?: string;
  issueId?: string | null;
  issueIdentifier?: string;
  presetMinutes?: number;
  openCockpit?: boolean;
}

/**
 * Contrôleur réactif Svelte 5 du Cockpit Deep Work Focus et du minuteur global.
 */
export class FocusSession {
  summary = $state<FocusSummary>(EMPTY_FOCUS_SUMMARY);
  isLoading = $state(false);
  isSaving = $state(false);
  error = $state<string | null>(null);

  isCockpitOpen = $state(false);
  isRunning = $state(false);
  isPaused = $state(false);
  presetMinutes = $state(25);
  totalSeconds = $state(25 * 60);
  remainingSeconds = $state(25 * 60);
  elapsedSeconds = $state(0);
  activeTitle = $state("");
  activeProjectKey = $state("Personnel");
  activeIssueId = $state<string | null>(null);
  activeIssueIdentifier = $state("");
  sessionNotes = $state("");
  startedAtIso = $state<string | null>(null);

  #tickTimer: ReturnType<typeof setInterval> | null = null;
  #lastTickMs = 0;

  isActive = $derived(this.isRunning || this.isPaused);
  progress = $derived(
    this.totalSeconds > 0
      ? Math.min(1, Math.max(0, 1 - this.remainingSeconds / this.totalSeconds))
      : 0,
  );
  clockLabel = $derived(formatFocusClock(this.remainingSeconds));
  activeTag = $derived(
    this.activeIssueIdentifier
      ? this.activeIssueIdentifier
      : this.activeTitle.trim() || this.activeProjectKey,
  );

  async refresh(): Promise<void> {
    this.isLoading = true;
    this.error = null;
    try {
      this.summary = await fetchFocusSummary();
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.isLoading = false;
    }
  }

  openCockpit(): void {
    this.isCockpitOpen = true;
  }

  closeCockpit(): void {
    this.isCockpitOpen = false;
  }

  selectPreset(minutes: number): void {
    if (this.isActive) return;
    const safe = Math.max(1, Math.round(minutes));
    this.presetMinutes = safe;
    this.totalSeconds = safe * 60;
    this.remainingSeconds = safe * 60;
    this.elapsedSeconds = 0;
  }

  bindContext(opts: StartFocusOptions): void {
    if (opts.projectKey) this.activeProjectKey = opts.projectKey;
    if (opts.title !== undefined) this.activeTitle = opts.title;
    if (opts.issueId !== undefined) this.activeIssueId = opts.issueId;
    if (opts.issueIdentifier !== undefined) this.activeIssueIdentifier = opts.issueIdentifier;
  }

  startSession(opts: StartFocusOptions = {}): void {
    this.#stopTicker();
    const mins = Math.max(1, Math.round(opts.presetMinutes ?? this.presetMinutes));
    this.presetMinutes = mins;
    this.totalSeconds = mins * 60;
    this.remainingSeconds = mins * 60;
    this.elapsedSeconds = 0;
    this.bindContext(opts);
    this.startedAtIso = new Date().toISOString();
    this.isRunning = true;
    this.isPaused = false;
    if (opts.openCockpit !== false) this.isCockpitOpen = true;
    this.#startTicker();
  }

  togglePause(): void {
    if (!this.isActive) {
      this.startSession({ openCockpit: this.isCockpitOpen });
      return;
    }
    if (this.isRunning) {
      this.isRunning = false;
      this.isPaused = true;
      this.#stopTicker();
      return;
    }
    this.isRunning = true;
    this.isPaused = false;
    this.#startTicker();
  }

  async finishAndLog(
    status: FocusSessionStatus = "completed",
  ): Promise<FocusSessionRecord | null> {
    this.#stopTicker();
    const duration = Math.max(1, this.elapsedSeconds || this.totalSeconds - this.remainingSeconds);
    const title = this.activeTitle.trim() || `Session ${this.activeProjectKey}`;
    this.isRunning = false;
    this.isPaused = false;
    this.isSaving = true;
    this.error = null;
    try {
      const saved = await logFocusSession({
        projectKey: this.activeProjectKey || "Personnel",
        issueId: this.activeIssueId,
        issueIdentifier: this.activeIssueIdentifier,
        title,
        presetMinutes: this.presetMinutes,
        elapsedSeconds: duration,
        status,
        notes: this.sessionNotes,
        startedAt: this.startedAtIso,
      });
      this.#resetIdleClock();
      await this.refresh();
      return saved;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isSaving = false;
    }
  }

  abandon(): void {
    this.#stopTicker();
    this.isRunning = false;
    this.isPaused = false;
    this.#resetIdleClock();
  }

  async removeSession(id: string): Promise<void> {
    try {
      await deleteFocusSession(id);
      await this.refresh();
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    }
  }

  destroy(): void {
    this.#stopTicker();
  }

  #resetIdleClock(): void {
    this.totalSeconds = this.presetMinutes * 60;
    this.remainingSeconds = this.presetMinutes * 60;
    this.elapsedSeconds = 0;
    this.sessionNotes = "";
    this.startedAtIso = null;
  }

  #startTicker(): void {
    this.#stopTicker();
    this.#lastTickMs = Date.now();
    this.#tickTimer = setInterval(() => this.#tick(), 1000);
  }

  #stopTicker(): void {
    if (!this.#tickTimer) return;
    clearInterval(this.#tickTimer);
    this.#tickTimer = null;
  }

  #tick(): void {
    if (!this.isRunning) return;
    const now = Date.now();
    const delta = Math.max(1, Math.floor((now - this.#lastTickMs) / 1000));
    this.#lastTickMs = now;
    this.elapsedSeconds += delta;
    this.remainingSeconds = Math.max(0, this.remainingSeconds - delta);
    if (this.remainingSeconds === 0) {
      void this.finishAndLog("completed");
    }
  }
}
