<script lang="ts">
  import type { BookingRecord } from "../calendar/generated-types";
  import ChartCard from "../design-system/ChartCard.svelte";
  import EChart from "../design-system/EChart.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import KpiCard from "../design-system/KpiCard.svelte";
  import { buildDonutChartOption } from "../design-system/chart-builders";
  import { buildAreaChartOption, type ChartThemeMode, type StatusTone } from "../design-system/chart-theme";
  import { formatNumber } from "../design-system/formatters";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type { DocPageSummary } from "../docs/generated-types";
  import type { FocusSummary } from "../focus/generated-types";
  import type { IncidentRecord } from "../infrastructure/infrastructure-types";
  import type { IssueRecord } from "../issues/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import CommandCenterPanels from "./CommandCenterPanels.svelte";
  import CommandCenterWorkspaceStrip from "./CommandCenterWorkspaceStrip.svelte";

  interface Props {
    dataSources: DataSourceSession;
    workspaceRoots: readonly string[];
    activeIncidents: readonly IncidentRecord[];
    theme: ChartThemeMode;
    issues?: readonly IssueRecord[];
    docPages?: readonly DocPageSummary[];
    bookings?: readonly BookingRecord[];
    focusSummary?: FocusSummary;
    onOpenConnections: () => void;
    onOpenProject: (connectionId: string) => void;
    onOpenAudit: () => void;
    onOpenIssues?: () => void;
    onOpenDoc?: (pageId: string | null) => void;
    onOpenCalendar?: () => void;
    onOpenFocus?: () => void;
  }

  let {
    dataSources,
    workspaceRoots,
    activeIncidents,
    theme,
    issues = [],
    docPages = [],
    bookings = [],
    focusSummary,
    onOpenConnections,
    onOpenProject,
    onOpenAudit,
    onOpenIssues = () => {},
    onOpenDoc = () => {},
    onOpenCalendar = () => {},
    onOpenFocus,
  }: Props = $props();

  let summary = $derived(dataSources.summary);
  let hasConnections = $derived(dataSources.connections.length > 0);
  let totalAlerts = $derived(summary.alerts.length + activeIncidents.length);

  let areaOption = $derived.by(() => {
    const firstSeries = summary.activitySeries[0];
    if (!firstSeries || firstSeries.points.length === 0) return null;
    return buildAreaChartOption({
      labels: firstSeries.points.map((p) => p.bucket.slice(5)),
      series: [{ name: firstSeries.name, values: firstSeries.points.map((p) => p.value), colorIndex: 1 }],
      theme,
    });
  });

  let donutOption = $derived.by(() => {
    if (summary.sourceBreakdown.length === 0) return null;
    const tones: StatusTone[] = ["accent", "ok", "warn", "muted"];
    return buildDonutChartOption({
      slices: summary.sourceBreakdown.map((s, idx) => ({
        name: s.label,
        value: s.value,
        tone: tones[idx % tones.length],
      })),
      centerLabel: "Lignes est.",
      theme,
    });
  });
</script>

<section class="cc-page">
  <header class="cc-head">
    <div>
      <h1 class="cc-title">Command Center</h1>
      <p class="cc-sub">
        Agrégation temps réel de vos projets et bases de données connectées (zéro donnée simulée).
      </p>
    </div>

    <div class="cc-actions">
      <button
        type="button"
        class="ds-btn ds-btn-subtle ds-btn-sm"
        disabled={dataSources.isScanning || workspaceRoots.length === 0}
        onclick={() => void dataSources.scanWorkspaces(workspaceRoots)}
      >
        <AppIcon name="search" size={14} />
        <span>{dataSources.isScanning ? "Scan…" : "Scanner workspaces"}</span>
      </button>

      <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={onOpenConnections}>
        <AppIcon name="database" size={14} />
        <span>Connexions</span>
      </button>

      <button
        type="button"
        class="ds-btn ds-btn-primary ds-btn-sm"
        disabled={dataSources.isLoadingSummary}
        onclick={() => void dataSources.refreshAll()}
      >
        <AppIcon name="refresh" size={14} />
        <span>Actualiser</span>
      </button>
    </div>
  </header>

  {#if dataSources.error}
    <div class="cc-error" role="alert"><span>{dataSources.error}</span></div>
  {/if}

  {#if !hasConnections}
    <article class="ds-card onboarding-card">
      <EmptyState
        icon="database"
        title="Aucune base de données connectée"
        description={dataSources.discovered.length > 0
          ? `${dataSources.discovered.length} source(s) détectée(s) dans vos workspaces. Validez-les dans Connexions pour activer les métriques réelles.`
          : "Scannez vos workspaces ou importez un fichier .env dans Connexions pour connecter DaloaMarket, IvoireTVweb ou toute autre base PostgreSQL / MySQL / SQLite."}
        actionLabel="Configurer les connexions"
        onAction={onOpenConnections}
      />
    </article>
  {:else}
    <div class="ds-grid">
      <div class="ds-col-3">
        <KpiCard
          label="Sources connectées"
          value={`${summary.healthyCount}/${dataSources.connections.length}`}
          periodLabel="sources actives"
          tone={summary.errorCount > 0 ? "danger" : "ok"}
          {theme}
        />
      </div>
      <div class="ds-col-3">
        <KpiCard
          label="Tables introspectées"
          value={formatNumber(summary.totalTables)}
          periodLabel="schémas en cache 60 s"
          tone="accent"
          {theme}
        />
      </div>
      <div class="ds-col-3">
        <KpiCard
          label="Enregistrements estimés"
          value={formatNumber(summary.totalEstimatedRows)}
          periodLabel="tous projets confondus"
          tone="accent"
          {theme}
        />
      </div>
      <div class="ds-col-3">
        <KpiCard
          label="À traiter"
          value={formatNumber(totalAlerts)}
          periodLabel="alertes sources & HTTP"
          tone={totalAlerts > 0 ? "danger" : "ok"}
          {theme}
        />
      </div>

      <div class="ds-col-8">
        <ChartCard
          title="Activité quotidienne agrégée"
          subtitle="Comptage réel sur les colonnes horodatées (30 derniers jours)"
          loading={dataSources.isLoadingSummary}
          empty={!areaOption}
          emptyTitle="Aucune série temporelle détectée"
          emptyDescription="Connectez une source possédant une colonne created_at ou timestamp pour afficher la courbe."
        >
          {#if areaOption}
            <EChart option={areaOption} height={240} ariaLabel="Activité quotidienne agrégée" />
          {/if}
        </ChartCard>
      </div>

      <div class="ds-col-4">
        <ChartCard
          title="Volume par projet"
          subtitle="Estimation sur les sources connectées"
          loading={dataSources.isLoadingSummary}
          empty={!donutOption}
          emptyTitle="Aucune répartition disponible"
        >
          {#if donutOption}
            <EChart option={donutOption} height={240} ariaLabel="Répartition par source connectée" />
          {/if}
        </ChartCard>
      </div>

      <CommandCenterPanels
        connections={dataSources.connections}
        alerts={summary.alerts}
        {activeIncidents}
        recentAudit={summary.recentAudit}
        {onOpenProject}
        {onOpenAudit}
      />
    </div>
  {/if}

  <CommandCenterWorkspaceStrip
    {issues}
    {docPages}
    {bookings}
    {focusSummary}
    {onOpenIssues}
    {onOpenDoc}
    {onOpenCalendar}
    {onOpenFocus}
  />
</section>

<style>
  .cc-page { height: 100%; overflow-y: auto; padding: var(--page-margin); display: flex; flex-direction: column; gap: 20px; }
  .cc-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .cc-title { margin: 0; font-size: 20px; font-weight: 600; letter-spacing: -0.02em; }
  .cc-sub { margin: 4px 0 0; font-size: 13px; color: var(--muted); }
  .cc-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .cc-error { padding: 10px 14px; border-radius: 8px; background: var(--danger-dim); border: 1px solid var(--danger-border); color: var(--danger-text); font-size: 13px; }
  .onboarding-card { padding: 40px 24px; }
</style>
