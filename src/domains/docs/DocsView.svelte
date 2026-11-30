<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import DocBlockEditor from "./DocBlockEditor.svelte";
  import { DOC_TEMPLATES, type DocTemplateSpec } from "./doc-templates";
  import DocTreeSidebar from "./DocTreeSidebar.svelte";
  import type { DocsSession } from "./docs-session.svelte";
  import type { SaveDocBlocksInput, UpdateDocPageInput } from "./generated-types";

  interface Props {
    session: DocsSession;
    projectNames: readonly string[];
    toasts: ToastController;
    onPromoteTodo?: (input: { projectKey: string; content: string; docTitle: string }) => void;
  }

  let { session, projectNames, toasts, onPromoteTodo }: Props = $props();

  let projectFilter = $state("all");

  let projectOptions = $derived([
    "Personnel",
    ...new Set([
      ...projectNames,
      ...session.pages.map((p) => p.projectKey),
    ].filter((n) => n && n !== "Personnel")),
  ]);

  let targetProject = $derived(projectFilter === "all" ? "Personnel" : projectFilter);

  async function handleCreatePage(parentId: string | null): Promise<void> {
    const created = await session.createPage({
      parentId,
      projectKey: targetProject,
      title: parentId ? "Nouvelle sous-page" : "Nouvelle page",
      icon: "file-text",
    });
    if (created) {
      toasts.push({ tone: "ok", title: "Page créée", description: created.page.title });
    }
  }

  async function handleCreateFromTemplate(tpl: DocTemplateSpec): Promise<void> {
    const created = await session.createPage({
      parentId: null,
      projectKey: targetProject,
      title: tpl.title,
      icon: "file-text",
    });
    if (!created) return;
    await session.saveBlocks({ pageId: created.page.id, blocks: [...tpl.blocks] });
    toasts.push({ tone: "ok", title: `Modèle « ${tpl.label} » créé` });
  }

  async function handleUpdatePage(input: UpdateDocPageInput): Promise<void> {
    await session.updatePage(input);
  }

  async function handleSaveBlocks(input: SaveDocBlocksInput): Promise<void> {
    await session.saveBlocks(input);
  }

  async function handleDeletePage(pageId: string): Promise<void> {
    const ok = await session.deletePage(pageId);
    if (ok) {
      toasts.push({ tone: "neutral", title: "Page supprimée" });
    }
  }
</script>

<section class="docs-page">
  <header class="docs-head">
    <div>
      <div class="title-line">
        <h1>Docs & Wiki</h1>
        <Badge tone="neutral" size="sm">{session.pageCount} pages</Badge>
      </div>
      <p class="docs-sub">
        Notes structurées par blocs style AppFlowy persistées dans <span class="mono">workspace.sqlite</span>.
      </p>
    </div>

    <div class="head-controls">
      <select
        class="ds-select tpl-select"
        aria-label="Créer depuis un modèle"
        value=""
        onchange={(e) => {
          const id = (e.currentTarget as HTMLSelectElement).value;
          const tpl = DOC_TEMPLATES.find((t) => t.id === id);
          (e.currentTarget as HTMLSelectElement).value = "";
          if (tpl) void handleCreateFromTemplate(tpl);
        }}
      >
        <option value="">Modèle…</option>
        {#each DOC_TEMPLATES as tpl (tpl.id)}
          <option value={tpl.id}>{tpl.label}</option>
        {/each}
      </select>
      <button type="button" class="ds-btn ds-btn-primary ds-btn-sm" onclick={() => void handleCreatePage(null)}>
        <AppIcon name="plus" size={14} />
        <span>Nouvelle page</span>
      </button>
      <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => void session.refresh()}>
        <AppIcon name="refresh" size={14} />
        <span>Actualiser</span>
      </button>
    </div>
  </header>

  {#if session.error}
    <div class="err-box" role="alert">{session.error}</div>
  {/if}

  <div class="docs-workspace">
    <DocTreeSidebar
      pages={session.pages}
      activePageId={session.activePage?.page.id ?? null}
      {projectOptions}
      {projectFilter}
      onProjectFilterChange={(val) => (projectFilter = val)}
      onSelectPage={(id) => void session.selectPage(id)}
      onCreatePage={(parentId) => void handleCreatePage(parentId)}
    />

    {#if session.activePage}
      <DocBlockEditor
        detail={session.activePage}
        allPages={session.pages}
        {projectOptions}
        saving={session.isSaving}
        {toasts}
        onSelectPage={(id) => void session.selectPage(id)}
        onUpdatePage={handleUpdatePage}
        onSaveBlocks={handleSaveBlocks}
        onDeletePage={handleDeletePage}
        {onPromoteTodo}
      />
    {:else}
      <div class="empty-canvas">
        <div class="empty-inner">
          <EmptyState
            icon="file-text"
            title="Espace Docs & Wiki"
            description="Créez des documents hiérarchiques par blocs (titres, listes à cocher, encadrés, code) pour vos projets."
            actionLabel="Créer une page"
            onAction={() => void handleCreatePage(null)}
          />
          <div class="tpl-grid">
            {#each DOC_TEMPLATES as tpl (tpl.id)}
              <button type="button" class="ds-card-nested tpl-card" onclick={() => void handleCreateFromTemplate(tpl)}>
                <span class="tpl-title">{tpl.label}</span>
                <span class="tpl-sub">{tpl.summary}</span>
              </button>
            {/each}
          </div>
        </div>
      </div>
    {/if}
  </div>
</section>

<style>
  .docs-page { display: flex; flex-direction: column; gap: 14px; padding: 20px 24px 24px; height: 100%; min-height: 0; }
  .docs-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .title-line { display: flex; align-items: center; gap: 10px; }
  h1 { margin: 0; font-family: var(--font-heading, inherit); font-size: 21px; font-weight: 700; letter-spacing: -0.02em; color: var(--text); }
  .docs-sub { margin: 4px 0 0; font-size: 12.5px; color: var(--muted); }
  .mono { font-family: var(--font-mono, monospace); }
  .head-controls { display: flex; align-items: center; gap: 8px; }
  .err-box { padding: 10px 12px; border-radius: 8px; background: var(--danger-soft); border: 1px solid var(--danger); color: var(--danger-text); font-size: 12.5px; }
  .docs-workspace { display: flex; gap: 14px; flex: 1; min-height: 0; }
  .empty-canvas { flex: 1; min-width: 0; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; display: flex; align-items: center; justify-content: center; padding: 24px; }
  .empty-inner { display: flex; flex-direction: column; align-items: center; gap: 16px; max-width: 620px; width: 100%; }
  .tpl-select { height: 28px; font-size: 12px; }
  .tpl-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; width: 100%; }
  .tpl-card { display: flex; flex-direction: column; align-items: flex-start; gap: 4px; text-align: left; cursor: pointer; transition: border-color var(--transition-fast), background-color var(--transition-fast); }
  .tpl-card:hover { border-color: var(--border-strong); background: var(--bg-hover); }
  .tpl-title { font-size: 12.5px; font-weight: 600; color: var(--text); }
  .tpl-sub { font-size: 11.5px; color: var(--muted); }

  @media (max-width: 900px) {
    .docs-workspace { flex-direction: column; }
  }
</style>
