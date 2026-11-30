import type { AppIconName } from "../shell/app-icons";

export type CommandGroupId = "navigation" | "projects" | "actions";

export interface CommandPaletteItem {
  id: string;
  group: CommandGroupId;
  label: string;
  hint?: string;
  icon: AppIconName;
  shortcut?: string;
  keywords?: readonly string[];
  onSelect: () => void;
}

export interface CommandPaletteSection {
  id: CommandGroupId;
  label: string;
  items: CommandPaletteItem[];
}

const GROUP_LABELS: Record<CommandGroupId, string> = {
  navigation: "Navigation",
  projects: "Projets connectés",
  actions: "Actions rapides",
};

const GROUP_ORDER: readonly CommandGroupId[] = ["navigation", "projects", "actions"];

/**
 * Filtre les commandes de la palette selon la saisie utilisateur (libellé, indice, mots-clés).
 */
export function filterCommandItems(
  items: readonly CommandPaletteItem[],
  query: string,
): CommandPaletteItem[] {
  const normalized = query.trim().toLowerCase();
  if (!normalized) return [...items];

  return items.filter((item) => {
    const haystack = [item.label, item.hint ?? "", ...(item.keywords ?? [])]
      .join(" ")
      .toLowerCase();
    return haystack.includes(normalized);
  });
}

/**
 * Regroupe les commandes filtrées dans l'ordre canonique des sections.
 */
export function groupCommandItems(items: readonly CommandPaletteItem[]): CommandPaletteSection[] {
  const buckets = new Map<CommandGroupId, CommandPaletteItem[]>();

  for (const item of items) {
    const current = buckets.get(item.group) ?? [];
    current.push(item);
    buckets.set(item.group, current);
  }

  return GROUP_ORDER.flatMap((groupId) => {
    const entries = buckets.get(groupId);
    if (!entries || entries.length === 0) return [];
    return [{ id: groupId, label: GROUP_LABELS[groupId], items: entries }];
  });
}
