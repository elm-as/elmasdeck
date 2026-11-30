import type { EChartsOption } from "echarts";
import {
  baseTooltip,
  getChartPalette,
  hexToRgba,
  resolveToneColor,
  type ChartThemeMode,
  type StatusTone,
} from "./chart-theme";

/**
 * Construit un Donut ECharts avec total centré (couleurs sémantiques réservées aux statuts).
 */
export function buildDonutChartOption(input: {
  slices: ReadonlyArray<{ name: string; value: number; tone?: StatusTone }>;
  centerLabel: string;
  theme: ChartThemeMode;
}): EChartsOption {
  const palette = getChartPalette(input.theme);
  const total = input.slices.reduce((sum, slice) => sum + slice.value, 0);

  return {
    animationDuration: 200,
    tooltip: { ...baseTooltip(palette), trigger: "item", formatter: "{b} : <strong>{c}</strong> ({d}%)" },
    legend: {
      bottom: 0,
      icon: "circle",
      itemWidth: 8,
      itemHeight: 8,
      itemGap: 14,
      textStyle: { color: palette.muted, fontSize: 11.5 },
    },
    title: {
      text: String(total),
      subtext: input.centerLabel,
      left: "center",
      top: "35%",
      itemGap: 2,
      textStyle: {
        color: palette.text,
        fontSize: 26,
        fontWeight: 600,
        fontFamily: "Inter, system-ui, sans-serif",
      },
      subtextStyle: {
        color: palette.muted,
        fontSize: 11.5,
        fontFamily: "Inter, system-ui, sans-serif",
      },
    },
    series: [
      {
        type: "pie",
        radius: ["56%", "76%"],
        center: ["50%", "44%"],
        avoidLabelOverlap: true,
        itemStyle: { borderColor: palette.surface, borderWidth: 2, borderRadius: 4 },
        label: { show: false },
        data: input.slices.map((slice) => ({
          name: slice.name,
          value: slice.value,
          itemStyle: { color: resolveToneColor(palette, slice.tone ?? "accent") },
        })),
      },
    ],
  };
}

/**
 * Construit un bar chart horizontal (top quartiers, catégories ou raisons feedback).
 */
export function buildHorizontalBarOption(input: {
  items: ReadonlyArray<{ label: string; value: number }>;
  unit?: string;
  theme: ChartThemeMode;
}): EChartsOption {
  const palette = getChartPalette(input.theme);
  const ordered = [...input.items].reverse();
  const suffix = input.unit ? ` ${input.unit}` : "";

  return {
    animationDuration: 200,
    grid: { left: 108, right: 32, top: 8, bottom: 16 },
    tooltip: {
      ...baseTooltip(palette),
      trigger: "axis",
      axisPointer: { type: "none" },
      formatter: (params: unknown) => {
        const first = Array.isArray(params) ? params[0] : params;
        const item = first as { name?: string; value?: number };
        return `${item.name ?? ""} : <strong>${item.value ?? 0}${suffix}</strong>`;
      },
    },
    xAxis: {
      type: "value",
      splitNumber: 4,
      axisLine: { show: false },
      axisTick: { show: false },
      splitLine: { lineStyle: { color: palette.gridLine } },
      axisLabel: { color: palette.muted, fontSize: 11 },
    },
    yAxis: {
      type: "category",
      data: ordered.map((item) => item.label),
      axisLine: { show: false },
      axisTick: { show: false },
      axisLabel: { color: palette.text, fontSize: 12 },
    },
    series: [
      {
        type: "bar",
        data: ordered.map((item) => item.value),
        barWidth: 12,
        itemStyle: { color: palette.vizPrimary, borderRadius: [0, 5, 5, 0] },
      },
    ],
  };
}

/**
 * Construit une heatmap jour × heure pour l'activité des événements.
 */
export function buildHeatmapOption(input: {
  days: readonly string[];
  hours: readonly string[];
  cells: ReadonlyArray<readonly [number, number, number]>;
  theme: ChartThemeMode;
}): EChartsOption {
  const palette = getChartPalette(input.theme);
  const maxVal = input.cells.reduce((max, [, , val]) => (val > max ? val : max), 1);

  return {
    animationDuration: 200,
    grid: { left: 42, right: 12, top: 8, bottom: 26 },
    tooltip: {
      ...baseTooltip(palette),
      position: "top",
      formatter: (params: unknown) => {
        const p = params as { value?: [number, number, number] };
        if (!p.value) return "";
        const [hourIdx, dayIdx, count] = p.value;
        return `${input.days[dayIdx] ?? ""} ${input.hours[hourIdx] ?? ""} : <strong>${count} évts</strong>`;
      },
    },
    xAxis: {
      type: "category",
      data: [...input.hours],
      axisLine: { show: false },
      axisTick: { show: false },
      axisLabel: { color: palette.muted, fontSize: 11, interval: 2 },
    },
    yAxis: {
      type: "category",
      data: [...input.days],
      axisLine: { show: false },
      axisTick: { show: false },
      axisLabel: { color: palette.muted, fontSize: 11 },
    },
    visualMap: {
      show: false,
      min: 0,
      max: maxVal,
      inRange: {
        color: [
          hexToRgba(palette.vizPrimary, 0.08),
          hexToRgba(palette.vizPrimary, 0.35),
          hexToRgba(palette.vizPrimary, 0.68),
          palette.vizPrimary,
        ],
      },
    },
    series: [
      {
        type: "heatmap",
        data: input.cells.map(([h, d, v]) => [h, d, v]),
        itemStyle: { borderColor: palette.surface, borderWidth: 2, borderRadius: 3 },
      },
    ],
  };
}

/**
 * Construit un graphe d'entonnoir simple (vues → favoris → messages → commandes).
 */
export function buildFunnelOption(input: {
  steps: ReadonlyArray<{ label: string; value: number }>;
  theme: ChartThemeMode;
}): EChartsOption {
  const palette = getChartPalette(input.theme);
  const firstValue = Math.max(input.steps[0]?.value ?? 1, 1);

  return {
    animationDuration: 200,
    grid: { left: 104, right: 104, top: 10, bottom: 10 },
    tooltip: { ...baseTooltip(palette), trigger: "axis", axisPointer: { type: "none" } },
    xAxis: { type: "value", show: false, max: firstValue },
    yAxis: {
      type: "category",
      inverse: true,
      data: input.steps.map((s) => s.label),
      axisLine: { show: false },
      axisTick: { show: false },
      axisLabel: { color: palette.text, fontSize: 12.5, fontWeight: 500 },
    },
    series: [
      {
        type: "bar",
        barWidth: 20,
        data: input.steps.map((step, index) => ({
          value: step.value,
          itemStyle: {
            color: index === 0 ? palette.vizSecondary : palette.vizPrimary,
            opacity: Math.max(0.45, 1 - index * 0.14),
            borderRadius: [0, 6, 6, 0],
          },
        })),
        label: {
          show: true,
          position: "right",
          color: palette.muted,
          fontSize: 11.5,
          formatter: (params: unknown) => {
            const p = params as { value?: number };
            const val = p.value ?? 0;
            const rate = ((val / firstValue) * 100).toFixed(1).replace(".", ",");
            return `${val} (${rate} %)`;
          },
        },
      },
    ],
  };
}

