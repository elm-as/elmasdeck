import { moveKanbanTodo, stepTodoStage } from "./studio-kanban";
import { createEmptyProjectMeta, loadStudioData, saveProjectMeta } from "./studio-service";
import type { ProjectMeta, ProjectTodo, TodoPriority, TodoStage } from "./studio-types";

export interface QuickAddTodoInput {
  projectId: string;
  title: string;
  dueDate: string | null;
  priority?: TodoPriority;
  stage?: TodoStage;
}

/**
 * Reactive store for all project sheets (covers, notes, todos, Kanban stages, deadlines, media).
 */
export class StudioSession {
  projects = $state<Record<string, ProjectMeta>>({});

  #reportError: (message: string) => void;

  constructor(reportError: (message: string) => void) {
    this.#reportError = reportError;
  }

  async load(): Promise<void> {
    try {
      const data = await loadStudioData();
      this.projects = data.projects ?? {};
    } catch (err) {
      this.#reportError(err instanceof Error ? err.message : String(err));
    }
  }

  getMeta(projectId: string): ProjectMeta {
    return this.projects[projectId] ?? createEmptyProjectMeta();
  }

  async updateMeta(projectId: string, nextMeta: ProjectMeta): Promise<void> {
    this.projects = { ...this.projects, [projectId]: nextMeta };
    try {
      await saveProjectMeta(projectId, nextMeta);
    } catch (err) {
      this.#reportError(err instanceof Error ? err.message : String(err));
    }
  }

  async toggleTodo(projectId: string, todoId: string): Promise<void> {
    const current = this.getMeta(projectId);
    const todos: ProjectTodo[] = current.todos.map((item) => {
      if (item.id !== todoId) return item;
      const nextDone = !item.done;
      return { ...item, done: nextDone, stage: nextDone ? "done" : "todo" };
    });
    await this.updateMeta(projectId, { ...current, todos });
  }

  async addTodo(input: QuickAddTodoInput): Promise<void> {
    const cleaned = input.title.trim();
    if (!cleaned) return;
    const current = this.getMeta(input.projectId);
    const stage: TodoStage = input.stage ?? "todo";
    const created: ProjectTodo = {
      id: crypto.randomUUID(),
      title: cleaned,
      done: stage === "done",
      dueDate: input.dueDate || null,
      priority: input.priority ?? "normal",
      stage,
    };
    await this.updateMeta(input.projectId, { ...current, todos: [created, ...current.todos] });
  }

  async setTodoStage(projectId: string, todoId: string, targetStage: TodoStage): Promise<void> {
    const current = this.getMeta(projectId);
    const todos = moveKanbanTodo({ todos: current.todos, todoId, targetStage, targetIndex: 0 });
    await this.updateMeta(projectId, { ...current, todos });
  }

  async stepTodo(projectId: string, todoId: string, direction: -1 | 1): Promise<void> {
    const current = this.getMeta(projectId);
    const todos = stepTodoStage(current.todos, todoId, direction);
    await this.updateMeta(projectId, { ...current, todos });
  }

  async setTodoDate(projectId: string, todoId: string, dueDate: string | null): Promise<void> {
    const current = this.getMeta(projectId);
    const todos = current.todos.map((t) => (t.id === todoId ? { ...t, dueDate } : t));
    await this.updateMeta(projectId, { ...current, todos });
  }

  async removeTodo(projectId: string, todoId: string): Promise<void> {
    const current = this.getMeta(projectId);
    const todos = current.todos.filter((t) => t.id !== todoId);
    await this.updateMeta(projectId, { ...current, todos });
  }
}
