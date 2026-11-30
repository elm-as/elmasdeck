<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";

  export interface ColumnPickerOption {
    key: string;
    label: string;
    typeTag?: string;
  }

  interface Props {
    columns: readonly ColumnPickerOption[];
    visibleKeys: readonly string[];
    defaultKeys: readonly string[];
    onToggleKey: (key: string) => void;
    onResetKeys: () => void;
    onShowAllKeys: () => void;
  }

  let {
    columns,
    visibleKeys,
    defaultKeys,
    onToggleKey,
    onResetKeys,
    onShowAllKeys,
  }: Props = $props();

  let open = $state(false);
  let colQuery = $state("");
  let wrapEl = $state<HTMLDivElement | null>(null);

  let visibleSet = $derived(new Set(visibleKeys));
  let filteredColumns = $derived.by(() => {
    const q = colQuery.trim().toLowerCase();
    if (!q) return columns;
    return columns.filter((c) => `${c.label} ${c.typeTag ?? ""}`.toLowerCase().includes(q));
  });

  function handleWindowPointerDown(event: PointerEvent): void {
    if (!open || !wrapEl) return;
    if (!wrapEl.contains(event.target as Node)) open = false;
  }

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (open && event.key === "Escape") open = false;
  }
</script>

<svelte:window onpointerdown={handleWindowPointerDown} onkeydown={handleWindowKeydown} />

<div class="col-picker-wrap" bind:this={wrapEl}>
  <button
    type="button"
    class="ds-btn ds-btn-subtle ds-btn-sm"
    aria-expanded={open}
    aria-haspopup="menu"
    onclick={() => (open = !open)}
  >
    <AppIcon name="sliders" size={13} />
    <span class="tabular-nums">Colonnes ({visibleKeys.length}/{columns.length})</span>
  </button>

  {#if open}
    <div class="col-picker-menu ds-card-nested popover-enter" role="menu" aria-label="Sélection des colonnes">
      <div class="picker-top">
        <input
          type="search"
          class="ds-input picker-search"
          placeholder="Filtrer les colonnes…"
          bind:value={colQuery}
        />
        <div class="picker-quick">
          <button
            type="button"
            class="ds-btn ds-btn-ghost ds-btn-sm"
            disabled={defaultKeys.length === 0}
            onclick={onResetKeys}
          >
            Essentielles
          </button>
          <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={onShowAllKeys}>
            Tout afficher
          </button>
        </div>
      </div>

      <div class="picker-list">
        {#each filteredColumns as col (col.key)}
          {@const checked = visibleSet.has(col.key)}
          <label class="picker-item">
            <span class="picker-left">
              <input
                type="checkbox"
                {checked}
                disabled={checked && visibleKeys.length <= 1}
                onchange={() => onToggleKey(col.key)}
              />
              <span class="mono picker-name">{col.label}</span>
            </span>
            {#if col.typeTag}
              <span class="picker-tag">{col.typeTag}</span>
            {/if}
          </label>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .col-picker-wrap { position: relative; }

  .col-picker-menu {
    position: absolute;
    right: 0;
    top: calc(100% + 6px);
    z-index: 40;
    width: 284px;
    padding: 8px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    box-shadow: var(--shadow-overlay);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .picker-top { display: flex; flex-direction: column; gap: 6px; }
  .picker-search { height: 29px; font-size: 12px; width: 100%; }
  .picker-quick { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .picker-list { max-height: 240px; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; }

  .picker-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 7px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
  }

  .picker-item:hover { background: var(--bg-hover); }
  .picker-left { display: inline-flex; align-items: center; gap: 8px; min-width: 0; }
  .picker-left input { width: 14px; height: 14px; accent-color: var(--text); flex-shrink: 0; }
  .picker-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text); }
  .picker-tag { font-size: 10.5px; color: var(--muted); padding: 1px 6px; border-radius: 999px; border: 1px solid var(--border); flex-shrink: 0; }
</style>
