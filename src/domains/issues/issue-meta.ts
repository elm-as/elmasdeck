import type { DesignBadgeTone } from "../design-system/Badge.svelte";
import type { CycleStatus, IssuePriority, IssueRecord, IssueState } from "./generated-types";

export interface StateMeta {
  id: IssueState;
  label: string;
  tone: DesignBadgeTone;
}

export interface PriorityMeta {
  id: IssuePriority;
  label: string;
  tone: DesignBadgeTone;
}

export const BOARD_STATES: readonly StateMeta[] = [
  { id: "backlog", label: "Backlog", tone: "neutral" },
  { id: "todo", label: "À faire", tone: "accent" },
  { id: "inProgress", label: "En cours", tone: "warn" },
  { id: "inReview", label: "En revue", tone: "accent" },
  { id: "done", label: "Terminé", tone: "ok" },
];

export const ALL_ISSUE_STATES: readonly StateMeta[] = [
  ...BOARD_STATES,
  { id: "cancelled", label: "Annulé", tone: "danger" },
];

export const ISSUE_PRIORITIES: readonly PriorityMeta[] = [
  { id: "urgent", label: "Urgente", tone: "danger" },
  { id: "high", label: "Haute", tone: "warn" },
  { id: "medium", label: "Moyenne", tone: "accent" },
  { id: "low", label: "Basse", tone: "neutral" },
  { id: "none", label: "Aucune", tone: "neutral" },
];

export const CYCLE_STATUS_META: Record<CycleStatus, { label: string; tone: DesignBadgeTone }> = {
  draft: { label: "Brouillon", tone: "neutral" },
  active: { label: "Actif", tone: "ok" },
  completed: { label: "Terminé", tone: "accent" },
};

export interface IssueFilterCriteria {
  projectKey: string;
  priority: IssuePriority | "all";
  cycleId: string;
  search: string;
}

/**
 * Retourne les métadonnées d'affichage d'une priorité d'issue.
 */
export function getPriorityMeta(priority: IssuePriority): PriorityMeta {
  return ISSUE_PRIORITIES.find((p) => p.id === priority) ?? ISSUE_PRIORITIES[2];
}

/**
 * Retourne les métadonnées d'affichage d'un état d'issue.
 */
export function getStateMeta(state: IssueState): StateMeta {
  return ALL_ISSUE_STATES.find((s) => s.id === state) ?? ALL_ISSUE_STATES[1];
}

/**
 * Filtre purement les issues selon le projet, la priorité, le cycle et une recherche textuelle.
 */
export function filterIssues(
  issues: readonly IssueRecord[],
  criteria: IssueFilterCriteria,
): IssueRecord[] {
  const q = criteria.search.trim().toLowerCase();
  return issues.filter((issue) => {
    if (criteria.projectKey !== "all" && issue.projectKey !== criteria.projectKey) return false;
    if (criteria.priority !== "all" && issue.priority !== criteria.priority) return false;
    if (criteria.cycleId !== "all" && issue.cycleId !== criteria.cycleId) return false;
    if (!q) return true;
    const hay = `${issue.identifier} ${issue.title} ${issue.projectKey} ${issue.labels.join(" ")}`.toLowerCase();
    return hay.includes(q);
  });
}

/**
 * Regroupe les issues par colonne Kanban dans l'ordre du workflow Plane.
 */
export function groupIssuesByState(
  issues: readonly IssueRecord[],
): Record<IssueState, IssueRecord[]> {
  const grouped: Record<IssueState, IssueRecord[]> = {
    backlog: [],
    todo: [],
    inProgress: [],
    inReview: [],
    done: [],
    cancelled: [],
  };
  for (const issue of issues) {
    grouped[issue.state].push(issue);
  }
  return grouped;
}
