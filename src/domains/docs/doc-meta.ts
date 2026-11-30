import type { AppIconName } from "../shell/app-icons";
import type { DocBlockRecord, DocBlockType, DocPageSummary } from "./generated-types";

export interface DocBlockTypeMeta {
  id: DocBlockType;
  label: string;
  hint: string;
  slashKey: string;
  icon: AppIconName;
}

export interface DocTreeNode {
  page: DocPageSummary;
  children: DocTreeNode[];
}

export const DOC_BLOCK_TYPES: readonly DocBlockTypeMeta[] = [
  { id: "paragraph", label: "Paragraphe", hint: "Texte standard", slashKey: "p texte", icon: "file-text" },
  { id: "heading1", label: "Titre 1", hint: "Grande section", slashKey: "h1 titre", icon: "grid" },
  { id: "heading2", label: "Titre 2", hint: "Sous-section", slashKey: "h2 sous-titre", icon: "grid" },
  { id: "heading3", label: "Titre 3", hint: "Intertitre", slashKey: "h3 section", icon: "grid" },
  { id: "todo", label: "Liste à cocher", hint: "Tâche actionnable", slashKey: "todo tache check", icon: "check-circle" },
  { id: "bullet", label: "Liste à puces", hint: "Point clé", slashKey: "ul puce liste", icon: "list" },
  { id: "callout", label: "Encadré", hint: "Note ou règle importante", slashKey: "callout note info", icon: "info" },
  { id: "code", label: "Bloc de code", hint: "SQL, commande ou extrait", slashKey: "code sql cmd", icon: "code" },
  { id: "divider", label: "Séparateur", hint: "Ligne horizontale", slashKey: "hr ligne sep", icon: "minimize" },
];

/**
 * Retourne les métadonnées d'un type de bloc avec repli sur `paragraph`.
 */
export function getDocBlockMeta(blockType: DocBlockType): DocBlockTypeMeta {
  return DOC_BLOCK_TYPES.find((item) => item.id === blockType) ?? DOC_BLOCK_TYPES[0];
}

/**
 * Filtre les pages documentaires par projet et recherche texte.
 */
export function filterDocPages(
  pages: readonly DocPageSummary[],
  filter: { projectKey: string; search: string },
): DocPageSummary[] {
  const query = filter.search.trim().toLowerCase();
  return pages.filter((page) => {
    if (filter.projectKey !== "all" && page.projectKey !== filter.projectKey) return false;
    if (!query) return true;
    return `${page.title} ${page.projectKey}`.toLowerCase().includes(query);
  });
}

/**
 * Construit une arborescence hiérarchique sans modifier la liste source.
 */
export function buildDocTree(pages: readonly DocPageSummary[]): DocTreeNode[] {
  const byId = new Map<string, DocTreeNode>();
  for (const page of pages) {
    byId.set(page.id, { page, children: [] });
  }

  const roots: DocTreeNode[] = [];
  for (const page of pages) {
    const node = byId.get(page.id);
    if (!node) continue;
    const parent = page.parentId ? byId.get(page.parentId) : undefined;
    if (parent && parent.page.id !== page.id) {
      parent.children.push(node);
    } else {
      roots.push(node);
    }
  }
  return roots;
}

/**
 * Reconstruit le fil d'Ariane d'une page en protégeant contre tout cycle.
 */
export function getPageBreadcrumb(
  pages: readonly DocPageSummary[],
  pageId: string,
): DocPageSummary[] {
  const byId = new Map(pages.map((p) => [p.id, p]));
  const chain: DocPageSummary[] = [];
  const visited = new Set<string>();
  let current = byId.get(pageId);

  while (current && !visited.has(current.id)) {
    visited.add(current.id);
    chain.unshift(current);
    current = current.parentId ? byId.get(current.parentId) : undefined;
  }
  return chain;
}

/**
 * Crée un bloc brouillon côté client avec identifiant unique temporaire.
 */
export function createDraftBlock(
  pageId: string,
  blockType: DocBlockType = "paragraph",
  position = 0,
): DocBlockRecord {
  const uid =
    typeof crypto !== "undefined" && typeof crypto.randomUUID === "function"
      ? crypto.randomUUID()
      : `draft-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;

  return {
    id: uid,
    pageId,
    blockType,
    content: "",
    checked: false,
    position,
    updatedAt: new Date().toISOString(),
  };
}

function formatBlockMarkdown(block: DocBlockRecord): string {
  switch (block.blockType) {
    case "heading1":
      return `# ${block.content}`;
    case "heading2":
      return `## ${block.content}`;
    case "heading3":
      return `### ${block.content}`;
    case "todo":
      return `- [${block.checked ? "x" : " "}] ${block.content}`;
    case "bullet":
      return `- ${block.content}`;
    case "callout":
      return `> ${block.content}`;
    case "code":
      return `\`\`\`\n${block.content}\n\`\`\``;
    case "divider":
      return "---";
    default:
      return block.content;
  }
}

/**
 * Sérialise une page et ses blocs au format Markdown propre pour export rapide.
 */
export function blocksToMarkdown(title: string, blocks: readonly DocBlockRecord[]): string {
  const lines = [`# ${title.trim() || "Sans titre"}`, ""];
  for (const block of blocks) {
    lines.push(formatBlockMarkdown(block));
  }
  return lines.join("\n").trim();
}
