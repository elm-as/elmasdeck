<script lang="ts">
  import ChartCard from "../ChartCard.svelte";
  import EChart from "../EChart.svelte";
  import KpiCard from "../KpiCard.svelte";
  import { buildAreaChartOption, type ChartThemeMode } from "../chart-theme";
  import {
    buildDonutChartOption,
    buildFunnelOption,
    buildHeatmapOption,
    buildHorizontalBarOption,
  } from "../chart-builders";
  import {
    DEMO_ACTIVITY_SERIES,
    DEMO_FUNNEL_STEPS,
    DEMO_HEATMAP_CELLS,
    DEMO_HEATMAP_DAYS,
    DEMO_HEATMAP_HOURS,
    DEMO_KPIS,
    DEMO_ORDER_SLICES,
    DEMO_TOP_DISTRICTS,
  } from "../design-demo-data";

  interface Props {
    theme: ChartThemeMode;
    loading: boolean;
  }

  let { theme, loading }: Props = $props();

  let rangeDays = $state<7 | 30>(30);

  let areaOption = $derived.by(() => {
    const slice = rangeDays === 7 ? -7 : 0;
    return buildAreaChartOption({
      labels: DEMO_ACTIVITY_SERIES.labels.slice(slice),
      series: DEMO_ACTIVITY_SERIES.series.map((s) => ({
        ...s,
        values: s.values.slice(slice),
      })),
      theme,
    });
  });

  let donutOption = $derived(
    buildDonutChartOption({
      slices: DEMO_ORDER_SLICES,
      centerLabel: "commandes",
      theme,
    }),
  );

  let districtsOption = $derived(
    buildHorizontalBarOption({
      items: DEMO_TOP_DISTRICTS,
      unit: "annonces",
      theme,
    }),
  );

  let funnelOption = $derived(
    buildFunnelOption({
      steps: DEMO_FUNNEL_STEPS,
      theme,
    }),
  );

  let heatmapOption = $derived(
    buildHeatmapOption({
      days: DEMO_HEATMAP_DAYS,
      hours: DEMO_HEATMAP_HOURS,
      cells: DEMO_HEATMAP_CELLS,
      theme,
    }),
  );
</script>

<section id="graphes" class="showcase-section">
  <header class="section-head">
    <div>
      <h2 class="section-title">2. KPIs & Visualisations (Apache ECharts)</h2>
      <p class="section-desc">
        Grille 12 colonnes · 4 KPI cards avec sparkline, aire 2/3, donut 1/3, quartiers, entonnoir et heatmap.
      </p>
    </div>
  </header>

  <div class="ds-grid">
    {#each DEMO_KPIS as kpi (kpi.id)}
      <div class="ds-col-3">
        <KpiCard
          label={kpi.label}
          value={kpi.value}
          delta={kpi.delta}
          deltaTone={kpi.id === "moderation" ? "ok" : undefined}
          periodLabel={kpi.periodLabel}
          tone={kpi.tone}
          sparkline={kpi.sparkline}
          {theme}
        />
      </div>
    {/each}

    <div class="ds-col-8">
      <ChartCard
        title="Croissance DaloaMarket"
        subtitle="Annonces créées et inscriptions · démo 30 j"
        {loading}
      >
        {#snippet actions()}
          <div class="range-pills" role="group" aria-label="Période du graphique">
            <button
              type="button"
              class="ds-btn ds-btn-sm"
              class:ds-btn-primary={rangeDays === 7}
              class:ds-btn-subtle={rangeDays !== 7}
              onclick={() => (rangeDays = 7)}
            >
              7 j
            </button>
            <button
              type="button"
              class="ds-btn ds-btn-sm"
              class:ds-btn-primary={rangeDays === 30}
              class:ds-btn-subtle={rangeDays !== 30}
              onclick={() => (rangeDays = 30)}
            >
              30 j
            </button>
          </div>
        {/snippet}
        <EChart option={areaOption} height={240} ariaLabel="Évolution annonces et inscriptions" />
      </ChartCard>
    </div>

    <div class="ds-col-4">
      <ChartCard title="Commandes par statut" subtitle="Répartition sur 17 commandes" {loading}>
        <EChart option={donutOption} height={240} ariaLabel="Répartition des commandes par statut" />
      </ChartCard>
    </div>

    <div class="ds-col-6">
      <ChartCard title="Top quartiers — Daloa" subtitle="Annonces actives par quartier" {loading}>
        <EChart option={districtsOption} height={235} ariaLabel="Top quartiers de Daloa" />
      </ChartCard>
    </div>

    <div class="ds-col-6">
      <ChartCard title="Entonnoir de conversion" subtitle="Vues → Favoris → Messages → Commandes" {loading}>
        <EChart option={funnelOption} height={235} ariaLabel="Entonnoir de conversion DaloaMarket" />
      </ChartCard>
    </div>

    <div class="ds-col-12">
      <ChartCard title="Activité horaire (Heatmap)" subtitle="Événements par jour de semaine et tranche de 2 h" {loading}>
        <EChart option={heatmapOption} height={210} ariaLabel="Heatmap activité par jour et heure" />
      </ChartCard>
    </div>
  </div>
</section>

<style>
  .showcase-section { display: flex; flex-direction: column; gap: 16px; }
  .section-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 12px; }
  .section-title { margin: 0; font-size: 16px; font-weight: 600; color: var(--text); letter-spacing: -0.01em; }
  .section-desc { margin: 2px 0 0; font-size: 13px; color: var(--muted); }
  .range-pills { display: inline-flex; gap: 6px; }
</style>
