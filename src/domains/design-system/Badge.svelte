<script lang="ts">
  import type { Snippet } from "svelte";

  export type DesignBadgeTone = "neutral" | "accent" | "ok" | "warn" | "danger";

  interface Props {
    tone?: DesignBadgeTone;
    dot?: boolean;
    mono?: boolean;
    size?: "sm" | "md";
    title?: string;
    children: Snippet;
  }

  let {
    tone = "neutral",
    dot = false,
    mono = false,
    size = "md",
    title,
    children,
  }: Props = $props();
</script>

<span
  class="ds-badge tone-{tone} size-{size}"
  class:mono
  class:tabular-nums={!mono}
  {title}
>
  {#if dot}
    <span class="ds-badge-dot" aria-hidden="true"></span>
  {/if}
  {@render children()}
</span>

<style>
  .ds-badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 9px;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 500;
    line-height: 1;
    border: 1px solid var(--border);
    background: var(--bg-badge-neutral);
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .ds-badge.size-sm {
    height: 20px;
    padding: 0 7px;
    font-size: 11px;
    border-radius: 6px;
  }

  .ds-badge-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--muted);
    flex-shrink: 0;
  }

  .tone-accent {
    background: var(--accent-dim);
    border-color: var(--accent-border);
    color: var(--accent-text);
  }
  .tone-accent .ds-badge-dot { background: var(--accent); }

  .tone-ok {
    background: var(--ok-dim);
    border-color: var(--ok-border);
    color: var(--ok-text);
  }
  .tone-ok .ds-badge-dot { background: var(--ok); }

  .tone-warn {
    background: var(--warn-dim);
    border-color: var(--warn-border);
    color: var(--warn-text);
  }
  .tone-warn .ds-badge-dot { background: var(--warn); }

  .tone-danger {
    background: var(--danger-dim);
    border-color: var(--danger-border);
    color: var(--danger-text);
  }
  .tone-danger .ds-badge-dot { background: var(--danger); }
</style>
