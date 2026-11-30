import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  FocusSessionRecord,
  FocusSummary,
  LogFocusSessionInput,
} from "./generated-types";

export const EMPTY_FOCUS_SUMMARY: FocusSummary = {
  todayMinutes: 0,
  totalMinutes: 0,
  todaySessions: 0,
  streakDays: 0,
  recentSessions: [],
};

/**
 * Charge la synthèse quotidienne Deep Work Focus depuis `workspace.sqlite`.
 */
export async function fetchFocusSummary(): Promise<FocusSummary> {
  if (!isTauri()) return EMPTY_FOCUS_SUMMARY;
  return invoke<FocusSummary>("fetch_focus_summary");
}

/**
 * Persiste une session Deep Work Focus terminée ou interrompue.
 */
export async function logFocusSession(
  input: LogFocusSessionInput,
): Promise<FocusSessionRecord> {
  if (!isTauri()) {
    throw new Error("Enregistrement Focus disponible uniquement dans l'application desktop.");
  }
  return invoke<FocusSessionRecord>("log_focus_session", { input });
}

/**
 * Supprime définitivement une session Focus de l'historique local.
 */
export async function deleteFocusSession(id: string): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("delete_focus_session", { id });
}
