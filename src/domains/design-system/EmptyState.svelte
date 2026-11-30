<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import type { AppIconName } from "../shell/app-icons";

  interface Props {
    icon?: AppIconName;
    title: string;
    description?: string;
    actionLabel?: string;
    variant?: "neutral" | "error";
    onAction?: () => void;
  }

  let {
    icon = "inbox",
    title,
    description = "",
    actionLabel = "",
    variant = "neutral",
    onAction,
  }: Props = $props();
</script>

<div
  class="ds-empty"
  class:is-error={variant === "error"}
  role={variant === "error" ? "alert" : "status"}
>
  <span class="empty-icon">
    <AppIcon name={variant === "error" ? "alert" : icon} size={20} />
  </span>
  <h3 class="empty-title">{title}</h3>
  {#if description}
    <p class="empty-desc">{description}</p>
  {/if}
  {#if actionLabel && onAction}
    <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={onAction}>
      {actionLabel}
    </button>
  {/if}
</div>

<style>
  .ds-empty {
    padding: 36px 24px;
    max-width: 420px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 10px;
  }

  .empty-icon {
    width: 42px;
    height: 42px;
    border-radius: 11px;
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 2px;
  }

  .is-error .empty-icon {
    background: var(--danger-dim);
    border-color: var(--danger-border);
    color: var(--danger-text);
  }

  .empty-title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
  }

  .empty-desc {
    margin: 0 0 4px;
    font-size: 13px;
    color: var(--muted);
    line-height: 1.5;
  }
</style>
