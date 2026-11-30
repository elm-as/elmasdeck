import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  CreateCycleInput,
  CreateIssueInput,
  CycleStatus,
  IssueCycleRecord,
  IssueRecord,
  IssueWorkspaceSnapshot,
  UpdateIssueInput,
} from "./generated-types";

const EMPTY_SNAPSHOT: IssueWorkspaceSnapshot = { issues: [], cycles: [] };

/**
 * Charge les issues et cycles persistés dans `workspace.sqlite`.
 */
export async function listIssuesSnapshot(projectKey?: string): Promise<IssueWorkspaceSnapshot> {
  if (!isTauri()) return EMPTY_SNAPSHOT;
  return invoke<IssueWorkspaceSnapshot>("list_issues_snapshot", {
    projectKey: projectKey ?? null,
  });
}

/**
 * Crée une nouvelle tâche locale avec identifiant séquentiel (`DAL-1`, `ELM-2`…).
 */
export async function createIssue(input: CreateIssueInput): Promise<IssueRecord> {
  if (!isTauri()) {
    throw new Error("Création d'issue disponible uniquement dans l'application desktop.");
  }
  return invoke<IssueRecord>("create_issue", { input });
}

/**
 * Met à jour les champs d'une issue existante dans `workspace.sqlite`.
 */
export async function updateIssue(input: UpdateIssueInput): Promise<IssueRecord> {
  if (!isTauri()) {
    throw new Error("Mise à jour d'issue disponible uniquement dans l'application desktop.");
  }
  return invoke<IssueRecord>("update_issue", { input });
}

/**
 * Supprime définitivement une issue locale.
 */
export async function deleteIssue(id: string): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("delete_issue", { id });
}

/**
 * Crée un cycle (sprint) rattaché à un projet.
 */
export async function createIssueCycle(input: CreateCycleInput): Promise<IssueCycleRecord> {
  if (!isTauri()) {
    throw new Error("Création de cycle disponible uniquement dans l'application desktop.");
  }
  return invoke<IssueCycleRecord>("create_issue_cycle", { input });
}

/**
 * Modifie le statut d'un cycle (`draft`, `active`, `completed`).
 */
export async function updateIssueCycleStatus(id: string, status: CycleStatus): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("update_issue_cycle_status", { id, status });
}

/**
 * Supprime un cycle tout en conservant ses issues (`cycle_id = NULL`).
 */
export async function deleteIssueCycle(id: string): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("delete_issue_cycle", { id });
}
