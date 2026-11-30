<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import type { AccessMode, DataSourceKind, DiscoveredDatabase, HealthReport } from "../data-source/generated-types";

  interface Props {
    candidates: readonly DiscoveredDatabase[];
    testReports: Readonly<Record<string, HealthReport>>;
    busyCandidateId: string | null;
    kindLabel: (kind: DataSourceKind) => string;
    onTest: (candidateId: string) => void;
    onConnect: (candidateId: string, suggestedName: string, mode: AccessMode) => void;
  }

  let {
    candidates,
    testReports,
    busyCandidateId,
    kindLabel,
    onTest,
    onConnect,
  }: Props = $props();

  let accessModeByCandidate = $state<Record<string, AccessMode>>({});

  function getMode(candidateId: string): AccessMode {
    return accessModeByCandidate[candidateId] ?? "readOnly";
  }
</script>

<section class="ds-card section-block">
  <header class="block-head">
    <h3>Bases détectées en attente de validation ({candidates.length})</h3>
    <span class="hint">Aucune connexion automatique sans votre accord</span>
  </header>

  {#if candidates.length === 0}
    <EmptyState
      icon="inbox"
      title="Aucun candidat détecté"
      description="Cliquez sur « Scanner les workspaces » ou importez un fichier .env*."
    />
  {:else}
    <div class="ds-list-group">
      {#each candidates as cand (cand.candidateId)}
        {@const report = testReports[cand.candidateId]}
        <div class="ds-list-row conn-row">
          <div class="conn-main">
            <div class="conn-title-line">
              <strong>{cand.suggestedName}</strong>
              <Badge tone="neutral" size="sm">{kindLabel(cand.kind)}</Badge>
              {#if cand.alreadyConnected}
                <Badge tone="ok" dot size="sm">Déjà connectée</Badge>
              {:else if report}
                <Badge tone={report.ok ? "ok" : "danger"} dot size="sm">
                  {report.ok ? `Test OK (${report.latencyMs} ms)` : "Échec test"}
                </Badge>
              {:else}
                <Badge tone="warn" size="sm">Trouvée</Badge>
              {/if}
            </div>

            <div class="conn-meta">
              <span class="mono">{cand.hostSummary}</span>
              <span>· {cand.detectedFrom}</span>
              {#if cand.envVarNames.length > 0}
                <span class="mono">· {cand.envVarNames.join(", ")}</span>
              {/if}
            </div>

            {#if report?.error}
              <div class="conn-err">{report.error}</div>
            {/if}
          </div>

          <div class="conn-actions">
            {#if cand.hasCredentials}
              <select
                class="ds-select mode-select"
                aria-label="Mode d'accès pour {cand.suggestedName}"
                value={getMode(cand.candidateId)}
                onchange={(e) => {
                  const mode = (e.currentTarget.value === "readWrite" ? "readWrite" : "readOnly") as AccessMode;
                  accessModeByCandidate = { ...accessModeByCandidate, [cand.candidateId]: mode };
                }}
              >
                <option value="readOnly">Lecture seule</option>
                <option value="readWrite">Lecture + Écriture</option>
              </select>

              <button
                type="button"
                class="ds-btn ds-btn-subtle ds-btn-sm"
                disabled={busyCandidateId === cand.candidateId}
                onclick={() => onTest(cand.candidateId)}
              >
                Tester
              </button>
              <button
                type="button"
                class="ds-btn ds-btn-primary ds-btn-sm"
                disabled={busyCandidateId === cand.candidateId}
                onclick={() => onConnect(cand.candidateId, cand.suggestedName, getMode(cand.candidateId))}
              >
                Connecter
              </button>
            {:else}
              <Badge tone="neutral" size="sm">Importer .env requis</Badge>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .section-block { display: flex; flex-direction: column; gap: 12px; }
  .block-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .block-head h3 { margin: 0; font-size: 14px; font-weight: 600; }
  .hint { font-size: 12px; color: var(--muted); }
  .conn-row { flex-wrap: wrap; }
  .conn-main { min-width: 240px; flex: 1; display: flex; flex-direction: column; gap: 4px; }
  .conn-title-line { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .conn-meta { font-size: 12px; color: var(--muted); display: flex; flex-wrap: wrap; gap: 6px; }
  .conn-err { font-size: 12px; color: var(--danger-text); }
  .conn-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .mode-select { height: 28px; font-size: 12px; }
</style>
