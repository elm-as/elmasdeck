<script lang="ts">
  import * as echarts from "echarts";
  import type { EChartsOption } from "echarts";
  import { onMount } from "svelte";

  interface Props {
    option: EChartsOption;
    height?: number;
    ariaLabel: string;
  }

  let {
    option,
    height = 240,
    ariaLabel,
  }: Props = $props();

  let hostEl = $state<HTMLDivElement | null>(null);
  let instance = $state<echarts.ECharts | null>(null);

  onMount(() => {
    if (!hostEl) return;

    const chart = echarts.init(hostEl, undefined, { renderer: "canvas" });
    instance = chart;

    const observer = new ResizeObserver(() => {
      chart.resize();
    });
    observer.observe(hostEl);

    return () => {
      observer.disconnect();
      chart.dispose();
      instance = null;
    };
  });

  $effect(() => {
    if (!instance) return;
    const reducedMotion =
      typeof window !== "undefined" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;

    instance.setOption(
      {
        ...option,
        animation: reducedMotion ? false : (option.animation ?? true),
      },
      { notMerge: true },
    );
  });
</script>

<div
  bind:this={hostEl}
  class="ds-echart"
  style:height="{height}px"
  role="img"
  aria-label={ariaLabel}
></div>

<style>
  .ds-echart {
    width: 100%;
    min-width: 0;
  }
</style>
