<script lang="ts">
  import type { NetlifyDeploySummary, NetlifySiteSummary } from "./netlify-types";

  interface Props {
    site: NetlifySiteSummary;
    deploys: readonly NetlifyDeploySummary[];
    isLoading: boolean;
    isTriggeringBuild: boolean;
    errorMessage: string | null;
    onClose: () => void;
    onTriggerBuild: (siteId: string) => void;
    onOpenUrl: (url: string) => void;
  }

  let {
    site,
    deploys,
    isLoading,
    isTriggeringBuild,
    errorMessage,
    onClose,
    onTriggerBuild,
    onOpenUrl,
  }: Props = $props();

  function formatDate(iso: string): string {
    if (!iso) return "—";
    const parsed = new Date(iso);
    if (Number.isNaN(parsed.getTime())) return iso;
    return parsed.toLocaleString("fr-FR", {
      day: "2-digit",
      month: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  }

  function stateBadgeClass(state: string): string {
    if (state === "ready") return "badge-ok";
    if (state === "error") return "badge-err";
    return "badge-warn";
  }
</script>

<aside class="inspector">
  <header class="inspector-head">
    <div>
      <h3>{site.name}</h3>
      <p class="sub tabular">{site.id}</p>
    </div>
    <button type="button" class="btn btn-ghost" onclick={onClose}>Fermer</button>
  </header>

  <div class="inspector-actions">
    <button
      type="button"
      class="btn btn-accent"
      disabled={isTriggeringBuild}
      onclick={() => onTriggerBuild(site.id)}
    >
      {isTriggeringBuild ? "Déclenchement..." : "Lancer un build"}
    </button>
    <button type="button" class="btn" onclick={() => onOpenUrl(site.adminUrl)}>
      Admin Netlify
    </button>
  </div>

  {#if errorMessage}
    <div class="error-box">{errorMessage}</div>
  {/if}

  <div class="deploy-list">
    <div class="section-label">Déploiements récents</div>

    {#if isLoading}
      <p class="muted">Chargement des déploiements...</p>
    {:else if deploys.length === 0}
      <p class="muted">Aucun déploiement enregistré.</p>
    {:else}
      {#each deploys as deploy (deploy.id)}
        <article class="deploy-item">
          <div class="deploy-top">
            <span class="badge {stateBadgeClass(deploy.state)}">{deploy.state}</span>
            <span class="tabular muted">{formatDate(deploy.createdAt)}</span>
          </div>
          <p class="deploy-title">{deploy.title || "Déploiement sans message"}</p>
          {#if deploy.branch}
            <span class="muted tabular">branche : {deploy.branch}</span>
          {/if}
          {#if deploy.errorMessage}
            <pre class="deploy-err">{deploy.errorMessage}</pre>
          {/if}
        </article>
      {/each}
    {/if}
  </div>
</aside>

<style>
  .inspector {
    width: 340px;
    background: var(--bg-surface);
    border-left: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    overflow: hidden;
  }

  .inspector-head {
    padding: 12px 14px;
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }

  .inspector-head h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .sub {
    margin: 2px 0 0;
    font-size: 11px;
    color: var(--text-muted);
  }

  .inspector-actions {
    padding: 10px 14px;
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    gap: 8px;
  }

  .error-box {
    margin: 10px 14px 0;
    padding: 8px 10px;
    border-radius: 4px;
    background: var(--status-err-dim);
    border: 1px solid var(--status-err);
    color: var(--status-err-text);
    font-size: 12px;
  }

  .deploy-list {
    flex: 1;
    overflow-y: auto;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .section-label {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-secondary);
    margin-bottom: 2px;
  }

  .deploy-item {
    padding: 9px 10px;
    border-radius: 4px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .deploy-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .deploy-title {
    margin: 0;
    font-size: 12px;
    color: var(--text-primary);
    word-break: break-word;
  }

  .deploy-err {
    margin: 2px 0 0;
    padding: 6px 8px;
    border-radius: 3px;
    background: var(--status-err-dim);
    color: var(--status-err-text);
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: 11px;
    white-space: pre-wrap;
    word-break: break-word;
  }

  .muted {
    color: var(--text-muted);
    font-size: 11px;
  }
</style>
