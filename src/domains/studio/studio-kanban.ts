import type { ProjectTodo, TodoStage } from "./studio-types";

export interface KanbanColumnMeta {
  id: TodoStage;
  label: string;
  dotClass: string;
}

export interface MoveKanbanTodoOptions {
  todos: readonly ProjectTodo[];
  todoId: string;
  targetStage: TodoStage;
  targetIndex: number;
}

export const KANBAN_COLUMNS: readonly KanbanColumnMeta[] = [
  { id: "todo", label: "À faire", dotClass: "dot-idle" },
  { id: "in_progress", label: "En cours", dotClass: "dot-info" },
  { id: "review", label: "En revue", dotClass: "dot-warn" },
  { id: "done", label: "Terminé", dotClass: "dot-ok" },
];

const STAGE_ORDER: readonly TodoStage[] = ["todo", "in_progress", "review", "done"];

/**
 * Resolves the effective Kanban column of a task while remaining backwards-compatible with legacy todos.
 */
export function resolveTodoStage(todo: ProjectTodo): TodoStage {
  if (todo.done) return "done";
  if (todo.stage === "in_progress" || todo.stage === "review" || todo.stage === "todo") {
    return todo.stage;
  }
  return "todo";
}

/**
 * Groups project tasks into the 4 Kanban columns while preserving user-defined card order.
 */
export function groupTodosByStage(todos: readonly ProjectTodo[]): Record<TodoStage, ProjectTodo[]> {
  const grouped: Record<TodoStage, ProjectTodo[]> = {
    todo: [],
    in_progress: [],
    review: [],
    done: [],
  };
  for (const item of todos) {
    grouped[resolveTodoStage(item)].push(item);
  }
  return grouped;
}

/**
 * Moves a task card to a target Kanban column and vertical slot index, syncing its `done` flag.
 */
export function moveKanbanTodo(options: MoveKanbanTodoOptions): ProjectTodo[] {
  const { todos, todoId, targetStage, targetIndex } = options;
  const source = todos.find((t) => t.id === todoId);
  if (!source) return [...todos];

  const grouped = groupTodosByStage(todos.filter((t) => t.id !== todoId));
  const updatedCard: ProjectTodo = {
    ...source,
    stage: targetStage,
    done: targetStage === "done",
  };

  const destList = grouped[targetStage];
  const clampedIdx = Math.max(0, Math.min(destList.length, targetIndex));
  destList.splice(clampedIdx, 0, updatedCard);

  return STAGE_ORDER.flatMap((stage) => grouped[stage]);
}

/**
 * Steps a task one Kanban column left (-1) or right (+1) for keyboard and quick-action accessibility.
 */
export function stepTodoStage(
  todos: readonly ProjectTodo[],
  todoId: string,
  direction: -1 | 1,
): ProjectTodo[] {
  const target = todos.find((t) => t.id === todoId);
  if (!target) return [...todos];
  const currentIdx = STAGE_ORDER.indexOf(resolveTodoStage(target));
  const nextIdx = Math.max(0, Math.min(STAGE_ORDER.length - 1, currentIdx + direction));
  if (nextIdx === currentIdx) return [...todos];
  const nextStage = STAGE_ORDER[nextIdx];
  return moveKanbanTodo({
    todos,
    todoId,
    targetStage: nextStage,
    targetIndex: 0,
  });
}

/**
 * Moves a task up (-1) or down (+1) within its current Kanban column.
 */
export function reorderWithinStage(
  todos: readonly ProjectTodo[],
  todoId: string,
  delta: -1 | 1,
): ProjectTodo[] {
  const target = todos.find((t) => t.id === todoId);
  if (!target) return [...todos];
  const stage = resolveTodoStage(target);
  const col = groupTodosByStage(todos)[stage];
  const currentIdx = col.findIndex((t) => t.id === todoId);
  const nextIdx = currentIdx + delta;
  if (currentIdx < 0 || nextIdx < 0 || nextIdx >= col.length) return [...todos];
  return moveKanbanTodo({
    todos,
    todoId,
    targetStage: stage,
    targetIndex: nextIdx,
  });
}
