import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  CreateDocPageInput,
  DocPageDetail,
  DocPageSummary,
  SaveDocBlocksInput,
  UpdateDocPageInput,
} from "./generated-types";

/**
 * Liste les pages documentaires stockées dans `workspace.sqlite`.
 */
export async function listDocPages(projectKey?: string): Promise<DocPageSummary[]> {
  if (!isTauri()) return [];
  return invoke<DocPageSummary[]>("list_doc_pages", {
    projectKey: projectKey ?? null,
  });
}

/**
 * Charge le détail complet et les blocs d'une page documentaire.
 */
export async function getDocPage(pageId: string): Promise<DocPageDetail | null> {
  if (!isTauri()) return null;
  return invoke<DocPageDetail>("get_doc_page", { pageId });
}

/**
 * Crée une nouvelle page documentaire dans `workspace.sqlite`.
 */
export async function createDocPage(input: CreateDocPageInput): Promise<DocPageDetail> {
  if (!isTauri()) {
    throw new Error("Création de page disponible uniquement dans l'application desktop.");
  }
  return invoke<DocPageDetail>("create_doc_page", { input });
}

/**
 * Met à jour les métadonnées d'une page documentaire.
 */
export async function updateDocPage(input: UpdateDocPageInput): Promise<DocPageSummary> {
  if (!isTauri()) {
    throw new Error("Mise à jour de page disponible uniquement dans l'application desktop.");
  }
  return invoke<DocPageSummary>("update_doc_page", { input });
}

/**
 * Enregistre atomiquement l'ordre et le contenu des blocs d'une page.
 */
export async function saveDocBlocks(input: SaveDocBlocksInput): Promise<DocPageDetail> {
  if (!isTauri()) {
    throw new Error("Sauvegarde des blocs disponible uniquement dans l'application desktop.");
  }
  return invoke<DocPageDetail>("save_doc_blocks", { input });
}

/**
 * Supprime définitivement une page documentaire et ses sous-pages.
 */
export async function deleteDocPage(pageId: string): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("delete_doc_page", { pageId });
}
