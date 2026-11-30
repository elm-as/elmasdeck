<script lang="ts">
  import Badge, { type DesignBadgeTone } from "../design-system/Badge.svelte";
  import ChartCard from "../design-system/ChartCard.svelte";
  import EChart from "../design-system/EChart.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import type { ChartThemeMode } from "../design-system/chart-theme";
  import { formatNumber } from "../design-system/formatters";
  import type {
    AttentionItem,
    BooleanWidgetData,
    FunnelWidgetData,
    HeatmapWidgetData,
    NumericWidgetData,
    QueryFilter,
  } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import {
    buildWidgetFunnelOption,
    buildWidgetHeatmapOption,
  } from "./dashboard-chart-options";

  interface Props {
    heatmaps: readonly HeatmapWidgetData[];
    funnels: readonly FunnelWidgetData[];
    numericWidgets: readonly NumericWidgetData[];
    booleanWidgets: readonly BooleanWidgetData[];
    attentionItems: readonly AttentionItem[];
    theme: ChartThemeMode;
    loading?: boolean;
    onDrillTable: (tableName: string, filter: QueryFilter | null) => void;
  }

  let {
    heatmaps,
    funnels,
    numericWidgets,
    booleanWidgets,
    attentionItems,
    theme,
    loading = false,
    onDrillTable,
  }: Props = $props();

  function attentionTone(item: AttentionItem): DesignBadgeTone {
    if (item.count === 0) return "ok";
    return item.severity === "danger" ? "danger" : "warn";
  }

  function formatFloat(val: number): string {
    if (!Number.isFinite(val)) return "0";
    return formatNumber(Math.round(val));
  }
</script>

{#if heatmaps.length > 0 || funnels.length > 0 || attentionItems.length > 0}
  <div class="ds-grid">
    {#each heatmaps as hm (hm.id)}
      {@const option = buildWidgetHeatmapOption(hm, theme)}
      <div class="ds-col-6">
        <ChartCard
          title={hm.title}
          subtitle={hm.subtitle}
          {loading}
          empty={!option}
          emptyTitle="Pas encore d'activité horaire"
        >
          {#if option}
            <EChart {option} height={240} ariaLabel={hm.title} />
          {/if}
        </ChartCard>
      </div>
    {/each}

    {#each funnels as fnl (fnl.id)}
      {@const option = buildWidgetFunnelOption(fnl, theme)}
      <div class="ds-col-6">
        <ChartCard
          title={fnl.title}
          subtitle={fnl.subtitle}
          {loading}
          empty={!option}
          emptyTitle="Entonnoir indisponible"
        >
          {#if option}
            <EChart {option} height={240} ariaLabel={fnl.title} />
          {/if}
        </ChartCard>
      </div>
    {/each}

    {#if attentionItems.length > 0}
      <div class="ds-col-12">
        <section class="ds-card attention-card">
          <header class="card-head">
            <div>
              <h2>À traiter</h2>
              <p>Signaux modération, vérifications et paiements nécessitant attention</p>
            </div>
          </header>

          <div class="ds-list-group attention-list">
            {#each attentionItems as item (item.id)}
              <button
                type="button"
                class="ds-list-row"
                onclick={() => onDrillTable(item.table, item.filter)}
              >
                <div class="att-left">
                  <span class="att-label">{item.label}</span>
                  <span class="mono att-table">{item.table}</span>
                </div>
                <div class="att-right">
                  <Badge tone={attentionTone(item)} size="sm">
                    {formatNumber(item.count)}
                  </Badge>
                  <AppIcon name="chevron-right" size={14} />
                </div>
              </button>
            {/each}
          </div>
        </section>
      </div>
    {/if}
  </div>
{/if}

{#if numericWidgets.length > 0 || booleanWidgets.length > 0}
  <div class="ds-grid">
    {#each numericWidgets as num (num.id)}
      <button type="button" class="ds-col-3 ds-card stat-card" onclick={() => onDrillTable(num.table, null)}>
        <header class="stat-head">
          <span class="mono stat-title">{num.title}</span>
          <Badge tone="neutral" size="sm">{formatNumber(num.stats.count)} lig.</Badge>
        </header>
        <div class="tabular-nums stat-main">{formatFloat(num.stats.sum)}</div>
        <div class="stat-meta tabular-nums">
          <span>Moy. {formatFloat(num.stats.avg)}</span>
          <span>Min {formatFloat(num.stats.min)}</span>
          <span>Max {formatFloat(num.stats.max)}</span>
        </div>
      </button>
    {/each}

    {#each booleanWidgets as boolW (boolW.id)}
      {@const pct = boolW.stats.total > 0 ? Math.round((boolW.stats.trueCount / boolW.stats.total) * 100) : 0}
      <button type="button" class="ds-col-3 ds-card stat-card" onclick={() => onDrillTable(boolW.table, null)}>
        <header class="stat-head">
          <span class="mono stat-title">{boolW.title}</span>
          <Badge tone="accent" size="sm">{pct}%</Badge>
        </header>
        <div class="tabular-nums stat-main">
          {formatNumber(boolW.stats.trueCount)}
          <span class="stat-denom">/ {formatNumber(boolW.stats.total)}</span>
        </div>
        <div class="pct-track">
          <div class="pct-fill" style="width: {pct}%"></div>
        </div>
      </button>
    {/each}
  </div>
{:else if heatmaps.length === 0 && funnels.length === 0 && attentionItems.length === 0}
  <div class="ds-card">
    <EmptyState
      icon="chart"
      title="Inspection du schéma en attente"
      description="Sélectionnez une table ci-dessous pour consulter les lignes dans l'Explorateur."
    />
  </div>
{/if}

<style>
  .attention-card { display: flex; flex-direction: column; gap: 12px; }
  .card-head h2 { margin: 0; font-size: 14px; font-weight: 600; }
  .card-head p { margin: 3px 0 0; font-size: 12px; color: var(--muted); }
  .attention-list { display: grid; grid-template-columns: repeat(auto-fit, minmax(290px, 1fr)); }
  .attention-list .ds-list-row { border-right: 1px solid var(--border); }

  .att-left { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .att-label { font-size: 13px; font-weight: 500; }
  .att-table { font-size: 11px; color: var(--muted); }
  .att-right { display: flex; align-items: center; gap: 8px; color: var(--muted); }

  .stat-card {
    width: 100%;
    text-align: left;
    display: flex;
    flex-direction: column;
    gap: 10px;
    cursor: pointer;
    color: var(--text);
  }

  .stat-card:hover { border-color: var(--border-strong); }
  .stat-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .stat-title { font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; }
  .stat-main { font-size: 24px; font-weight: 600; color: var(--text); }
  .stat-denom { font-size: 13px; color: var(--muted); font-weight: 400; }
  .stat-meta { display: flex; gap: 10px; flex-wrap: wrap; font-size: 11.5px; color: var(--muted); }

  .pct-track {
    height: 6px;
    border-radius: 999px;
    background: var(--surface-2);
    overflow: hidden;
  }

  .pct-fill {
    height: 100%;
    border-radius: 999px;
    background: var(--accent);
  }
</style>
