<script lang="ts">
  import AppIcon from "./AppIcon.svelte";
  import type { AppIconName } from "./app-icons";

  interface Props {
    icon?: AppIconName;
    title: string;
    description?: string;
    actionLabel?: string;
    tone?: "neutral" | "error";
    onAction?: () => void;
  }

  let {
    icon = "info",
    title,
    description = "",
    actionLabel = "",
    tone = "neutral",
    onAction,
  }: Props = $props();
</script>

<div class="empty-state" class:is-error={tone === "error"} role={tone === "error" ? "alert" : "status"}>
  <span class="state-icon">
    <AppIcon name={tone === "error" ? "alert" : icon} size={18} />
  </span>
  <h3 class="state-title">{title}</h3>
  {#if description}
    <p class="state-desc">{description}</p>
  {/if}
  {#if actionLabel && onAction}
    <button type="button" class="btn btn-soft" onclick={onAction}>
      {actionLabel}
    </button>
  {/if}
</div>

<style>
  .empty-state {
    padding: 36px 24px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 8px;
    max-width: 420px;
    margin: 0 auto;
  }

  .state-icon {
    width: 36px;
    height: 36px;
    border-radius: var(--radius-md);
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 4px;
  }

  .is-error .state-icon {
    background: var(--status-err-dim);
    border-color: var(--status-err-border);
    color: var(--status-err-text);
  }

  .state-title {
    margin: 0;
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .state-desc {
    margin: 0 0 6px;
    font-size: 12px;
    color: var(--text-secondary);
    line-height: 1.5;
  }
</style>
