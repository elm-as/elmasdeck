<script lang="ts">
  import Badge, { type DesignBadgeTone } from "./Badge.svelte";
  import EChart from "./EChart.svelte";
  import { buildSparklineOption, type ChartThemeMode } from "./chart-theme";
  import { formatDeltaPercent } from "./formatters";

  interface Props {
    label: string;
    value: string;
    delta?: number | null;
    periodLabel?: string;
    tone?: "accent" | "ok" | "danger";
    deltaTone?: DesignBadgeTone;
    sparkline?: readonly number[];
    theme?: ChartThemeMode;
  }

  let {
    label,
    value,
    delta = null,
    periodLabel = "",
    tone = "accent",
    deltaTone,
    sparkline = [],
    theme = "dark",
  }: Props = $props();

  let resolvedDeltaTone = $derived.by<DesignBadgeTone>(() => {
    if (deltaTone) return deltaTone;
    if (delta === null || delta === 0) return "neutral";
    return delta > 0 ? "ok" : "danger";
  });

  let sparkOption = $derived(
    buildSparklineOption({
      values: sparkline,
      tone,
      theme,
    }),
  );
</script>

<article class="ds-card kpi-card">
  <header class="kpi-head">
    <span class="kpi-label">{label}</span>
    {#if delta !== null}
      <Badge tone={resolvedDeltaTone} size="sm">{formatDeltaPercent(delta)}</Badge>
    {/if}
  </header>

  <div class="kpi-value tabular-nums">{value}</div>

  <div class="kpi-foot">
    {#if periodLabel}
      <span class="kpi-period">{periodLabel}</span>
    {/if}
    {#if sparkline.length > 1}
      <div class="kpi-spark">
        <EChart option={sparkOption} height={40} ariaLabel="Tendance {label}" />
      </div>
    {/if}
  </div>
</article>

<style>
  .kpi-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    justify-content: space-between;
  }

  .kpi-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .kpi-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--muted);
    letter-spacing: 0.01em;
  }

  .kpi-value {
    font-family: var(--font-display);
    font-size: 28px;
    font-weight: 600;
    line-height: 1.15;
    letter-spacing: -0.03em;
    color: var(--text);
  }

  .kpi-foot {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px;
    min-height: 40px;
  }

  .kpi-period {
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
  }

  .kpi-spark {
    flex: 1;
    min-width: 84px;
    max-width: 140px;
  }
</style>
