<script lang="ts">
  import { tick } from "svelte";
  import AppIcon from "../shell/AppIcon.svelte";
  import {
    filterCommandItems,
    groupCommandItems,
    type CommandPaletteItem,
  } from "./command-types";

  interface Props {
    open: boolean;
    items: readonly CommandPaletteItem[];
    placeholder?: string;
    onOpenChange: (next: boolean) => void;
  }

  let {
    open,
    items,
    placeholder = "Rechercher une vue, un projet ou une action…",
    onOpenChange,
  }: Props = $props();

  let dialogEl = $state<HTMLDialogElement | null>(null);
  let inputEl = $state<HTMLInputElement | null>(null);
  let listEl = $state<HTMLDivElement | null>(null);
  let query = $state("");
  let activeIndex = $state(0);
  let pressedOutside = false;

  let filtered = $derived(filterCommandItems(items, query));
  let sections = $derived(groupCommandItems(filtered));

  $effect(() => {
    const el = dialogEl;
    if (!el) return;
    if (open && !el.open) {
      query = "";
      activeIndex = 0;
      el.showModal();
      void tick().then(() => inputEl?.focus());
    } else if (!open && el.open) {
      el.close();
    }
  });

  $effect(() => {
    if (activeIndex >= filtered.length) {
      activeIndex = Math.max(0, filtered.length - 1);
    }
  });

  $effect(() => {
    if (!open) return;
    listEl
      ?.querySelector<HTMLElement>(`[data-cmd-index="${activeIndex}"]`)
      ?.scrollIntoView({ block: "nearest" });
  });

  function runItem(item: CommandPaletteItem): void {
    onOpenChange(false);
    item.onSelect();
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      onOpenChange(!open);
    }
  }

  function handleDialogKeydown(event: KeyboardEvent): void {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (filtered.length > 0) activeIndex = (activeIndex + 1) % filtered.length;
      return;
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      if (filtered.length > 0) activeIndex = (activeIndex - 1 + filtered.length) % filtered.length;
      return;
    }
    if (event.key === "Enter") {
      const selected = filtered[activeIndex];
      if (!selected) return;
      event.preventDefault();
      runItem(selected);
    }
  }

  function isOutsideRect(event: PointerEvent, el: HTMLDialogElement): boolean {
    const r = el.getBoundingClientRect();
    return event.clientX < r.left || event.clientX > r.right || event.clientY < r.top || event.clientY > r.bottom;
  }

  function handlePointerDown(event: PointerEvent): void {
    if (!dialogEl || "closedBy" in HTMLDialogElement.prototype) return;
    pressedOutside = isOutsideRect(event, dialogEl);
  }

  function handlePointerUp(event: PointerEvent): void {
    if (!dialogEl || "closedBy" in HTMLDialogElement.prototype) return;
    if (pressedOutside && isOutsideRect(event, dialogEl)) dialogEl.close();
    pressedOutside = false;
  }

  function handleClose(): void {
    if (dialogEl) dialogEl.returnValue = "";
    if (open) onOpenChange(false);
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<dialog
  bind:this={dialogEl}
  class="ds-palette"
  closedby="any"
  aria-label="Palette de commandes"
  onclose={handleClose}
  onkeydown={handleDialogKeydown}
  onpointerdown={handlePointerDown}
  onpointerup={handlePointerUp}
>
  <div class="palette-search">
    <span class="search-icon" aria-hidden="true">
      <AppIcon name="search" size={16} />
    </span>
    <input
      bind:this={inputEl}
      bind:value={query}
      type="search"
      {placeholder}
      aria-label="Rechercher une commande"
    />
    <kbd class="ds-kbd">Esc</kbd>
  </div>

  <div class="palette-list" role="listbox" bind:this={listEl}>
    {#if filtered.length === 0}
      <div class="palette-empty">Aucune commande pour « {query} ».</div>
    {:else}
      {#each sections as section (section.id)}
        <div class="group-title">{section.label}</div>
        {#each section.items as item (item.id)}
          {@const idx = filtered.indexOf(item)}
          <button
            type="button"
            class="palette-row"
            class:is-active={idx === activeIndex}
            data-cmd-index={idx}
            role="option"
            aria-selected={idx === activeIndex}
            onmouseenter={() => (activeIndex = idx)}
            onclick={() => runItem(item)}
          >
            <span class="row-left">
              <span class="row-icon" aria-hidden="true">
                <AppIcon name={item.icon} size={15} />
              </span>
              <span class="row-label">{item.label}</span>
              {#if item.hint}
                <span class="row-hint">{item.hint}</span>
              {/if}
            </span>
            {#if item.shortcut}
              <kbd class="ds-kbd">{item.shortcut}</kbd>
            {/if}
          </button>
        {/each}
      {/each}
    {/if}
  </div>

  <footer class="palette-foot">
    <span class="tabular-nums">{filtered.length} commande{filtered.length > 1 ? "s" : ""}</span>
    <span class="foot-keys">
      <span><kbd class="ds-kbd">Entrée</kbd> ouvrir</span>
      <span><kbd class="ds-kbd">Esc</kbd> fermer</span>
    </span>
  </footer>
</dialog>

<style>
  .palette-search {
    padding: 13px 16px;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .search-icon {
    color: var(--muted);
    display: inline-flex;
  }

  .palette-search input {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 14px;
    outline: none;
  }

  .palette-list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .group-title {
    padding: 8px 10px 4px;
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .palette-row {
    width: 100%;
    height: 38px;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    cursor: pointer;
    text-align: left;
  }

  .palette-row.is-active {
    background: var(--surface-2);
    border-color: var(--border-strong);
    color: var(--text);
  }

  .palette-row.is-active .row-icon {
    background: var(--accent-dim);
    border-color: var(--accent-border);
    color: var(--accent-text);
  }

  .row-left {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    flex: 1;
  }

  .row-icon {
    width: 26px;
    height: 26px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--bg-subtle);
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .row-label {
    font-size: 13.5px;
    font-weight: 500;
    white-space: nowrap;
  }

  .row-hint {
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .palette-empty {
    padding: 32px 16px;
    text-align: center;
    color: var(--muted);
    font-size: 13px;
  }

  .palette-foot {
    padding: 9px 16px;
    border-top: 1px solid var(--border);
    background: var(--surface-2);
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    color: var(--muted);
  }

  .foot-keys {
    display: inline-flex;
    align-items: center;
    gap: 12px;
  }
</style>
