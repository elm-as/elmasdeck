import type {
  CreateCycleInput,
  CreateIssueInput,
  CycleStatus,
  IssueCycleRecord,
  IssueRecord,
  IssueState,
  UpdateIssueInput,
} from "./generated-types";
import {
  createIssue,
  createIssueCycle,
  deleteIssue,
  deleteIssueCycle,
  listIssuesSnapshot,
  updateIssue,
  updateIssueCycleStatus,
} from "./issue-service";

/**
 * État réactif Svelte 5 du module Plane (Issues, Kanban, Cycles) stocké dans `workspace.sqlite`.
 */
export class IssuesSession {
  issues = $state<IssueRecord[]>([]);
  cycles = $state<IssueCycleRecord[]>([]);
  isLoading = $state(false);
  isMutating = $state(false);
  error = $state<string | null>(null);

  openCount = $derived(
    this.issues.filter((i) => i.state !== "done" && i.state !== "cancelled").length,
  );

  async refresh(projectKey?: string): Promise<void> {
    this.isLoading = true;
    this.error = null;
    try {
      const snap = await listIssuesSnapshot(projectKey);
      this.issues = snap.issues;
      this.cycles = snap.cycles;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.isLoading = false;
    }
  }

  async create(input: CreateIssueInput): Promise<IssueRecord | null> {
    this.isMutating = true;
    this.error = null;
    try {
      const created = await createIssue(input);
      this.issues = [created, ...this.issues];
      await this.refresh();
      return created;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isMutating = false;
    }
  }

  async update(input: UpdateIssueInput): Promise<IssueRecord | null> {
    this.isMutating = true;
    this.error = null;
    try {
      const updated = await updateIssue(input);
      this.issues = this.issues.map((item) => (item.id === updated.id ? updated : item));
      await this.refresh();
      return updated;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isMutating = false;
    }
  }

  async moveState(issueId: string, state: IssueState): Promise<void> {
    const previous = this.issues;
    this.issues = this.issues.map((item) => (item.id === issueId ? { ...item, state } : item));
    try {
      await updateIssue({
        id: issueId,
        title: null,
        description: null,
        state,
        priority: null,
        cycleId: null,
        clearCycle: null,
        labels: null,
        dueDate: null,
        clearDueDate: null,
        position: null,
      });
      await this.refresh();
    } catch (err) {
      this.issues = previous;
      this.error = err instanceof Error ? err.message : String(err);
    }
  }

  async remove(issueId: string): Promise<boolean> {
    this.isMutating = true;
    this.error = null;
    try {
      await deleteIssue(issueId);
      this.issues = this.issues.filter((item) => item.id !== issueId);
      await this.refresh();
      return true;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      this.isMutating = false;
    }
  }

  async createCycle(input: CreateCycleInput): Promise<IssueCycleRecord | null> {
    this.isMutating = true;
    this.error = null;
    try {
      const created = await createIssueCycle(input);
      this.cycles = [created, ...this.cycles];
      return created;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isMutating = false;
    }
  }

  async setCycleStatus(id: string, status: CycleStatus): Promise<void> {
    try {
      await updateIssueCycleStatus(id, status);
      this.cycles = this.cycles.map((c) => (c.id === id ? { ...c, status } : c));
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    }
  }

  async removeCycle(id: string): Promise<void> {
    try {
      await deleteIssueCycle(id);
      await this.refresh();
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    }
  }
}
