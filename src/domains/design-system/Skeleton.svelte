<script lang="ts">
  interface Props {
    variant?: "kpi" | "chart" | "table" | "text";
    rows?: number;
  }

  let {
    variant = "text",
    rows = 4,
  }: Props = $props();

  let rowItems = $derived(Array.from({ length: rows }, (_, i) => i));
</script>

{#if variant === "kpi"}
  <div class="ds-card skel-card" aria-busy="true" aria-label="Chargement indicateur">
    <div class="skel-row">
      <div class="skel-bar w-45"></div>
      <div class="skel-pill"></div>
    </div>
    <div class="skel-bar h-lg w-55"></div>
    <div class="skel-bar h-sm w-100"></div>
  </div>
{:else if variant === "chart"}
  <div class="skel-chart" aria-busy="true" aria-label="Chargement graphique">
    <div class="skel-chart-bars">
      <span class="skel-col" style:height="42%"></span>
      <span class="skel-col" style:height="68%"></span>
      <span class="skel-col" style:height="54%"></span>
      <span class="skel-col" style:height="86%"></span>
      <span class="skel-col" style:height="62%"></span>
      <span class="skel-col" style:height="92%"></span>
      <span class="skel-col" style:height="74%"></span>
    </div>
    <div class="skel-bar w-45"></div>
  </div>
{:else if variant === "table"}
  <div class="skel-table" aria-busy="true" aria-label="Chargement tableau">
    <div class="skel-table-head">
      <div class="skel-bar w-25"></div>
      <div class="skel-bar w-20"></div>
      <div class="skel-bar w-15"></div>
      <div class="skel-bar w-20"></div>
    </div>
    {#each rowItems as idx (idx)}
      <div class="skel-table-row">
        <div class="skel-bar w-30"></div>
        <div class="skel-bar w-25"></div>
        <div class="skel-pill"></div>
        <div class="skel-bar w-15"></div>
      </div>
    {/each}
  </div>
{:else}
  <div class="skel-text" aria-busy="true" aria-label="Chargement contenu">
    {#each rowItems as idx (idx)}
      <div class="skel-bar" class:w-75={idx % 2 === 1} class:w-100={idx % 2 === 0}></div>
    {/each}
  </div>
{/if}

<style>
  .skel-card,
  .skel-chart,
  .skel-table,
  .skel-text {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .skel-row,
  .skel-table-head,
  .skel-table-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .skel-table-head {
    padding-bottom: 10px;
    border-bottom: 1px solid var(--border);
  }

  .skel-table-row {
    height: 44px;
    border-bottom: 1px solid var(--border);
  }

  .skel-chart {
    min-height: 210px;
    justify-content: flex-end;
  }

  .skel-chart-bars {
    flex: 1;
    display: flex;
    align-items: flex-end;
    gap: 12px;
    padding-top: 16px;
  }

  .skel-col,
  .skel-bar,
  .skel-pill {
    position: relative;
    overflow: hidden;
    background: var(--bg-track);
    border-radius: 6px;
  }

  .skel-col {
    flex: 1;
    border-radius: 6px 6px 2px 2px;
  }

  .skel-bar { height: 12px; }
  .skel-bar.h-sm { height: 8px; }
  .skel-bar.h-lg { height: 28px; border-radius: 8px; }
  .skel-pill { width: 58px; height: 20px; border-radius: 7px; }

  .w-15 { width: 15%; }
  .w-20 { width: 20%; }
  .w-25 { width: 25%; }
  .w-30 { width: 30%; }
  .w-45 { width: 45%; }
  .w-55 { width: 55%; }
  .w-75 { width: 75%; }
  .w-100 { width: 100%; }

  @media (prefers-reduced-motion: no-preference) {
    .skel-col::after,
    .skel-bar::after,
    .skel-pill::after {
      content: "";
      position: absolute;
      inset: 0;
      background: linear-gradient(90deg, transparent, var(--bg-hover), transparent);
      animation: ds-shimmer 1.4s infinite;
    }

    @keyframes ds-shimmer {
      from { transform: translateX(-100%); }
      to { transform: translateX(100%); }
    }
  }
</style>
