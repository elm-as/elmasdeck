// Généré automatiquement depuis src-tauri/src/docs via ts-rs. Ne pas éditer à la main.

export type DocBlockType = "paragraph" | "heading1" | "heading2" | "heading3" | "todo" | "bullet" | "callout" | "code" | "divider";

export type DocPageSummary = { id: string, parentId: string | null, projectKey: string, title: string, icon: string, isPinned: boolean, position: number, blockCount: number, createdAt: string, updatedAt: string, };

export type DocBlockRecord = { id: string, pageId: string, blockType: DocBlockType, content: string, checked: boolean, position: number, updatedAt: string, };

export type DocPageDetail = { page: DocPageSummary, blocks: Array<DocBlockRecord>, };

export type CreateDocPageInput = { parentId: string | null, projectKey: string, title: string, icon: string | null, };

export type UpdateDocPageInput = { id: string, title: string | null, projectKey: string | null, icon: string | null, isPinned: boolean | null, };

export type SaveDocBlockItem = { id: string | null, blockType: DocBlockType, content: string, checked: boolean, };

export type SaveDocBlocksInput = { pageId: string, blocks: Array<SaveDocBlockItem>, };
