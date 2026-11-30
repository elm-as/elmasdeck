<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { getDocBlockMeta } from "./doc-meta";
  import DocSlashMenu from "./DocSlashMenu.svelte";
  import type { DocBlockRecord, DocBlockType } from "./generated-types";

  interface Props {
    block: DocBlockRecord;
    isFirst: boolean;
    isLast: boolean;
    canDelete: boolean;
    isSlashOpen: boolean;
    isDragging?: boolean;
    dropEdge?: "before" | "after" | null;
    onContentChange: (blockId: string, content: string) => void;
    onTypeChange: (blockId: string, blockType: DocBlockType) => void;
    onToggleChecked: (blockId: string, checked: boolean) => void;
    onMove: (blockId: string, direction: -1 | 1) => void;
    onInsertBelow: (blockId: string) => void;
    onDelete: (blockId: string) => void;
    onToggleSlash: (blockId: string | null) => void;
    onPointerStartBlock?: (blockId: string, event: PointerEvent) => void;
    onPromoteTodo?: (content: string) => void;
  }

  let {
    block,
    isFirst,
    isLast,
    canDelete,
    isSlashOpen,
    isDragging = false,
    dropEdge = null,
    onContentChange,
    onTypeChange,
    onToggleChecked,
    onMove,
    onInsertBelow,
    onDelete,
    onToggleSlash,
    onPointerStartBlock,
    onPromoteTodo,
  }: Props = $props();

  let textareaEl = $state<HTMLTextAreaElement | null>(null);
  let blockMeta = $derived(getDocBlockMeta(block.blockType));

  $effect(() => {
    void block.content;
    void block.blockType;
    if (!textareaEl) return;
    textareaEl.style.height = "auto";
    textareaEl.style.height = `${textareaEl.scrollHeight}px`;
  });

  function handleInput(event: Event): void {
    const value = (event.currentTarget as HTMLTextAreaElement).value;
    onContentChange(block.id, value);
    if (value.startsWith("/")) {
      onToggleSlash(block.id);
    } else if (isSlashOpen) {
      onToggleSlash(null);
    }
  }

  function handleKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape" && isSlashOpen) {
      event.preventDefault();
      onToggleSlash(null);
      return;
    }
    if (event.key === "Enter" && !event.shiftKey && block.blockType !== "code") {
      event.preventDefault();
      onInsertBelow(block.id);
      return;
    }
    if (event.key === "Backspace" && block.content.length === 0 && canDelete) {
      event.preventDefault();
      onDelete(block.id);
    }
  }

  function selectSlashType(nextType: DocBlockType): void {
    if (block.content.startsWith("/")) {
      onContentChange(block.id, "");
    }
    onTypeChange(block.id, nextType);
    onToggleSlash(null);
  }
</script>

{#if dropEdge === "before"}
  <div class="drop-line" aria-hidden="true"></div>
{/if}

<div
  class="block-row"
  class:is-callout={block.blockType === "callout"}
  class:is-code={block.blockType === "code"}
  class:is-dragging={isDragging}
  data-doc-block={block.id}
  role="listitem"
>
  <div class="block-gutter">
    <button
      type="button"
      class="drag-handle"
      title="Glisser pour réordonner"
      aria-label="Glisser pour réordonner le bloc"
      onpointerdown={(e) => onPointerStartBlock?.(block.id, e)}
    >
      <AppIcon name="grip" size={12} />
    </button>
    <button
      type="button"
      class="type-chip"
      title={`Type : ${blockMeta.label} (/ pour changer)`}
      aria-label={`Changer le type du bloc (${blockMeta.label})`}
      onclick={() => onToggleSlash(isSlashOpen ? null : block.id)}
    >
      <AppIcon name={blockMeta.icon} size={12} />
    </button>
  </div>

  <div class="block-body">
    {#if block.blockType === "divider"}
      <hr class="block-divider" />
    {:else}
      <div class="block-inline">
        {#if block.blockType === "todo"}
          <input
            type="checkbox"
            class="todo-check"
            checked={block.checked}
            aria-label="Marquer comme terminé"
            onchange={(e) => onToggleChecked(block.id, (e.currentTarget as HTMLInputElement).checked)}
          />
        {:else if block.blockType === "bullet"}
          <span class="bullet-mark" aria-hidden="true"></span>
        {/if}

        <textarea
          bind:this={textareaEl}
          rows={1}
          class="block-input kind-{block.blockType}"
          class:is-done={block.blockType === "todo" && block.checked}
          value={block.content}
          placeholder={block.blockType === "code" ? "// Code ou requête SQL…" : "Écrire ou taper « / » pour un bloc…"}
          oninput={handleInput}
          onkeydown={handleKeydown}
        ></textarea>
      </div>
    {/if}

    {#if isSlashOpen}
      <DocSlashMenu
        query={block.content.startsWith("/") ? block.content : ""}
        onSelect={selectSlashType}
        onClose={() => onToggleSlash(null)}
      />
    {/if}
  </div>

  <div class="block-controls">
    {#if block.blockType === "todo" && block.content.trim().length > 0 && onPromoteTodo}
      <button
        type="button"
        class="ctrl-btn"
        title="Convertir en tâche Plane"
        aria-label="Convertir en tâche Plane"
        onclick={() => onPromoteTodo(block.content)}
      >
        <AppIcon name="check-circle" size={12} />
      </button>
    {/if}
    <button type="button" class="ctrl-btn" title="Ajouter un bloc en dessous" aria-label="Ajouter un bloc en dessous" onclick={() => onInsertBelow(block.id)}>
      <AppIcon name="plus" size={12} />
    </button>
    <button type="button" class="ctrl-btn" disabled={isFirst} title="Monter" aria-label="Monter le bloc" onclick={() => onMove(block.id, -1)}>
      <AppIcon name="arrow-up" size={12} />
    </button>
    <button type="button" class="ctrl-btn" disabled={isLast} title="Descendre" aria-label="Descendre le bloc" onclick={() => onMove(block.id, 1)}>
      <AppIcon name="arrow-down" size={12} />
    </button>
  </div>
</div>

{#if dropEdge === "after"}
  <div class="drop-line" aria-hidden="true"></div>
{/if}

<style>
  .block-row {
    position: relative;
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 5px 8px;
    border-radius: 8px;
    transition: background-color var(--transition-fast), opacity var(--transition-fast), transform var(--transition-fast);
  }

  .block-row:hover, .block-row:focus-within { background: var(--surface); }
  .block-row.is-callout { background: var(--surface); border-left: 3px solid var(--text-secondary); padding: 10px 12px; }
  .block-row.is-code { background: var(--bg-input); border: 1px solid var(--border); padding: 10px 12px; }
  .block-row.is-dragging { opacity: 0.4; transform: scale(0.99); }

  .block-gutter { padding-top: 3px; flex-shrink: 0; display: inline-flex; align-items: center; gap: 2px; }
  .drag-handle {
    width: 18px;
    height: 22px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--muted);
    cursor: grab;
    touch-action: none;
    opacity: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: opacity var(--transition-fast), color var(--transition-fast);
  }
  .drag-handle:active { cursor: grabbing; }
  .block-row:hover .drag-handle, .block-row:focus-within .drag-handle { opacity: 0.7; }
  .drag-handle:hover { opacity: 1; color: var(--text); }
  .type-chip {
    width: 22px;
    height: 22px;
    border-radius: 5px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .block-row:hover .type-chip, .block-row:focus-within .type-chip { border-color: var(--border); background: var(--surface-2); color: var(--text-secondary); }

  .block-body { position: relative; flex: 1; min-width: 0; }
  .block-inline { display: flex; align-items: flex-start; gap: 9px; width: 100%; }

  .todo-check { margin-top: 5px; width: 15px; height: 15px; accent-color: var(--text); cursor: pointer; flex-shrink: 0; }
  .bullet-mark { margin-top: 10px; width: 6px; height: 6px; border-radius: 50%; background: var(--text-secondary); flex-shrink: 0; }
  .block-divider { width: 100%; border: none; border-top: 1px solid var(--border-strong); margin: 12px 0; }

  .block-input {
    width: 100%;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-family: inherit;
    font-size: 14px;
    line-height: 1.55;
    resize: none;
    overflow: hidden;
    padding: 1px 0;
  }

  .block-input::placeholder { color: var(--muted); opacity: 0.65; }
  .kind-heading1 { font-family: var(--font-heading, inherit); font-size: 21px; font-weight: 700; line-height: 1.3; letter-spacing: -0.02em; }
  .kind-heading2 { font-family: var(--font-heading, inherit); font-size: 17px; font-weight: 650; line-height: 1.35; letter-spacing: -0.015em; }
  .kind-heading3 { font-size: 15px; font-weight: 600; line-height: 1.4; }
  .kind-code { font-family: var(--font-mono, monospace); font-size: 12.5px; line-height: 1.6; }
  .is-done { text-decoration: line-through; color: var(--muted); }

  .block-controls { display: inline-flex; align-items: center; gap: 2px; opacity: 0; padding-top: 2px; flex-shrink: 0; transition: opacity var(--transition-fast); }
  .block-row:hover .block-controls, .block-row:focus-within .block-controls { opacity: 1; }

  .ctrl-btn { width: 22px; height: 22px; border: none; border-radius: 5px; background: transparent; color: var(--muted); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
  .ctrl-btn:hover:not(:disabled) { background: var(--surface-2); color: var(--text); }
  .ctrl-btn:disabled { opacity: 0.3; cursor: default; }
  .ctrl-danger:hover:not(:disabled) { color: var(--danger-text); }
</style>
