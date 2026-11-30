<script lang="ts">
  import type { Snippet } from "svelte";
  import EmptyState from "./EmptyState.svelte";
  import Skeleton from "./Skeleton.svelte";

  interface Props {
    title: string;
    subtitle?: string;
    loading?: boolean;
    empty?: boolean;
    emptyTitle?: string;
    emptyDescription?: string;
    actions?: Snippet;
    children: Snippet;
  }

  let {
    title,
    subtitle = "",
    loading = false,
    empty = false,
    emptyTitle = "Aucune donnée sur la période",
    emptyDescription = "Ajustez le filtre ou relancez une synchronisation.",
    actions,
    children,
  }: Props = $props();
</script>

<section class="ds-card chart-card">
  <header class="chart-head">
    <div class="chart-titles">
      <h3 class="chart-title">{title}</h3>
      {#if subtitle}
        <p class="chart-subtitle">{subtitle}</p>
      {/if}
    </div>
    {#if actions}
      <div class="chart-actions">
        {@render actions()}
      </div>
    {/if}
  </header>

  <div class="chart-body">
    {#if loading}
      <Skeleton variant="chart" />
    {:else if empty}
      <EmptyState title={emptyTitle} description={emptyDescription} icon="chart" />
    {:else}
      {@render children()}
    {/if}
  </div>
</section>

<style>
  .chart-card {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .chart-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .chart-titles {
    min-width: 0;
  }

  .chart-title {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    line-height: 1.3;
  }

  .chart-subtitle {
    margin: 3px 0 0;
    font-size: 12px;
    color: var(--muted);
  }

  .chart-actions {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .chart-body {
    min-width: 0;
    flex: 1;
  }
</style>
