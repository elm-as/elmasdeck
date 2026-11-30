<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { hideAllEmbeddedViews } from "../embedded-view/embedded-view-service";
  import AppIcon from "./AppIcon.svelte";

  interface Props {
    open: boolean;
    title: string;
    description: string;
    confirmLabel?: string;
    cancelLabel?: string;
    danger?: boolean;
    onConfirm: () => void;
    onCancel: () => void;
  }

  let {
    open,
    title,
    description,
    confirmLabel = "Confirmer",
    cancelLabel = "Annuler",
    danger = false,
    onConfirm,
    onCancel,
  }: Props = $props();

  $effect(() => {
    if (open && isTauri()) {
      void hideAllEmbeddedViews().catch(() => {});
    }
  });

  function handleKeydown(event: KeyboardEvent) {
    if (!open || event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onCancel();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="confirm-backdrop" onclick={onCancel}>
    <div
      class="confirm-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="confirm-dialog-title"
      tabindex="-1"
      onclick={(event) => event.stopPropagation()}
    >
      <div class="confirm-head">
        <span class="confirm-icon" class:danger>
          <AppIcon name="alert" size={16} />
        </span>
        <div class="confirm-copy">
          <h3 id="confirm-dialog-title">{title}</h3>
          <p>{description}</p>
        </div>
      </div>

      <footer class="confirm-actions">
        <button type="button" class="btn btn-ghost" onclick={onCancel}>{cancelLabel}</button>
        <button
          type="button"
          class="btn {danger ? 'btn-danger' : 'btn-accent'}"
          onclick={onConfirm}
        >
          {confirmLabel}
        </button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .confirm-backdrop {
    position: fixed;
    inset: 0;
    z-index: 80;
    background: rgba(10, 11, 14, 0.64);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
  }

  .confirm-dialog {
    width: min(420px, 100%);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-floating);
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .confirm-head {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }

  .confirm-icon {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-sm);
    background: var(--accent-dim);
    border: 1px solid var(--accent-border);
    color: var(--accent-text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .confirm-icon.danger {
    background: var(--status-err-dim);
    border-color: var(--status-err-border);
    color: var(--status-err-text);
  }

  .confirm-copy h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .confirm-copy p {
    margin: 4px 0 0;
    font-size: 12.5px;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .confirm-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
