<script lang="ts">
  import { onDestroy } from "svelte";
  import { flip } from "svelte/animate";
  import { formatAbidjanDate } from "../design-system/formatters";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import DocBlockRow from "./DocBlockRow.svelte";
  import DocEditorBar from "./DocEditorBar.svelte";
  import { reorderDocBlocks, resolveDocBlockDropTarget, shiftDocBlock } from "./doc-block-drag";
  import { blocksToMarkdown, createDraftBlock, getDocBlockMeta, getPageBreadcrumb } from "./doc-meta";
  import type {
    DocBlockRecord,
    DocBlockType,
    DocPageDetail,
    DocPageSummary,
    SaveDocBlocksInput,
    UpdateDocPageInput,
  } from "./generated-types";

  interface Props {
    detail: DocPageDetail;
    allPages: readonly DocPageSummary[];
    projectOptions: readonly string[];
    saving?: boolean;
    toasts: ToastController;
    onSelectPage: (pageId: string) => void;
    onUpdatePage: (input: UpdateDocPageInput) => Promise<void>;
    onSaveBlocks: (input: SaveDocBlocksInput) => Promise<void>;
    onDeletePage: (pageId: string) => Promise<void>;
    onPromoteTodo?: (input: { projectKey: string; content: string; docTitle: string }) => void;
  }

  let {
    detail,
    allPages,
    projectOptions,
    saving = false,
    toasts,
    onSelectPage,
    onUpdatePage,
    onSaveBlocks,
    onDeletePage,
    onPromoteTodo,
  }: Props = $props();

  let draftTitle = $state("");
  let draftBlocks = $state<DocBlockRecord[]>([]);
  let activeSlashBlockId = $state<string | null>(null);
  let isDirty = $state(false);
  let loadedPageId = $state("");
  let draggingBlockId = $state<string | null>(null);
  let pendingBlockId = $state<string | null>(null);
  let dragStartX = $state(0);
  let dragStartY = $state(0);
  let dragX = $state(0);
  let dragY = $state(0);
  let dropBlockId = $state<string | null>(null);
  let dropEdge = $state<"before" | "after">("before");
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  let draggingBlock = $derived(
    draggingBlockId ? draftBlocks.find((b) => b.id === draggingBlockId) ?? null : null,
  );

  const flipDuration = () =>
    typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
      ? 0
      : 170;

  let breadcrumb = $derived(getPageBreadcrumb(allPages, detail.page.id));

  $effect(() => {
    if (detail.page.id === loadedPageId) return;
    loadedPageId = detail.page.id;
    draftTitle = detail.page.title;
    draftBlocks = detail.blocks.length > 0 ? detail.blocks.map((b) => ({ ...b })) : [createDraftBlock(detail.page.id)];
    activeSlashBlockId = null;
    isDirty = false;
  });

  function scheduleBlocksSave(): void {
    isDirty = true;
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      void flushBlocks();
    }, 450);
  }

  async function flushBlocks(): Promise<void> {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    isDirty = false;
    await onSaveBlocks({
      pageId: detail.page.id,
      blocks: draftBlocks.map((b) => ({
        id: b.id.startsWith("draft-") ? null : b.id,
        blockType: b.blockType,
        content: b.content,
        checked: b.checked,
      })),
    });
  }

  function handleContentChange(blockId: string, content: string): void {
    draftBlocks = draftBlocks.map((b) => (b.id === blockId ? { ...b, content } : b));
    scheduleBlocksSave();
  }

  function handleTypeChange(blockId: string, blockType: DocBlockType): void {
    draftBlocks = draftBlocks.map((b) => (b.id === blockId ? { ...b, blockType } : b));
    void flushBlocks();
  }

  function handleToggleChecked(blockId: string, checked: boolean): void {
    draftBlocks = draftBlocks.map((b) => (b.id === blockId ? { ...b, checked } : b));
    void flushBlocks();
  }

  function handleMove(blockId: string, direction: -1 | 1): void {
    const next = shiftDocBlock(draftBlocks, blockId, direction);
    if (next.every((b, i) => b.id === draftBlocks[i]?.id)) return;
    draftBlocks = next;
    void flushBlocks();
  }

  function handleInsertBelow(blockId: string): void {
    const idx = draftBlocks.findIndex((b) => b.id === blockId);
    const fresh = createDraftBlock(detail.page.id, "paragraph", idx + 1);
    const next = [...draftBlocks];
    next.splice(idx + 1, 0, fresh);
    draftBlocks = next;
    void flushBlocks();
  }

  function handleDeleteBlock(blockId: string): void {
    if (draftBlocks.length <= 1) return;
    draftBlocks = draftBlocks.filter((b) => b.id !== blockId);
    if (activeSlashBlockId === blockId) activeSlashBlockId = null;
    void flushBlocks();
  }

  function resetBlockDrag(): void {
    pendingBlockId = null;
    draggingBlockId = null;
    dropBlockId = null;
    if (typeof document !== "undefined") {
      document.body.classList.remove("is-pointer-dragging");
    }
  }

  onDestroy(resetBlockDrag);

  function handleBlockPointerStart(blockId: string, event: PointerEvent): void {
    if (event.button !== 0) return;
    pendingBlockId = blockId;
    dragStartX = event.clientX;
    dragStartY = event.clientY;
    dragX = event.clientX;
    dragY = event.clientY;
  }

  function handleBlockPointerMove(event: PointerEvent): void {
    if (!pendingBlockId && !draggingBlockId) return;
    if (!draggingBlockId && pendingBlockId) {
      if (Math.hypot(event.clientX - dragStartX, event.clientY - dragStartY) < 4) return;
      draggingBlockId = pendingBlockId;
      document.body.classList.add("is-pointer-dragging");
    }
    if (!draggingBlockId) return;
    dragX = event.clientX;
    dragY = event.clientY;
    const target = resolveDocBlockDropTarget(event.clientX, event.clientY, draggingBlockId);
    dropBlockId = target.blockId;
    dropEdge = target.edge;
  }

  function handleBlockPointerUp(): void {
    if (!pendingBlockId && !draggingBlockId) return;
    const sourceId = draggingBlockId ?? "";
    const targetId = dropBlockId ?? "";
    const edge = dropEdge;
    resetBlockDrag();
    if (!sourceId || !targetId || sourceId === targetId) return;
    draftBlocks = reorderDocBlocks({ blocks: draftBlocks, sourceId, targetId, edge });
    void flushBlocks();
  }

  async function handleTitleBlur(): Promise<void> {
    const clean = draftTitle.trim();
    if (!clean || clean === detail.page.title) return;
    await onUpdatePage({ id: detail.page.id, title: clean, projectKey: null, icon: null, isPinned: null });
  }

  async function handleCopyMarkdown(): Promise<void> {
    try {
      await navigator.clipboard.writeText(blocksToMarkdown(draftTitle, draftBlocks));
      toasts.push({ tone: "ok", title: "Markdown copié", description: draftTitle });
    } catch {
      toasts.push({ tone: "warn", title: "Copie impossible" });
    }
  }
</script>

<svelte:window
  onpointermove={handleBlockPointerMove}
  onpointerup={handleBlockPointerUp}
  onpointercancel={resetBlockDrag}
/>

<div class="doc-canvas">
  <DocEditorBar
    page={detail.page}
    {breadcrumb}
    {projectOptions}
    {saving}
    {isDirty}
    {onSelectPage}
    {onUpdatePage}
    onCopyMarkdown={handleCopyMarkdown}
    {onDeletePage}
  />

  <div class="doc-sheet">
    <input
      type="text"
      class="doc-title-input"
      placeholder="Sans titre"
      bind:value={draftTitle}
      onblur={() => void handleTitleBlur()}
      onkeydown={(e) => e.key === "Enter" && (e.currentTarget as HTMLInputElement).blur()}
    />
    <p class="doc-meta-line tabular-nums">
      {draftBlocks.length} bloc(s) · mis à jour le {formatAbidjanDate(detail.page.updatedAt, "datetime")}
    </p>

    <div class="blocks-stack" role="list">
      {#each draftBlocks as block, idx (block.id)}
        <div class="block-slot" animate:flip={{ duration: flipDuration() }}>
          <DocBlockRow
            {block}
            isFirst={idx === 0}
            isLast={idx === draftBlocks.length - 1}
            canDelete={draftBlocks.length > 1}
            isSlashOpen={activeSlashBlockId === block.id}
            isDragging={draggingBlockId === block.id}
            dropEdge={dropBlockId === block.id ? dropEdge : null}
            onContentChange={handleContentChange}
            onTypeChange={handleTypeChange}
            onToggleChecked={handleToggleChecked}
            onMove={handleMove}
            onInsertBelow={handleInsertBelow}
            onDelete={handleDeleteBlock}
            onToggleSlash={(id) => (activeSlashBlockId = id)}
            onPointerStartBlock={handleBlockPointerStart}
            onPromoteTodo={onPromoteTodo
              ? (content) =>
                  onPromoteTodo({
                    projectKey: detail.page.projectKey,
                    content,
                    docTitle: draftTitle,
                  })
              : undefined}
          />
        </div>
      {/each}
    </div>

    <div class="sheet-footer">
      <button
        type="button"
        class="ds-btn ds-btn-subtle ds-btn-sm"
        onclick={() => handleInsertBelow(draftBlocks[draftBlocks.length - 1]?.id ?? "")}
      >
        <AppIcon name="plus" size={13} />
        <span>Ajouter un bloc</span>
      </button>
    </div>
  </div>
</div>

{#if draggingBlock}
  {@const dragMeta = getDocBlockMeta(draggingBlock.blockType)}
  <div
    class="block-drag-ghost"
    style={`left:${dragX + 12}px;top:${dragY - 14}px;`}
    aria-hidden="true"
  >
    <AppIcon name={dragMeta.icon} size={13} />
    <span class="ghost-text">{draggingBlock.content.trim() || dragMeta.label}</span>
  </div>
{/if}

<style>
  .doc-canvas { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 16px 20px; min-height: 0; }
  .doc-sheet { flex: 1; overflow-y: auto; max-width: 780px; width: 100%; margin: 0 auto; padding: 10px 6px 28px; display: flex; flex-direction: column; gap: 12px; }
  .doc-title-input { width: 100%; border: none; outline: none; background: transparent; color: var(--text); font-family: var(--font-heading, inherit); font-size: 27px; font-weight: 700; letter-spacing: -0.025em; padding: 2px 6px; }
  .doc-title-input::placeholder { color: var(--muted); }
  .doc-meta-line { margin: 0; padding: 0 6px; font-size: 12px; color: var(--muted); }
  .blocks-stack { display: flex; flex-direction: column; gap: 3px; }
  .sheet-footer { padding: 8px 6px 0; }
  .block-drag-ghost { position: fixed; pointer-events: none; z-index: 900; max-width: 280px; padding: 6px 10px; border-radius: 7px; border: 1px solid var(--border-strong); background: var(--surface); color: var(--text); box-shadow: var(--shadow-lg); display: inline-flex; align-items: center; gap: 7px; font-size: 12.5px; opacity: 0.96; }
  .ghost-text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
