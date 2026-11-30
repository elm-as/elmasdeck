<script lang="ts">
  import ChartCard from "../design-system/ChartCard.svelte";
  import EChart from "../design-system/EChart.svelte";
  import KpiCard from "../design-system/KpiCard.svelte";
  import type { ChartThemeMode } from "../design-system/chart-theme";
  import type { ProjectDashboardSpec, QueryFilter } from "../data-source/generated-types";
  import ProjectDashboardExtraWidgets from "./ProjectDashboardExtraWidgets.svelte";
  import {
    buildWidgetAreaOption,
    buildWidgetBarOption,
    buildWidgetDonutOption,
  } from "./dashboard-chart-options";

  interface Props {
    dashboard: ProjectDashboardSpec;
    theme: ChartThemeMode;
    loading?: boolean;
    onDrillTable: (tableName: string, filter: QueryFilter | null) => void;
  }

  let { dashboard, theme, loading = false, onDrillTable }: Props = $props();

  function kpiColClass(count: number): string {
    return count >= 5 || count === 3 ? "ds-col-4" : "ds-col-3";
  }

  function mapKpiTone(raw: string): "accent" | "ok" | "danger" {
    if (raw === "ok") return "ok";
    if (raw === "danger") return "danger";
    return "accent";
  }
</script>

{#if dashboard.kpis.length > 0}
  <div class="ds-grid">
    {#each dashboard.kpis as kpi (kpi.id)}
      <div
        class="{kpiColClass(dashboard.kpis.length)} kpi-click"
        role="button"
        tabindex="0"
        onclick={() => onDrillTable(kpi.targetTable, kpi.filter)}
        onkeydown={(e) => {
          if (e.key === "Enter" || e.key === " ") onDrillTable(kpi.targetTable, kpi.filter);
        }}
      >
        <KpiCard
          label={kpi.label}
          value={kpi.formattedValue}
          delta={kpi.deltaPercent}
          periodLabel={kpi.periodLabel}
          tone={mapKpiTone(kpi.tone)}
          sparkline={kpi.sparkline}
          {theme}
        />
      </div>
    {/each}
  </div>
{/if}

{#if dashboard.areaCharts.length > 0 || dashboard.donuts.length > 0}
  <div class="ds-grid">
    {#each dashboard.areaCharts as area (area.id)}
      {@const option = buildWidgetAreaOption(area, theme)}
      <div class={dashboard.donuts.length > 0 ? "ds-col-8" : "ds-col-12"}>
        <ChartCard
          title={area.title}
          subtitle={area.subtitle}
          {loading}
          empty={!option}
          emptyTitle="Aucune série datée"
        >
          {#if option}
            <EChart {option} height={260} ariaLabel={area.title} />
          {/if}
        </ChartCard>
      </div>
    {/each}

    {#each dashboard.donuts as donut (donut.id)}
      {@const option = buildWidgetDonutOption(donut, theme)}
      <div class={dashboard.areaCharts.length > 0 ? "ds-col-4" : "ds-col-6"}>
        <ChartCard
          title={donut.title}
          subtitle={donut.subtitle}
          {loading}
          empty={!option}
          emptyTitle="Aucune donnée catégorielle"
        >
          {#if option}
            <EChart {option} height={260} ariaLabel={donut.title} />
          {/if}
        </ChartCard>
      </div>
    {/each}
  </div>
{/if}

{#if dashboard.barCharts.length > 0}
  <div class="ds-grid">
    {#each dashboard.barCharts as bar (bar.id)}
      {@const option = buildWidgetBarOption(bar, theme)}
      <div class={dashboard.barCharts.length === 1 ? "ds-col-12" : "ds-col-6"}>
        <ChartCard
          title={bar.title}
          subtitle={bar.subtitle}
          {loading}
          empty={!option}
          emptyTitle="Aucune répartition disponible"
        >
          {#if option}
            <EChart {option} height={250} ariaLabel={bar.title} />
          {/if}
        </ChartCard>
      </div>
    {/each}
  </div>
{/if}

<ProjectDashboardExtraWidgets
  heatmaps={dashboard.heatmaps}
  funnels={dashboard.funnels}
  numericWidgets={dashboard.numericWidgets}
  booleanWidgets={dashboard.booleanWidgets}
  attentionItems={dashboard.attentionItems}
  {theme}
  {loading}
  {onDrillTable}
/>

<style>
  .kpi-click {
    cursor: pointer;
    border-radius: 14px;
  }

  .kpi-click:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>
