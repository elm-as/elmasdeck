<script lang="ts">
  import Badge from "../Badge.svelte";
  import { formatAbidjanDate, formatFcfa, maskSensitiveValue } from "../formatters";
  import type { ThemeMode } from "../theme-controller.svelte";

  interface Props {
    theme: ThemeMode;
  }

  let { theme }: Props = $props();

  interface TokenSwatch {
    name: string;
    varName: string;
    darkHex: string;
    lightHex: string;
    role: string;
  }

  const SURFACE_TOKENS: TokenSwatch[] = [
    { name: "Canvas", varName: "--bg", darkHex: "#0B0D12", lightHex: "#F5F7FA", role: "Fond principal" },
    { name: "Surface", varName: "--surface", darkHex: "#12151C", lightHex: "#FFFFFF", role: "Cartes 14px" },
    { name: "Surface 2", varName: "--surface-2", darkHex: "#171B24", lightHex: "#EEF1F6", role: "En-têtes & hover" },
    { name: "Texte", varName: "--text", darkHex: "#E6E8EE", lightHex: "#0F172A", role: "Corps & titres" },
    { name: "Muted", varName: "--muted", darkHex: "#8A90A0", lightHex: "#5B6476", role: "Labels 12px" },
  ];

  const SEMANTIC_TOKENS: TokenSwatch[] = [
    { name: "Accent / Viz 1", varName: "--accent", darkHex: "#6C7CFF", lightHex: "#4F5FE8", role: "Action & série 1" },
    { name: "Viz 2", varName: "--viz-2", darkHex: "#38BDF8", lightHex: "#0284C7", role: "Série analytique 2" },
    { name: "Sain (OK)", varName: "--ok", darkHex: "#34D399", lightHex: "#059669", role: "Statut validé" },
    { name: "Vigilance", varName: "--warn", darkHex: "#F59E0B", lightHex: "#D97706", role: "Escrow / attente" },
    { name: "Danger", varName: "--danger", darkHex: "#F87171", lightHex: "#DC2626", role: "Litige / erreur" },
  ];
</script>

<section id="fondations" class="showcase-section">
  <header class="section-head">
    <div>
      <h2 class="section-title">1. Fondations & Tokens</h2>
      <p class="section-desc">
        Palette sobre par défaut, 1 accent + 2 couleurs data-viz, vert/ambre/rouge réservés aux statuts.
      </p>
    </div>
    <Badge tone="accent" mono size="sm">Inter + JetBrains Mono</Badge>
  </header>

  <div class="ds-grid">
    <article class="ds-card ds-col-6">
      <h3 class="card-heading">Surfaces & hiérarchie</h3>
      <div class="swatch-list">
        {#each SURFACE_TOKENS as tok (tok.varName)}
          <div class="swatch-row">
            <span class="swatch-box" style:background="var({tok.varName})"></span>
            <div class="swatch-meta">
              <span class="swatch-name">{tok.name}</span>
              <span class="swatch-role">{tok.role}</span>
            </div>
            <code class="mono swatch-hex">{theme === "light" ? tok.lightHex : tok.darkHex}</code>
          </div>
        {/each}
      </div>
    </article>

    <article class="ds-card ds-col-6">
      <h3 class="card-heading">Accent, Data Viz & Statuts</h3>
      <div class="swatch-list">
        {#each SEMANTIC_TOKENS as tok (tok.varName)}
          <div class="swatch-row">
            <span class="swatch-box" style:background="var({tok.varName})"></span>
            <div class="swatch-meta">
              <span class="swatch-name">{tok.name}</span>
              <span class="swatch-role">{tok.role}</span>
            </div>
            <code class="mono swatch-hex">{theme === "light" ? tok.lightHex : tok.darkHex}</code>
          </div>
        {/each}
      </div>
    </article>

    <article class="ds-card ds-col-12 typo-panel">
      <div class="typo-item">
        <span class="typo-label">KPI 30 px semi-bold (Inter tabulaire)</span>
        <div class="typo-kpi tabular-nums">{formatFcfa(1250000)}</div>
      </div>
      <div class="typo-item">
        <span class="typo-label">Corps 14 px · Date Africa/Abidjan</span>
        <div class="typo-body tabular-nums">
          {formatAbidjanDate("2026-11-28T07:45:00Z", "datetime")}
        </div>
      </div>
      <div class="typo-item">
        <span class="typo-label">JetBrains Mono (IDs & PII masquée)</span>
        <div class="typo-mono-pair">
          <code class="mono">ORD-2026-017</code>
          <code class="mono">{maskSensitiveValue("07 48 92 12 34", "phone")}</code>
          <code class="mono">{maskSensitiveValue("154.68.12.42", "ip")}</code>
        </div>
      </div>
    </article>
  </div>
</section>

<style>
  .showcase-section { display: flex; flex-direction: column; gap: 16px; }
  .section-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .section-title { margin: 0; font-size: 16px; font-weight: 600; color: var(--text); letter-spacing: -0.01em; }
  .section-desc { margin: 2px 0 0; font-size: 13px; color: var(--muted); }
  .card-heading { margin: 0 0 14px; font-size: 13.5px; font-weight: 600; color: var(--text); }
  .swatch-list { display: flex; flex-direction: column; gap: 10px; }
  .swatch-row { display: flex; align-items: center; gap: 12px; padding: 8px 10px; border-radius: 9px; background: var(--surface-2); border: 1px solid var(--border); }
  .swatch-box { width: 28px; height: 28px; border-radius: 7px; border: 1px solid var(--border-strong); flex-shrink: 0; }
  .swatch-meta { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .swatch-name { font-size: 13px; font-weight: 500; color: var(--text); }
  .swatch-role { font-size: 11.5px; color: var(--muted); }
  .swatch-hex { font-size: 12px; color: var(--muted); }
  .typo-panel { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; }
  @media (max-width: 900px) { .typo-panel { grid-template-columns: 1fr; } }
  .typo-item { display: flex; flex-direction: column; gap: 6px; padding: 12px 14px; border-radius: 10px; background: var(--surface-2); border: 1px solid var(--border); }
  .typo-label { font-size: 12px; color: var(--muted); }
  .typo-kpi { font-size: 28px; font-weight: 600; letter-spacing: -0.025em; color: var(--text); line-height: 1.15; }
  .typo-body { font-size: 14px; font-weight: 500; color: var(--text); }
  .typo-mono-pair { display: flex; flex-wrap: wrap; gap: 10px; font-size: 12.5px; color: var(--accent-text); }
</style>
