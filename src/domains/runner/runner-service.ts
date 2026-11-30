import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { IdeTarget, RunnerExitEvent, RunnerLogLine, RunningProcess } from "./runner-types";

export interface StartRunnerParams {
  projectId: string;
  projectPath: string;
  command: string;
}

/**
 * Starts a local dev server or command for a project via Rust.
 */
export async function startProjectRunner(params: StartRunnerParams): Promise<RunningProcess> {
  return invoke<RunningProcess>("start_project_runner", { request: params });
}

/**
 * Stops a running project's process tree.
 */
export async function stopProjectRunner(projectId: string): Promise<void> {
  await invoke("stop_project_runner", { projectId });
}

/**
 * Lists all currently running processes managed by ElmasDeck.
 */
export async function fetchRunningProjects(): Promise<RunningProcess[]> {
  if (!isTauri()) return [];
  return invoke<RunningProcess[]>("list_running_projects");
}

/**
 * Opens a local folder in Windows Explorer.
 */
export async function openProjectFolder(path: string): Promise<void> {
  await invoke("open_project_folder", { path });
}

/**
 * Opens a local folder in the selected code editor.
 */
export async function openProjectInIde(path: string, ide: IdeTarget): Promise<void> {
  await invoke("open_project_in_ide", { path, ide });
}

/**
 * Opens an external URL in the system default browser.
 */
export async function openExternalUrl(url: string): Promise<void> {
  await openUrl(url);
}

/**
 * Subscribes to live stdout/stderr log lines emitted by running projects.
 */
export async function subscribeRunnerLogs(
  onLog: (entry: RunnerLogLine) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen<{ projectId: string; stream: "stdout" | "stderr"; line: string; timestamp?: string }>(
    "runner-log",
    (event) => {
      onLog({
        ...event.payload,
        timestamp: event.payload.timestamp || new Date().toLocaleTimeString("fr-FR", { hour12: false }),
      });
    },
  );
}

/**
 * Subscribes to process exit events emitted when a runner terminates.
 */
export async function subscribeRunnerExit(
  onExit: (entry: RunnerExitEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen<RunnerExitEvent>("runner-exit", (event) => {
    onExit(event.payload);
  });
}
