<script lang="ts">
  import type { ProjectEntry } from "../inventory/inventory-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import { compressImageFile, PROJECT_STATUS_META } from "./studio-service";
  import type { ProjectStatus } from "./studio-types";

  interface Props {
    project: ProjectEntry;
    status: ProjectStatus;
    coverImage: string | null;
    isRunning: boolean;
    onBack: () => void;
    onStatusChange: (status: ProjectStatus) => void;
    onCoverChange: (coverImage: string | null) => void;
    onOpenIde: (path: string) => void;
    onOpenFolder: (path: string) => void;
    onRunProject: (project: ProjectEntry) => void;
    onStopProject: (projectId: string) => void;
    onOpenGit: (project: ProjectEntry) => void;
  }

  let {
    project,
    status,
    coverImage,
    isRunning,
    onBack,
    onStatusChange,
    onCoverChange,
    onOpenIde,
    onOpenFolder,
    onRunProject,
    onStopProject,
    onOpenGit,
  }: Props = $props();

  const STATUSES: ProjectStatus[] = ["active", "live", "paused", "idea"];
  const STATUS_DOT: Record<ProjectStatus, string> = {
    active: "var(--accent)",
    live: "var(--status-ok)",
    paused: "var(--status-warn)",
    idea: "var(--text-muted)",
  };

  let showRelativePath = $derived(
    project.relativePath.trim() !== "" && project.relativePath.trim() !== project.name.trim(),
  );

  async function handleCoverUpload(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    const compressed = await compressImageFile(file, 900);
    onCoverChange(compressed);
  }
</script>

<header class="project-header">
  <div class="header-left">
    <button type="button" class="btn btn-ghost btn-sm back-btn" onclick={onBack}>
      <AppIcon name="chevron-left" size={14} />
      <span>Projets</span>
    </button>

    <div class="avatar-wrap">
      <label class="proj-avatar" title={coverImage ? "Changer l'icône / couverture" : "Ajouter une icône projet"}>
        {#if coverImage}
          <img src={coverImage} alt="" />
        {:else}
          <span class="tabular">{project.name.slice(0, 2).toUpperCase()}</span>
        {/if}
        <input type="file" accept="image/*" hidden onchange={(e) => void handleCoverUpload(e)} />
      </label>
      {#if coverImage}
        <button
          type="button"
          class="clear-cover"
          title="Retirer l'image"
          aria-label="Retirer l'image du projet"
          onclick={() => onCoverChange(null)}
        >
          <AppIcon name="close" size={10} />
        </button>
      {/if}
    </div>

    <div class="title-block">
      <div class="title-line">
        <h1>{project.name}</h1>
        {#if isRunning}
          <span class="badge badge-ok"><span class="status-dot dot-ok"></span>En cours</span>
        {/if}
      </div>
      <div class="meta-line">
        {#if showRelativePath}
          <span class="path-txt tabular">{project.relativePath}</span>
        {/if}
        {#if project.git}
          <span class="git-chip tabular">
            <AppIcon name="git-branch" size={11} />
            {project.git.branch}
          </span>
        {/if}
        {#each project.stacks.slice(0, 4) as stack (stack)}
          <span class="stack-tag">{stack}</span>
        {/each}
      </div>
    </div>
  </div>

  <div class="header-right">
    <div class="segmented" role="group" aria-label="Statut du projet">
      {#each STATUSES as st (st)}
        <button
          type="button"
          class:active={status === st}
          onclick={() => onStatusChange(st)}
        >
          <span class="seg-dot" style="background: {STATUS_DOT[st]};"></span>
          <span>{PROJECT_STATUS_META[st].label}</span>
        </button>
      {/each}
    </div>

    <div class="action-bar">
      <button type="button" class="btn btn-sm" onclick={() => onOpenGit(project)}>
        <AppIcon name="git-branch" size={12} />
        <span>Git</span>
      </button>
      <button type="button" class="btn btn-sm" onclick={() => onOpenIde(project.path)}>
        <AppIcon name="code" size={12} />
        <span>IDE</span>
      </button>
      <button type="button" class="icon-btn" title="Ouvrir le dossier" aria-label="Ouvrir le dossier" onclick={() => onOpenFolder(project.path)}>
        <AppIcon name="folder" size={14} />
      </button>
      {#if isRunning}
        <button type="button" class="btn btn-danger btn-sm" onclick={() => onStopProject(project.id)}>Stop</button>
      {:else if project.devCommand}
        <button type="button" class="btn btn-accent btn-sm" onclick={() => onRunProject(project)}>Lancer</button>
      {/if}
    </div>
  </div>
</header>

<style>
  .project-header {
    padding: 14px 24px;
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
    flex-shrink: 0;
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .back-btn {
    padding-left: 6px;
  }

  .avatar-wrap {
    position: relative;
    flex-shrink: 0;
  }

  .proj-avatar {
    width: 38px;
    height: 38px;
    border-radius: var(--radius-md);
    background: var(--accent-dim);
    border: 1px solid var(--accent-border);
    color: var(--accent-text);
    font-size: 12px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    cursor: pointer;
    transition: border-color var(--transition-fast);
  }

  .proj-avatar:hover {
    border-color: var(--accent);
  }

  .proj-avatar img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .clear-cover {
    position: absolute;
    top: -5px;
    right: -5px;
    width: 16px;
    height: 16px;
    padding: 0;
    border-radius: 50%;
    border: 1px solid var(--border-subtle);
    background: var(--bg-elevated);
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    cursor: pointer;
  }

  .avatar-wrap:hover .clear-cover {
    opacity: 1;
  }

  .title-block {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .title-line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .title-line h1 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
    letter-spacing: -0.02em;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta-line {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-wrap: wrap;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .path-txt {
    color: var(--text-muted);
  }

  .git-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--text-secondary);
  }

  .stack-tag {
    padding: 0 6px;
    height: 18px;
    border-radius: var(--radius-xs);
    background: var(--bg-badge-neutral);
    border: 1px solid var(--border-hairline);
    color: var(--text-secondary);
    font-size: 10.5px;
    display: inline-flex;
    align-items: center;
  }

  .header-right {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .seg-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .action-bar {
    display: flex;
    align-items: center;
    gap: 5px;
  }
</style>
