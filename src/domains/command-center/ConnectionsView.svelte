<script lang="ts">
  import Badge from "../design-system/Badge.svelte";
  import EmptyState from "../design-system/EmptyState.svelte";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type { AccessMode, DataSourceKind } from "../data-source/generated-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import DiscoveredCandidatesList from "./DiscoveredCandidatesList.svelte";

  interface Props {
    dataSources: DataSourceSession;
    workspaceRoots: readonly string[];
    toasts: ToastController;
    onOpenProject: (connectionId: string) => void;
  }

  let { dataSources, workspaceRoots, toasts, onOpenProject }: Props = $props();
  let confirmDeleteId = $state<string | null>(null);

  function kindLabel(kind: DataSourceKind): string {
    if (kind === "postgres") return "PostgreSQL";
    if (kind === "supabaseRest") return "Supabase REST";
    if (kind === "mysql") return "MySQL";
    return "SQLite";
  }

  async function handleScan(): Promise<void> {
    if (workspaceRoots.length === 0) {
      toasts.push({
        tone: "warn",
        title: "Aucun workspace configuré",
        description: "Ajoutez un dossier racine dans Paramètres → Général & Workspaces.",
      });
      return;
    }
    const found = await dataSources.scanWorkspaces(workspaceRoots);
    toasts.push({
      tone: found.length > 0 ? "ok" : "neutral",
      title: "Scan terminé",
      description: `${found.length} source(s) potentielle(s) détectée(s).`,
    });
  }

  async function handleImportEnv(): Promise<void> {
    const imported = await dataSources.importEnvFromPicker();
    if (imported.length > 0) {
      toasts.push({
        tone: "ok",
        title: "Fichier .env analysé",
        description: `${imported.length} source(s) prête(s) à être testée(s) et connectée(s).`,
      });
    }
  }

  async function handleTest(candidateId: string): Promise<void> {
    const report = await dataSources.testCandidate(candidateId);
    if (!report) return;
    toasts.push({
      tone: report.ok ? "ok" : "danger",
      title: report.ok ? "Test de connexion réussi" : "Échec du test de connexion",
      description: report.ok
        ? `${report.serverVersion ?? "Base joignable"} (${report.latencyMs} ms)`
        : (report.error ?? "Connexion refusée"),
    });
  }

  async function handleConnect(candidateId: string, suggestedName: string, mode: AccessMode): Promise<void> {
    const created = await dataSources.connectCandidate({
      candidateId,
      displayName: suggestedName,
      accessMode: mode,
    });
    if (created) {
      toasts.push({
        tone: "ok",
        title: `${created.name} connecté`,
        description: "Secret stocké dans le keychain OS. Le .env d'origine n'est plus relu.",
      });
    }
  }

  async function handleDelete(connectionId: string): Promise<void> {
    const ok = await dataSources.removeConnection(connectionId);
    confirmDeleteId = null;
    if (ok) {
      toasts.push({
        tone: "neutral",
        title: "Connexion supprimée",
        description: "Profil retiré de connections.toml et secret effacé du keychain OS.",
      });
    }
  }
</script>

<div class="conn-view">
  <div class="ds-card security-banner">
    <div class="banner-copy">
      <div class="banner-head">
        <AppIcon name="shield" size={16} />
        <strong>Sécurité & stockage des secrets</strong>
      </div>
      <p>
        Mode <strong>Lecture seule</strong> par défaut. Après validation, les identifiants sont copiés dans le
        <strong>Keychain de l'OS</strong> (jamais dans le bundle ni dans <span class="mono">connections.toml</span>).
        Pour PostgreSQL/Supabase, créez un rôle dédié <span class="mono">deck_readonly</span>
        avec uniquement <span class="mono">GRANT SELECT</span>.
      </p>
    </div>

    <div class="banner-actions">
      <button
        type="button"
        class="ds-btn ds-btn-primary ds-btn-sm"
        disabled={dataSources.isScanning}
        onclick={() => void handleScan()}
      >
        <AppIcon name="search" size={14} />
        <span>{dataSources.isScanning ? "Scan…" : "Scanner les workspaces"}</span>
      </button>

      <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => void handleImportEnv()}>
        <AppIcon name="plus" size={14} />
        <span>Importer un .env</span>
      </button>
    </div>
  </div>

  {#if dataSources.error}
    <div class="err-box" role="alert">{dataSources.error}</div>
  {/if}

  <section class="ds-card section-block">
    <header class="block-head">
      <h3>Sources connectées ({dataSources.connections.length})</h3>
      <span class="mono hint">connections.toml</span>
    </header>

    {#if dataSources.connections.length === 0}
      <EmptyState
        icon="database"
        title="Aucune source connectée"
        description="Lancez un scan de vos workspaces ou importez un fichier .env ci-dessus."
      />
    {:else}
      <div class="ds-list-group">
        {#each dataSources.connections as conn (conn.id)}
          <div class="ds-list-row conn-row">
            <div class="conn-main">
              <div class="conn-title-line">
                <strong>{conn.name}</strong>
                <Badge tone={conn.status === "connected" ? "ok" : "danger"} dot size="sm">
                  {conn.status === "connected" ? "Connectée" : "Erreur"}
                </Badge>
                <Badge tone="neutral" size="sm">{kindLabel(conn.kind)}</Badge>
                <Badge tone={conn.accessMode === "readOnly" ? "accent" : "warn"} size="sm">
                  {conn.accessMode === "readOnly" ? "Lecture seule" : "Écriture"}
                </Badge>
              </div>
              <div class="conn-meta">
                <span class="mono">{conn.hostSummary}</span>
                <span>· source : {conn.sourceHint}</span>
                {#if conn.lastLatencyMs !== null}
                  <span class="tabular-nums">· {conn.lastLatencyMs} ms</span>
                {/if}
              </div>
              {#if conn.lastError}
                <div class="conn-err">{conn.lastError}</div>
              {/if}
            </div>

            <div class="conn-actions">
              <button type="button" class="ds-btn ds-btn-subtle ds-btn-sm" onclick={() => onOpenProject(conn.id)}>
                Ouvrir
              </button>
              {#if confirmDeleteId === conn.id}
                <button type="button" class="ds-btn ds-btn-danger ds-btn-sm" onclick={() => void handleDelete(conn.id)}>
                  Confirmer
                </button>
                <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => (confirmDeleteId = null)}>
                  Annuler
                </button>
              {:else}
                <button type="button" class="ds-btn ds-btn-ghost ds-btn-sm" onclick={() => (confirmDeleteId = conn.id)}>
                  Supprimer
                </button>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </section>

  <DiscoveredCandidatesList
    candidates={dataSources.discovered}
    testReports={dataSources.testReports}
    busyCandidateId={dataSources.busyCandidateId}
    {kindLabel}
    onTest={(id) => void handleTest(id)}
    onConnect={(id, name, mode) => void handleConnect(id, name, mode)}
  />
</div>

<style>
  .conn-view { display: flex; flex-direction: column; gap: 16px; }
  .security-banner { display: flex; align-items: center; justify-content: space-between; gap: 16px; flex-wrap: wrap; background: var(--surface); }
  .banner-copy { flex: 1; min-width: 260px; }
  .banner-head { display: flex; align-items: center; gap: 8px; color: var(--text); font-size: 13.5px; margin-bottom: 6px; }
  .banner-copy p { margin: 0; font-size: 12.5px; color: var(--muted); line-height: 1.5; }
  .banner-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .err-box { padding: 10px 14px; border-radius: 8px; background: var(--danger-dim); border: 1px solid var(--danger-border); color: var(--danger-text); font-size: 13px; }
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
</style>
