import type { EChartsOption } from "echarts";
import {
  buildDonutChartOption,
  buildFunnelOption,
  buildHeatmapOption,
  buildHorizontalBarOption,
} from "../design-system/chart-builders";
import {
  buildAreaChartOption,
  type ChartThemeMode,
  type StatusTone,
} from "../design-system/chart-theme";
import type {
  AreaWidgetData,
  BarWidgetData,
  DonutWidgetData,
  FunnelWidgetData,
  HeatmapWidgetData,
} from "../data-source/generated-types";

const WEEK_DAYS = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"] as const;
const DAY_HOURS = Array.from({ length: 24 }, (_, idx) => `${String(idx).padStart(2, "0")}h`);

const STATUS_SLICE_TONES: ReadonlyArray<[string, StatusTone]> = [
  ["completed", "ok"],
  ["delivered", "ok"],
  ["released", "ok"],
  ["confirmed", "ok"],
  ["active", "ok"],
  ["paid", "ok"],
  ["pending", "warn"],
  ["funded", "accent"],
  ["in_transit", "accent"],
  ["failed", "danger"],
  ["cancelled", "danger"],
  ["disputed", "danger"],
  ["refunded", "muted"],
];

function inferStatusTone(label: string, index: number): StatusTone {
  const lower = label.trim().toLowerCase();
  const matched = STATUS_SLICE_TONES.find(([key]) => lower.includes(key));
  if (matched) return matched[1];
  const cycle: StatusTone[] = ["accent", "ok", "warn", "muted"];
  return cycle[index % cycle.length];
}

/**
 * Construit l'option ECharts multi-séries d'un graphique en aires en alignant tous les buckets datés.
 */
export function buildWidgetAreaOption(
  widget: AreaWidgetData,
  theme: ChartThemeMode,
): EChartsOption | null {
  const bucketSet = new Set<string>();
  for (const serie of widget.series) {
    for (const pt of serie.points) bucketSet.add(pt.bucket);
  }
  const buckets = [...bucketSet].sort();
  if (buckets.length === 0) return null;

  const series = widget.series.slice(0, 2).map((serie, idx) => {
    const byBucket = new Map(serie.points.map((pt) => [pt.bucket, pt.value]));
    return {
      name: serie.name,
      values: buckets.map((bucket) => byBucket.get(bucket) ?? 0),
      colorIndex: (idx === 0 ? 1 : 2) as 1 | 2,
    };
  });

  return buildAreaChartOption({
    labels: buckets.map((b) => b.slice(5)),
    series,
    theme,
  });
}

/**
 * Construit l'option Donut d'une répartition de table (statuts, types, modes).
 */
export function buildWidgetDonutOption(
  widget: DonutWidgetData,
  theme: ChartThemeMode,
): EChartsOption | null {
  if (widget.slices.length === 0) return null;
  return buildDonutChartOption({
    slices: widget.slices.map((slice, idx) => ({
      name: slice.label,
      value: slice.value,
      tone: inferStatusTone(slice.label, idx),
    })),
    centerLabel: widget.centerLabel,
    theme,
  });
}

/**
 * Construit l'option Bar chart horizontal pour les top dimensions (quartiers, catégories).
 */
export function buildWidgetBarOption(
  widget: BarWidgetData,
  theme: ChartThemeMode,
): EChartsOption | null {
  if (widget.slices.length === 0) return null;
  return buildHorizontalBarOption({
    items: widget.slices.map((slice) => ({ label: slice.label, value: slice.value })),
    unit: widget.unit,
    theme,
  });
}

/**
 * Construit l'option Heatmap jour × heure pour un tableau d'horodatages.
 */
export function buildWidgetHeatmapOption(
  widget: HeatmapWidgetData,
  theme: ChartThemeMode,
): EChartsOption | null {
  if (widget.cells.length === 0) return null;
  return buildHeatmapOption({
    days: WEEK_DAYS,
    hours: DAY_HOURS,
    cells: widget.cells.map((cell) => [cell.hour, cell.day, cell.value] as const),
    theme,
  });
}

/**
 * Construit l'option d'entonnoir de conversion depuis les étapes agrégées.
 */
export function buildWidgetFunnelOption(
  widget: FunnelWidgetData,
  theme: ChartThemeMode,
): EChartsOption | null {
  if (widget.steps.length === 0) return null;
  return buildFunnelOption({
    steps: widget.steps.map((s) => ({ label: s.label, value: s.value })),
    theme,
  });
}
