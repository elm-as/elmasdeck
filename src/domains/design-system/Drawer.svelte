<script lang="ts">
  import type { Snippet } from "svelte";
  import AppIcon from "../shell/AppIcon.svelte";

  interface Props {
    open: boolean;
    title: string;
    subtitle?: string;
    onClose: () => void;
    children: Snippet;
    footer?: Snippet;
  }

  let {
    open,
    title,
    subtitle = "",
    onClose,
    children,
    footer,
  }: Props = $props();

  const uid = $props.id();
  const titleId = `ds-drawer-title-${uid}`;

  let dialogEl = $state<HTMLDialogElement | null>(null);
  let pressedOutside = false;

  $effect(() => {
    const el = dialogEl;
    if (!el) return;
    if (open && !el.open) {
      el.showModal();
    } else if (!open && el.open) {
      el.close();
    }
  });

  function isOutsideRect(event: PointerEvent, el: HTMLDialogElement): boolean {
    const rect = el.getBoundingClientRect();
    return (
      event.clientX < rect.left ||
      event.clientX > rect.right ||
      event.clientY < rect.top ||
      event.clientY > rect.bottom
    );
  }

  function handlePointerDown(event: PointerEvent): void {
    if (!dialogEl || "closedBy" in HTMLDialogElement.prototype) return;
    pressedOutside = isOutsideRect(event, dialogEl);
  }

  function handlePointerUp(event: PointerEvent): void {
    if (!dialogEl || "closedBy" in HTMLDialogElement.prototype) return;
    if (pressedOutside && isOutsideRect(event, dialogEl)) {
      dialogEl.close();
    }
    pressedOutside = false;
  }

  function handleClose(): void {
    if (!dialogEl) return;
    dialogEl.returnValue = "";
    if (open) onClose();
  }
</script>

<dialog
  bind:this={dialogEl}
  class="ds-drawer"
  closedby="any"
  aria-labelledby={titleId}
  onclose={handleClose}
  onpointerdown={handlePointerDown}
  onpointerup={handlePointerUp}
>
  <header class="drawer-head">
    <div class="drawer-titles">
      <h1 id={titleId} class="drawer-title">{title}</h1>
      {#if subtitle}
        <p class="drawer-subtitle mono">{subtitle}</p>
      {/if}
    </div>
    <button
      type="button"
      class="ds-btn ds-btn-ghost ds-btn-sm drawer-close"
      onclick={() => dialogEl?.close()}
      aria-label="Fermer le panneau"
    >
      <AppIcon name="close" size={16} />
    </button>
  </header>

  <div class="drawer-body">
    {@render children()}
  </div>

  {#if footer}
    <footer class="drawer-foot">
      {@render footer()}
    </footer>
  {/if}
</dialog>

<style>
  .drawer-head {
    padding: 18px 20px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    flex-shrink: 0;
  }

  .drawer-titles {
    min-width: 0;
  }

  .drawer-title {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: var(--text);
    line-height: 1.3;
  }

  .drawer-subtitle {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--muted);
  }

  .drawer-close {
    width: 32px;
    height: 32px;
    padding: 0;
    flex-shrink: 0;
  }

  .drawer-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .drawer-foot {
    padding: 14px 20px;
    border-top: 1px solid var(--border);
    background: var(--surface-2);
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
    flex-shrink: 0;
  }
</style>
