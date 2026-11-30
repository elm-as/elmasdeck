import {
  fetchRunningProjects,
  startProjectRunner,
  stopProjectRunner,
  subscribeRunnerExit,
  subscribeRunnerLogs,
  type StartRunnerParams,
} from "./runner-service";
import type { RunnerExitEvent, RunnerLogLine, RunningProcess } from "./runner-types";

// Older lines are dropped so a chatty dev server cannot grow memory without bound.
const MAX_LOG_LINES = 400;

/**
 * Owns local dev-server processes, their streamed logs and the console drawer visibility.
 */
export class RunnerSession {
  processes = $state<RunningProcess[]>([]);
  logsByProject = $state<Map<string, RunnerLogLine[]>>(new Map());
  focusedProjectId = $state<string | null>(null);
  isConsoleOpen = $state(false);

  #reportError: (message: string) => void;

  constructor(reportError: (message: string) => void) {
    this.#reportError = reportError;
  }

  /** Subscribes to backend log/exit events; returns the unsubscribe function. */
  async attach(): Promise<() => void> {
    const unlistenLog = await subscribeRunnerLogs((entry) => this.#appendLog(entry));
    const unlistenExit = await subscribeRunnerExit((event) => this.#handleExit(event));
    await this.refresh();
    return () => {
      unlistenLog();
      unlistenExit();
    };
  }

  async refresh(): Promise<void> {
    try {
      this.processes = await fetchRunningProjects();
    } catch (err) {
      this.#reportError(String(err));
    }
  }

  async start(params: StartRunnerParams): Promise<void> {
    try {
      const proc = await startProjectRunner(params);
      this.processes = [...this.processes.filter((p) => p.projectId !== proc.projectId), proc];
      this.focus(params.projectId);
    } catch (err) {
      this.#reportError(String(err));
    }
  }

  async stop(projectId: string): Promise<void> {
    try {
      await stopProjectRunner(projectId);
      this.processes = this.processes.filter((p) => p.projectId !== projectId);
    } catch (err) {
      this.#reportError(String(err));
    }
  }

  focus(projectId: string): void {
    this.focusedProjectId = projectId;
    this.isConsoleOpen = true;
  }

  clearLogs(projectId: string): void {
    const next = new Map(this.logsByProject);
    next.set(projectId, []);
    this.logsByProject = next;
  }

  #appendLog(entry: RunnerLogLine): void {
    const next = new Map(this.logsByProject);
    const previous = next.get(entry.projectId) ?? [];
    next.set(entry.projectId, [...previous, entry].slice(-MAX_LOG_LINES));
    this.logsByProject = next;
  }

  #handleExit(event: RunnerExitEvent): void {
    this.processes = this.processes.filter((p) => p.projectId !== event.projectId);
    this.#appendLog({
      projectId: event.projectId,
      stream: "stdout",
      line: `[Processus terminé, code ${event.code ?? "N/A"}]`,
      timestamp: new Date().toLocaleTimeString("fr-FR", { hour12: false }),
    });
  }
}
