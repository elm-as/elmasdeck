import type { DocBlockRecord } from "./generated-types";

export interface DocBlockDropTarget {
  blockId: string | null;
  edge: "before" | "after";
}

/**
 * Résout la ligne de bloc Doc visée sous le pointeur pour le réordonnancement par Pointer Events.
 * Ignore le bloc actuellement en cours de glissement et détermine l'insertion avant ou après.
 */
export function resolveDocBlockDropTarget(
  clientX: number,
  clientY: number,
  draggingId: string,
): DocBlockDropTarget {
  if (typeof document === "undefined") {
    return { blockId: null, edge: "before" };
  }

  const stack = document.elementsFromPoint(clientX, clientY);
  for (const el of stack) {
    const rowEl = el.closest("[data-doc-block]") as HTMLElement | null;
    const rawId = rowEl?.dataset.docBlock;
    if (!rawId || rawId === draggingId || !rowEl) continue;
    const rect = rowEl.getBoundingClientRect();
    const edge = clientY < rect.top + rect.height / 2 ? "before" : "after";
    return { blockId: rawId, edge };
  }

  return { blockId: null, edge: "before" };
}

export interface ReorderBlocksInput {
  blocks: readonly DocBlockRecord[];
  sourceId: string;
  targetId: string;
  edge: "before" | "after";
}

/**
 * Retourne une nouvelle liste de blocs réordonnée sans muter le tableau d'entrée.
 * Si `sourceId` ou `targetId` est introuvable ou identique, retourne une copie inchangée.
 */
export function reorderDocBlocks(input: ReorderBlocksInput): DocBlockRecord[] {
  const { blocks, sourceId, targetId, edge } = input;
  if (!sourceId || !targetId || sourceId === targetId) return [...blocks];

  const moving = blocks.find((b) => b.id === sourceId);
  if (!moving) return [...blocks];

  const remaining = blocks.filter((b) => b.id !== sourceId);
  const targetIndex = remaining.findIndex((b) => b.id === targetId);
  if (targetIndex < 0) return [...blocks];

  const insertIndex = edge === "after" ? targetIndex + 1 : targetIndex;
  remaining.splice(insertIndex, 0, moving);
  return remaining;
}

/**
 * Déplace un bloc d'un cran vers le haut (`-1`) ou le bas (`1`) sans muter le tableau source.
 */
export function shiftDocBlock(
  blocks: readonly DocBlockRecord[],
  blockId: string,
  direction: -1 | 1,
): DocBlockRecord[] {
  const index = blocks.findIndex((b) => b.id === blockId);
  const target = index + direction;
  if (index < 0 || target < 0 || target >= blocks.length) return [...blocks];
  const next = [...blocks];
  const [moved] = next.splice(index, 1);
  next.splice(target, 0, moved);
  return next;
}

