// Généré automatiquement depuis src-tauri/src/issues via ts-rs. Ne pas éditer à la main.

export type IssueState = "backlog" | "todo" | "inProgress" | "inReview" | "done" | "cancelled";

export type IssuePriority = "urgent" | "high" | "medium" | "low" | "none";

export type CycleStatus = "draft" | "active" | "completed";

export type IssueRecord = { id: string, seqNum: number, identifier: string, projectKey: string, title: string, description: string, state: IssueState, priority: IssuePriority, cycleId: string | null, labels: Array<string>, dueDate: string | null, position: number, createdAt: string, updatedAt: string, };

export type IssueCycleRecord = { id: string, name: string, goal: string, projectKey: string, status: CycleStatus, startDate: string, endDate: string, totalIssues: number, completedIssues: number, createdAt: string, };

export type CreateIssueInput = { projectKey: string, title: string, description: string | null, state: IssueState | null, priority: IssuePriority | null, cycleId: string | null, labels: Array<string> | null, dueDate: string | null, };

export type UpdateIssueInput = { id: string, title: string | null, description: string | null, state: IssueState | null, priority: IssuePriority | null, cycleId: string | null, clearCycle: boolean | null, labels: Array<string> | null, dueDate: string | null, clearDueDate: boolean | null, position: number | null, };

export type CreateCycleInput = { name: string, goal: string | null, projectKey: string, startDate: string, endDate: string, };

export type IssueWorkspaceSnapshot = { issues: Array<IssueRecord>, cycles: Array<IssueCycleRecord>, };
