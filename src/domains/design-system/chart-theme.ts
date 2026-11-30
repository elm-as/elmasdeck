import type { EChartsOption } from "echarts";

export type ChartThemeMode = "dark" | "light";
export type StatusTone = "accent" | "ok" | "warn" | "danger" | "muted";

export interface ChartPalette {
  surface: string;
  surfaceElevated: string;
  border: string;
  text: string;
  muted: string;
  gridLine: string;
  accent: string;
  vizPrimary: string;
  vizSecondary: string;
  vizTertiary: string;
  ok: string;
  warn: string;
  danger: string;
}

const DARK_PALETTE: ChartPalette = {
  surface: "#141416",
  surfaceElevated: "#1B1B1E",
  border: "rgba(255, 255, 255, 0.10)",
  text: "#FAFAFA",
  muted: "#71717A",
  gridLine: "rgba(255, 255, 255, 0.055)",
  accent: "#FAFAFA",
  vizPrimary: "#FAFAFA",
  vizSecondary: "#10B981",
  vizTertiary: "#71717A",
  ok: "#22C55E",
  warn: "#F59E0B",
  danger: "#EF4444",
};

const LIGHT_PALETTE: ChartPalette = {
  surface: "#FFFFFF",
  surfaceElevated: "#F4F4F5",
  border: "#E4E4E7",
  text: "#111111",
  muted: "#71717A",
  gridLine: "rgba(17, 17, 17, 0.06)",
  accent: "#111111",
  vizPrimary: "#111111",
  vizSecondary: "#0D9488",
  vizTertiary: "#71717A",
  ok: "#16A34A",
  warn: "#D97706",
  danger: "#DC2626",
};

/**
 * Retourne les couleurs ECharts résolues selon le thème actif.
 */
export function getChartPalette(theme: ChartThemeMode): ChartPalette {
  return theme === "light" ? LIGHT_PALETTE : DARK_PALETTE;
}

/**
 * Résout une couleur de statut sémantique à partir de la palette active.
 */
export function resolveToneColor(palette: ChartPalette, tone: StatusTone): string {
  if (tone === "ok") return palette.ok;
  if (tone === "warn") return palette.warn;
  if (tone === "danger") return palette.danger;
  if (tone === "muted") return palette.vizTertiary;
  return palette.accent;
}

/**
 * Convertit un hex `#RRGGBB` en `rgba(r, g, b, alpha)` pour les dégradés doux ECharts.
 */
export function hexToRgba(hex: string, alpha: number): string {
  const clean = hex.replace("#", "");
  if (clean.length !== 6) return hex;
  const r = Number.parseInt(clean.slice(0, 2), 16);
  const g = Number.parseInt(clean.slice(2, 4), 16);
  const b = Number.parseInt(clean.slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

/**
 * Configuration de tooltip sombre/clair unifiée avec chiffres tabulaires.
 */
export function baseTooltip(palette: ChartPalette): Record<string, unknown> {
  return {
    backgroundColor: palette.surfaceElevated,
    borderColor: palette.border,
    borderWidth: 1,
    padding: [8, 11],
    textStyle: {
      color: palette.text,
      fontFamily: "Inter, system-ui, sans-serif",
      fontSize: 12,
    },
    extraCssText:
      "border-radius: 10px; box-shadow: 0 12px 28px rgba(0,0,0,0.35); font-variant-numeric: tabular-nums;",
  };
}

/**
 * Construit l'option ECharts d'une sparkline minimaliste pour `KpiCard`.
 */
export function buildSparklineOption(input: {
  values: readonly number[];
  tone?: "accent" | "ok" | "danger";
  theme: ChartThemeMode;
}): EChartsOption {
  const palette = getChartPalette(input.theme);
  const stroke = resolveToneColor(palette, input.tone ?? "accent");

  return {
    animationDuration: 200,
    grid: { left: 2, right: 2, top: 4, bottom: 2 },
    tooltip: { show: false },
    xAxis: { type: "category", show: false, boundaryGap: false, data: input.values.map((_, i) => i) },
    yAxis: { type: "value", show: false, min: (v) => v.min * 0.9, max: (v) => v.max * 1.05 },
    series: [
      {
        type: "line",
        data: [...input.values],
        smooth: 0.35,
        showSymbol: false,
        lineStyle: { width: 1.75, color: stroke },
        areaStyle: {
          color: {
            type: "linear",
            x: 0,
            y: 0,
            x2: 0,
            y2: 1,
            colorStops: [
              { offset: 0, color: hexToRgba(stroke, 0.24) },
              { offset: 1, color: hexToRgba(stroke, 0.0) },
            ],
          },
        },
      },
    ],
  };
}

/**
 * Construit l'option ECharts d'un graphe en aires multi-séries (1 accent + 1 couleur data-viz).
 */
export function buildAreaChartOption(input: {
  labels: readonly string[];
  series: ReadonlyArray<{ name: string; values: readonly number[]; colorIndex: 1 | 2 }>;
  theme: ChartThemeMode;
}): EChartsOption {
  const palette = getChartPalette(input.theme);

  return {
    animationDuration: 200,
    grid: { left: 40, right: 14, top: 28, bottom: 26, containLabel: false },
    tooltip: {
      ...baseTooltip(palette),
      trigger: "axis",
      axisPointer: { type: "line", lineStyle: { color: palette.border, width: 1 } },
    },
    legend: {
      right: 4,
      top: 0,
      itemWidth: 10,
      itemHeight: 3,
      itemGap: 18,
      textStyle: { color: palette.muted, fontSize: 12, fontFamily: "Inter, system-ui, sans-serif" },
    },
    xAxis: {
      type: "category",
      boundaryGap: false,
      data: [...input.labels],
      axisLine: { show: false },
      axisTick: { show: false },
      axisLabel: { color: palette.muted, fontSize: 11, margin: 10 },
    },
    yAxis: {
      type: "value",
      splitNumber: 4,
      axisLine: { show: false },
      axisTick: { show: false },
      splitLine: { lineStyle: { color: palette.gridLine } },
      axisLabel: { color: palette.muted, fontSize: 11 },
    },
    series: input.series.map((serie) => {
      const color = serie.colorIndex === 1 ? palette.vizPrimary : palette.vizSecondary;
      return {
        name: serie.name,
        type: "line",
        smooth: 0.32,
        showSymbol: false,
        symbolSize: 6,
        lineStyle: { width: 2, color },
        itemStyle: { color },
        areaStyle: {
          color: {
            type: "linear",
            x: 0,
            y: 0,
            x2: 0,
            y2: 1,
            colorStops: [
              { offset: 0, color: hexToRgba(color, 0.22) },
              { offset: 1, color: hexToRgba(color, 0.0) },
            ],
          },
        },
        data: [...serie.values],
      };
    }),
  };
}
