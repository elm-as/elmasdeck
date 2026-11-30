<script lang="ts">
  import EmptyState from "../shell/EmptyState.svelte";
  import StatusBadge from "../shell/StatusBadge.svelte";
  import type { IncidentRecord } from "./infrastructure-types";

  interface Props {
    records: readonly IncidentRecord[];
    onClearResolved: () => void;
    onRunProbes: () => void;
  }

  let { records, onClearResolved, onRunProbes }: Props = $props();

  let scope = $state<"all" | "active" | "resolved">("all");

  let activeCount = $derived(records.filter((r) => r.resolvedAt === null).length);
  let resolvedCount = $derived(records.filter((r) => r.resolvedAt !== null).length);

  let visible = $derived(
    records.filter((r) => {
      if (scope === "active") return r.resolvedAt === null;
      if (scope === "resolved") return r.resolvedAt !== null;
      return true;
    }),
  );

  function formatStamp(iso: string | null): string {
    if (!iso) return "En cours";
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return iso;
    return d.toLocaleString("fr-FR", {
      day: "2-digit",
      month: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    });
  }

  function kindLabel(kind: IncidentRecord["kind"]): string {
    if (kind === "http_error") return "Erreur HTTP";
    if (kind === "network_error") return "Réseau / DNS";
    if (kind === "deploy_error") return "Build Netlify";
    return "Service Cloud";
  }
</script>

<section class="view">
  <header class="view-toolbar">
    <div class="view-toolbar-group">
      <div class="segmented" role="group" aria-label="Filtrer l'historique d'incidents">
        <button type="button" class:active={scope === "all"} onclick={() => (scope = "all")}>
          Tous <span class="tabular">{records.length}</span>
        </button>
        <button type="button" class:active={scope === "active"} onclick={() => (scope = "active")}>
          Actifs <span class="tabular">{activeCount}</span>
        </button>
        <button type="button" class:active={scope === "resolved"} onclick={() => (scope = "resolved")}>
          Résolus <span class="tabular">{resolvedCount}</span>
        </button>
      </div>
    </div>

    <div class="view-toolbar-group">
      {#if resolvedCount > 0}
        <button type="button" class="btn btn-ghost" onclick={onClearResolved}>
          Purger les résolus
        </button>
      {/if}
      <button type="button" class="btn btn-soft" onclick={onRunProbes}>
        Revérifier maintenant
      </button>
    </div>
  </header>

  <div class="view-body inc-pad">
    {#if visible.length === 0}
      <EmptyState
        icon="check"
        title="Aucun incident enregistré"
        description="Les erreurs HTTP, coupures réseau, échecs de build Netlify et alertes Cloud observés apparaîtront automatiquement ici."
      />
    {:else}
      <div class="surface-card table-frame">
        <table class="data-table">
        <thead>
          <tr>
            <th>État</th>
            <th>Catégorie</th>
            <th>Cible</th>
            <th>Diagnostic technique</th>
            <th>Détecté</th>
            <th>Résolu</th>
          </tr>
        </thead>
        <tbody>
          {#each visible as rec (rec.id)}
            <tr>
              <td>
                {#if rec.resolvedAt === null}
                  <StatusBadge tone={rec.severity === "critical" ? "err" : "warn"} dot>
                    Actif
                  </StatusBadge>
                {:else}
                  <StatusBadge tone="ok" dot>Résolu</StatusBadge>
                {/if}
              </td>
              <td>
                <StatusBadge tone="neutral">{kindLabel(rec.kind)}</StatusBadge>
              </td>
              <td class="cell-title tabular">{rec.target}</td>
              <td class="cell-sub">{rec.message}</td>
              <td class="cell-sub tabular">{formatStamp(rec.detectedAt)}</td>
              <td class="cell-sub tabular">{formatStamp(rec.resolvedAt)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      </div>
    {/if}
  </div>
</section>

<style>
  .inc-pad { padding: 16px 20px 28px; }
  .table-frame { overflow: hidden; }
</style>
