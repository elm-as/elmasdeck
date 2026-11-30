import type { IssueState } from "./generated-types";

export interface KanbanDropTarget {
  colState: IssueState | null;
  cardId: string | null;
  position: "before" | "after";
}

/**
 * Résout la colonne Kanban et la carte cible sous le pointeur sans dépendre du DnD HTML5 natif.
 * Retourne `colState`, `cardId` (hors carte déplacée) et la position d'insertion avant/après.
 */
export function resolveKanbanDropTarget(
  clientX: number,
  clientY: number,
  draggingId: string,
): KanbanDropTarget {
  if (typeof document === "undefined") {
    return { colState: null, cardId: null, position: "before" };
  }

  const stack = document.elementsFromPoint(clientX, clientY);
  let colState: IssueState | null = null;
  let cardId: string | null = null;
  let position: "before" | "after" = "before";

  for (const el of stack) {
    if (!colState) {
      const colEl = el.closest("[data-kanban-col]") as HTMLElement | null;
      const rawCol = colEl?.dataset.kanbanCol;
      if (rawCol) colState = rawCol as IssueState;
    }

    if (!cardId) {
      const cardEl = el.closest("[data-kanban-card]") as HTMLElement | null;
      const rawCard = cardEl?.dataset.kanbanCard;
      if (rawCard && rawCard !== draggingId && cardEl) {
        const rect = cardEl.getBoundingClientRect();
        position = clientY < rect.top + rect.height / 2 ? "before" : "after";
        cardId = rawCard;
      }
    }

    if (colState && cardId) break;
  }

  return { colState, cardId, position };
}
