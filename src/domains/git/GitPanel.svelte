<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import { commitAndPush, describeChangeCode, fetchGitStatus, publishRepo, pullRebase, suggestRepoName } from "./git-service";
  import type { GitRepoStatus, RepoVisibility } from "./git-types";

  interface Props {
    projectName: string;
    projectPath: string;
    onClose: () => void;
    onChanged: () => void;
  }

  let { projectName, projectPath, onClose, onChanged }: Props = $props();

  let status = $state<GitRepoStatus | null>(null);
  let isBusy = $state(false);
  let error = $state<string | null>(null);
  let feedback = $state<string | null>(null);

  let message = $state("");
  let target = $state<"current" | "new">("current");
  let newBranch = $state("");
  let repoName = $state("");
  let visibility = $state<RepoVisibility>("private");

  let hasChanges = $derived((status?.changed.length ?? 0) > 0);
  let canSubmit = $derived(
    !isBusy && (hasChanges ? message.trim().length > 0 : (status?.ahead ?? 0) > 0 || target === "new"),
  );

  $effect(() => {
    const path = projectPath;
    repoName = suggestRepoName(projectName);
    void run(async () => void (status = await fetchGitStatus(path)));
  });

  async function run(task: () => Promise<void>, successMessage?: string) {
    isBusy = true;
    error = null;
    feedback = null;
    try {
      await task();
      if (successMessage) feedback = successMessage;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
    } finally {
      isBusy = false;
    }
  }

  function handleCommitPush(event: Event) {
    event.preventDefault();
    const branch = target === "new" ? newBranch.trim() : null;
    void run(async () => {
      status = await commitAndPush({ path: projectPath, message: message.trim() || null, newBranch: branch });
      message = "";
      target = "current";
      onChanged();
    }, `Poussé sur ${branch ?? status?.branch ?? "la branche"}.`);
  }

  function handlePublish(event: Event) {
    event.preventDefault();
    void run(async () => {
      status = await publishRepo({ path: projectPath, repoName, visibility });
      onChanged();
    }, "Dépôt créé sur GitHub.");
  }

  function handlePullRebase() {
    void run(async () => {
      status = await pullRebase(projectPath);
      onChanged();
    }, "Branche synchronisée (pull --rebase).");
  }

  function handleRefreshStatus() {
    void run(async () => {
      status = await fetchGitStatus(projectPath);
    });
  }
</script>

<aside class="git-panel">
  <header class="head">
    <div>
      <h3>{projectName}</h3>
      {#if status?.isRepo}
        <p class="sub tabular">
          {status.branch ?? "?"}
          {#if status.ahead > 0}· <span class="git-delta"><AppIcon name="arrow-up" size={11} />{status.ahead}</span>{/if}
          {#if status.behind > 0}· <span class="git-delta"><AppIcon name="arrow-down" size={11} />{status.behind}</span>{/if}
          {#if !status.remoteUrl}· sans remote{/if}
        </p>
      {/if}
    </div>
    <div class="head-actions">
      <button type="button" class="icon-btn" title="Actualiser l'état Git" aria-label="Actualiser l'état Git" disabled={isBusy} onclick={handleRefreshStatus}>
        <AppIcon name="refresh" size={13} />
      </button>
      <button type="button" class="icon-btn" title="Fermer" aria-label="Fermer" onclick={onClose}>
        <AppIcon name="close" size={14} />
      </button>
    </div>
  </header>

  {#if error}<p class="msg error">{error}</p>{/if}
  {#if feedback}<p class="msg ok">{feedback}</p>{/if}

  {#if !status}
    <p class="note">Lecture du dépôt…</p>
  {:else if !status.isRepo || !status.remoteUrl}
    <form class="block" onsubmit={handlePublish}>
      <p class="note">{status.isRepo ? "Aucun dépôt distant." : "Ce dossier n'a pas de dépôt Git."}</p>
      <input class="search-field full tabular" bind:value={repoName} placeholder="nom-du-depot" />
      <div class="segmented">
        <button type="button" class:active={visibility === "private"} onclick={() => (visibility = "private")}>Privé</button>
        <button type="button" class:active={visibility === "public"} onclick={() => (visibility = "public")}>Public</button>
      </div>
      <button type="submit" class="btn btn-accent" disabled={isBusy || !repoName}>
        {isBusy ? "Publication…" : "Créer sur GitHub et pousser"}
      </button>
    </form>
  {:else}
    <div class="files">
      {#each status.changed as file (file.path)}
        <div class="file">
          <span class="code">{describeChangeCode(file.code)}</span>
          <span class="path tabular" title={file.path}>{file.path}</span>
        </div>
      {:else}
        <p class="note">Aucune modification locale.</p>
      {/each}
    </div>

    <form class="block" onsubmit={handleCommitPush}>
      {#if hasChanges}
        <textarea class="search-field full" rows="2" bind:value={message} placeholder="Message du commit"></textarea>
      {/if}
      <div class="segmented">
        <button type="button" class:active={target === "current"} onclick={() => (target = "current")}>
          Sur <span class="tabular">{status.branch}</span>
        </button>
        <button type="button" class:active={target === "new"} onclick={() => (target = "new")}>Nouvelle branche</button>
      </div>
      {#if target === "new"}
        <input class="search-field full tabular" bind:value={newBranch} placeholder="feature/ma-branche" />
      {/if}
      <div class="git-btn-row">
        <button type="button" class="btn" disabled={isBusy} onclick={handlePullRebase}>
          <AppIcon name="arrow-down" size={12} />
          <span>{status.behind > 0 ? `Pull (${status.behind})` : "Pull (rebase)"}</span>
        </button>
        <button type="submit" class="btn btn-accent push-btn" disabled={!canSubmit}>
          {isBusy ? "En cours…" : hasChanges ? "Commit et push" : "Push"}
        </button>
      </div>
    </form>
  {/if}
</aside>

<style>
  .git-panel {
    width: 340px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--bg-surface);
    border-left: 1px solid var(--border-hairline);
  }

  .head {
    padding: 12px 14px;
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    border-bottom: 1px solid var(--border-hairline);
  }
  .head-actions { display: inline-flex; align-items: center; gap: 4px; }
  .git-btn-row { display: flex; align-items: center; gap: 8px; }
  .push-btn { flex: 1; }

  h3 {
    margin: 0;
    font-size: 14px;
  }

  .sub {
    margin: 2px 0 0;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .msg {
    margin: 10px 14px 0;
    font-size: 12px;
  }

  .error {
    color: var(--status-err-text);
  }

  .ok {
    color: var(--status-ok);
  }

  .note {
    margin: 0;
    padding: 12px 14px;
    color: var(--text-muted);
    font-size: 12px;
  }

  .files {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 0;
  }

  .file {
    display: flex;
    gap: 8px;
    padding: 3px 14px;
    font-size: 11.5px;
  }

  .code {
    width: 62px;
    flex-shrink: 0;
    color: var(--text-muted);
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .block {
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    border-top: 1px solid var(--border-hairline);
  }

  .git-delta {
    display: inline-flex;
    align-items: center;
    gap: 2px;
  }

  .full {
    width: 100%;
    resize: vertical;
  }

  textarea.full {
    font-family: inherit;
  }
</style>
