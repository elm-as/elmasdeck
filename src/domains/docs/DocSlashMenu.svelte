<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { DOC_BLOCK_TYPES } from "./doc-meta";
  import type { DocBlockType } from "./generated-types";

  interface Props {
    query: string;
    onSelect: (blockType: DocBlockType) => void;
    onClose: () => void;
  }

  let { query, onSelect, onClose }: Props = $props();

  let filteredTypes = $derived.by(() => {
    const clean = query.replace(/^\/+/, "").trim().toLowerCase();
    if (!clean) return DOC_BLOCK_TYPES;
    return DOC_BLOCK_TYPES.filter((item) =>
      `${item.label} ${item.hint} ${item.slashKey}`.toLowerCase().includes(clean),
    );
  });
</script>

<div class="slash-menu ds-card-nested popover-enter" role="listbox" aria-label="Types de bloc">
  <div class="slash-head">
    <span class="slash-title">Blocs</span>
    <button type="button" class="slash-close" aria-label="Fermer le menu" onclick={onClose}>
      <AppIcon name="close" size={12} />
    </button>
  </div>

  {#if filteredTypes.length === 0}
    <p class="slash-empty">Aucun type correspondant.</p>
  {:else}
    <div class="slash-list">
      {#each filteredTypes as item (item.id)}
        <button
          type="button"
          class="slash-item"
          role="option"
          aria-selected="false"
          onclick={() => onSelect(item.id)}
        >
          <span class="slash-icon">
            <AppIcon name={item.icon} size={13} />
          </span>
          <span class="slash-text">
            <span class="slash-label">{item.label}</span>
            <span class="slash-hint">{item.hint}</span>
          </span>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .slash-menu {
    position: absolute;
    left: 28px;
    top: calc(100% + 4px);
    z-index: 30;
    width: 260px;
    padding: 6px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.28);
  }

  .slash-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 6px 6px;
  }

  .slash-title {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
  }

  .slash-close {
    width: 22px;
    height: 22px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .slash-close:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .slash-empty {
    margin: 0;
    padding: 8px;
    font-size: 12px;
    color: var(--muted);
  }

  .slash-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 240px;
    overflow-y: auto;
  }

  .slash-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 6px 8px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }

  .slash-item:hover {
    background: var(--bg-hover);
  }

  .slash-icon {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    background: var(--surface);
    border: 1px solid var(--border);
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .slash-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .slash-label {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
  }

  .slash-hint {
    font-size: 11px;
    color: var(--muted);
  }
</style>
