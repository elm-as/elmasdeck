import type {
  CreateDocPageInput,
  DocPageDetail,
  DocPageSummary,
  SaveDocBlocksInput,
  UpdateDocPageInput,
} from "./generated-types";
import {
  createDocPage,
  deleteDocPage,
  getDocPage,
  listDocPages,
  saveDocBlocks,
  updateDocPage,
} from "./doc-service";

/**
 * État réactif Svelte 5 du module AppFlowy Docs (pages hiérarchiques et blocs).
 */
export class DocsSession {
  pages = $state<DocPageSummary[]>([]);
  activePage = $state<DocPageDetail | null>(null);
  isLoading = $state(false);
  isSaving = $state(false);
  error = $state<string | null>(null);

  pageCount = $derived(this.pages.length);

  async refresh(projectKey?: string): Promise<void> {
    this.isLoading = true;
    this.error = null;
    try {
      const nextPages = await listDocPages(projectKey);
      this.pages = nextPages;
      const currentId = this.activePage?.page.id;
      if (currentId && nextPages.some((p) => p.id === currentId)) {
        this.activePage = await getDocPage(currentId);
      } else if (nextPages.length > 0 && !currentId) {
        this.activePage = await getDocPage(nextPages[0].id);
      } else if (currentId && !nextPages.some((p) => p.id === currentId)) {
        this.activePage = nextPages[0] ? await getDocPage(nextPages[0].id) : null;
      }
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.isLoading = false;
    }
  }

  async selectPage(pageId: string): Promise<void> {
    if (!pageId || this.activePage?.page.id === pageId) return;
    this.isLoading = true;
    this.error = null;
    try {
      this.activePage = await getDocPage(pageId);
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.isLoading = false;
    }
  }

  async createPage(input: CreateDocPageInput): Promise<DocPageDetail | null> {
    this.isSaving = true;
    this.error = null;
    try {
      const created = await createDocPage(input);
      this.activePage = created;
      this.pages = await listDocPages();
      return created;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isSaving = false;
    }
  }

  async updatePage(input: UpdateDocPageInput): Promise<DocPageSummary | null> {
    this.isSaving = true;
    this.error = null;
    try {
      const updated = await updateDocPage(input);
      this.pages = this.pages.map((p) => (p.id === updated.id ? updated : p));
      if (this.activePage?.page.id === updated.id) {
        this.activePage = { ...this.activePage, page: updated };
      }
      return updated;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isSaving = false;
    }
  }

  async saveBlocks(input: SaveDocBlocksInput): Promise<DocPageDetail | null> {
    this.isSaving = true;
    this.error = null;
    try {
      const detail = await saveDocBlocks(input);
      if (this.activePage?.page.id === detail.page.id) {
        this.activePage = detail;
      }
      this.pages = this.pages.map((p) => (p.id === detail.page.id ? detail.page : p));
      return detail;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isSaving = false;
    }
  }

  async deletePage(pageId: string): Promise<boolean> {
    this.isSaving = true;
    this.error = null;
    try {
      await deleteDocPage(pageId);
      const nextPages = await listDocPages();
      this.pages = nextPages;
      if (this.activePage?.page.id === pageId) {
        this.activePage = nextPages[0] ? await getDocPage(nextPages[0].id) : null;
      }
      return true;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      this.isSaving = false;
    }
  }
}
