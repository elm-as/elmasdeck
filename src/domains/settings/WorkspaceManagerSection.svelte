<script lang="ts">
  import type { IdeTarget } from "../runner/runner-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import { extractWorkspaceName } from "./settings-service";
  import type { SettingsSession } from "./settings-session.svelte";
  import type { WorkspaceEntry } from "./settings-types";

  interface Props {
    session: SettingsSession;
    onWorkspaceChanged?: () => void;
  }

  let { session, onWorkspaceChanged }: Props = $props();

  let newName = $state("");
  let newRootPath = $state("");
  let newIde = $state<IdeTarget>("agy");
  let newPathInputEl = $state<HTMLInputElement | null>(null);
  let activeIdeDraft = $state<IdeTarget>("agy");
  let editingId = $state<string | null>(null);
  let editName = $state("");
  let editRootPath = $state("");
  let editIde = $state<IdeTarget>("agy");

  $effect(() => {
    if (session.activeWorkspace) {
      activeIdeDraft = session.activeWorkspace.defaultIde;
    }
  });

  let ideOptions = $derived(
    session.detectedIdes.length > 0
      ? session.detectedIdes
      : [
          { id: "agy", label: "Antigravity", path: "", available: false },
          { id: "code", label: "VS Code", path: "", available: false },
          { id: "cursor", label: "Cursor", path: "", available: false },
        ],
  );

  function getIdeLabel(id: string): string {
    return ideOptions.find((ide) => ide.id === id)?.label ?? id.toUpperCase();
  }

  async function handlePickForNew() {
    const picked = await session.pickFolder();
    if (!picked) return;
    newRootPath = picked;
    if (!newName.trim()) newName = extractWorkspaceName(picked);
  }

  async function handlePickForEdit() {
    const picked = await session.pickFolder();
    if (!picked) return;
    editRootPath = picked;
  }

  async function handleAddWorkspace(event: Event) {
    event.preventDefault();
    if (!newRootPath.trim()) return;
    const created = await session.addWorkspace({
      name: newName,
      rootPath: newRootPath,
      defaultIde: newIde,
    });
    if (!created) return;
    newName = "";
    newRootPath = "";
    onWorkspaceChanged?.();
  }

  async function handleQuickAddWorkspace() {
    const picked = await session.pickFolder();
    if (!picked) {
      newPathInputEl?.focus();
      newPathInputEl?.scrollIntoView({ block: "nearest" });
      return;
    }
    const created = await session.addWorkspace({
      name: extractWorkspaceName(picked),
      rootPath: picked,
      defaultIde: newIde,
    });
    if (created) onWorkspaceChanged?.();
  }

  async function handleActiveIdeChange(nextIde: IdeTarget) {
    const active = session.activeWorkspace;
    if (!active) return;
    await session.updateWorkspace(active.id, { defaultIde: nextIde });
    onWorkspaceChanged?.();
  }

  function startEdit(ws: WorkspaceEntry) {
    editingId = ws.id;
    editName = ws.name;
    editRootPath = ws.rootPath;
    editIde = ws.defaultIde;
  }

  async function handleSaveEdit(event: Event) {
    event.preventDefault();
    if (!editingId) return;
    await session.updateWorkspace(editingId, {
      name: editName,
      rootPath: editRootPath,
      defaultIde: editIde,
    });
    editingId = null;
    onWorkspaceChanged?.();
  }

  async function handleSelectWorkspace(id: string) {
    if (session.activeWorkspace?.id === id) return;
    await session.setActiveWorkspace(id);
    onWorkspaceChanged?.();
  }

  async function handleRemoveWorkspace(id: string) {
    const wasActive = session.activeWorkspace?.id === id;
    if (editingId === id) editingId = null;
    await session.removeWorkspace(id);
    if (wasActive) onWorkspaceChanged?.();
  }
</script>

<section class="settings-section" aria-labelledby="ws-section-title">
  <div class="section-head">
    <div>
      <h3 id="ws-section-title">Workspaces</h3>
      <p class="section-desc">Gérez vos dossiers racines et l'IDE attribué à chaque espace.</p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn btn-soft btn-compact" onclick={() => void handleQuickAddWorkspace()} disabled={session.isPickingFolder}>
        <AppIcon name="plus" size={12} />
        <span>Ajouter un workspace</span>
      </button>
      <span class="badge tabular">{session.workspaces.length}</span>
    </div>
  </div>

  {#if session.activeWorkspace}
    <div class="active-ide-bar">
      <label class="active-ide-label" for="active-ws-ide">
        IDE du workspace actif ({session.activeWorkspace.name})
      </label>
      <div class="active-ide-controls">
        <select
          id="active-ws-ide"
          class="field ide-select"
          bind:value={activeIdeDraft}
          onchange={() => void handleActiveIdeChange(activeIdeDraft)}
        >
          {#each ideOptions as ide (ide.id)}
            <option value={ide.id}>
              {ide.label} ({ide.available ? "détecté" : "non détecté"})
            </option>
          {/each}
        </select>
        <button
          type="button"
          class="btn btn-compact"
          disabled={session.isSaving}
          onclick={() => void handleActiveIdeChange(activeIdeDraft)}
        >
          Enregistrer
        </button>
      </div>
    </div>
  {/if}

  {#if session.workspaces.length === 0}
    <p class="empty-box">Aucun workspace enregistré. Ajoutez un dossier ci-dessous.</p>
  {:else}
    <ul class="ws-list">
      {#each session.workspaces as ws (ws.id)}
        {@const isActive = session.activeWorkspace?.id === ws.id}
        <li class="ws-item" class:active={isActive}>
          {#if editingId === ws.id}
            <form class="edit-form" onsubmit={handleSaveEdit}>
              <input class="field" type="text" bind:value={editName} placeholder="Nom du workspace" />
              <div class="path-row">
                <input class="field tabular" type="text" bind:value={editRootPath} placeholder="Chemin du dossier" />
                <button type="button" class="btn" onclick={() => void handlePickForEdit()} disabled={session.isPickingFolder}>
                  <AppIcon name="folder" size={14} />
                  <span>Parcourir</span>
                </button>
              </div>
              <div class="edit-actions">
                <select class="field" bind:value={editIde}>
                  {#each ideOptions as ide (ide.id)}
                    <option value={ide.id}>
                      {ide.label} ({ide.available ? "détecté" : "non détecté"})
                    </option>
                  {/each}
                </select>
                <div class="action-pair">
                  <button type="button" class="btn btn-ghost" onclick={() => (editingId = null)}>Annuler</button>
                  <button type="submit" class="btn btn-accent">Enregistrer</button>
                </div>
              </div>
            </form>
          {:else}
            <button type="button" class="ws-select" onclick={() => void handleSelectWorkspace(ws.id)}>
              <span class="ws-check" class:checked={isActive}>
                {#if isActive}
                  <AppIcon name="check" size={12} />
                {/if}
              </span>
              <span class="ws-info">
                <span class="ws-name-row">
                  <span class="ws-name">{ws.name}</span>
                  <span class="badge tabular">{getIdeLabel(ws.defaultIde)}</span>
                </span>
                <span class="ws-path tabular">{ws.rootPath}</span>
              </span>
            </button>
            <div class="ws-actions">
              <button type="button" class="btn btn-ghost btn-compact" onclick={() => startEdit(ws)}>
                Modifier
              </button>
              <button
                type="button"
                class="icon-btn"
                title="Supprimer ce workspace"
                aria-label={`Supprimer ${ws.name}`}
                onclick={() => void handleRemoveWorkspace(ws.id)}
              >
                <AppIcon name="close" size={13} />
              </button>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  <form class="add-form" onsubmit={handleAddWorkspace}>
    <div class="form-title">Ajouter un workspace</div>
    <div class="form-grid">
      <input class="field" type="text" bind:value={newName} placeholder="Nom (ex. Client Studio)" />
      <select class="field" bind:value={newIde} aria-label="IDE par défaut">
        {#each ideOptions as ide (ide.id)}
          <option value={ide.id}>
            {ide.label} ({ide.available ? "détecté" : "non détecté"})
          </option>
        {/each}
      </select>
    </div>
    <div class="path-row">
      <input
        id="new-ws-path"
        bind:this={newPathInputEl}
        class="field tabular"
        type="text"
        bind:value={newRootPath}
        placeholder="Chemin absolu du dossier racine"
      />
      <button type="button" class="btn" onclick={() => void handlePickForNew()} disabled={session.isPickingFolder}>
        <AppIcon name="folder" size={14} />
        <span>Parcourir</span>
      </button>
      <button type="submit" class="btn btn-accent" disabled={session.isSaving || !newRootPath.trim()}>
        <AppIcon name="plus" size={13} />
        <span>Ajouter</span>
      </button>
    </div>
  </form>
</section>

<style>
  .settings-section { display: flex; flex-direction: column; gap: 12px; }
  .section-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
  .head-actions { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }
  .active-ide-bar { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 8px 10px; border-radius: var(--radius-sm); background: var(--bg-subtle); border: 1px solid var(--border-hairline); flex-wrap: wrap; }
  .active-ide-label { font-size: 12px; font-weight: 500; color: var(--text-secondary); }
  .active-ide-controls { display: flex; align-items: center; gap: 6px; }
  .ide-select { width: 170px; flex: 0 0 auto; }
  .section-head h3 { margin: 0; font-size: 13.5px; font-weight: 600; color: var(--text-primary); }
  .section-desc { margin: 2px 0 0; font-size: 12px; color: var(--text-muted); }
  .empty-box { margin: 0; padding: 12px; border-radius: var(--radius-sm); border: 1px dashed var(--border-subtle); color: var(--text-muted); font-size: 12px; }
  .ws-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .ws-item { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 8px 10px; border-radius: var(--radius-sm); background: var(--bg-input); border: 1px solid var(--border-hairline); }
  .ws-item.active { background: var(--accent-dim); border-color: var(--accent-border); }
  .ws-select { flex: 1; min-width: 0; display: flex; align-items: center; gap: 10px; border: none; background: transparent; padding: 0; text-align: left; cursor: pointer; }
  .ws-check { width: 18px; height: 18px; border-radius: 50%; border: 1px solid var(--border-strong); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; color: var(--text-on-accent); }
  .ws-check.checked { background: var(--accent); border-color: var(--accent-border); }
  .ws-info { display: flex; flex-direction: column; min-width: 0; gap: 2px; }
  .ws-name-row { display: flex; align-items: center; gap: 8px; }
  .ws-name { font-weight: 600; font-size: 12.5px; color: var(--text-primary); }
  .ws-path { font-size: 11px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ws-actions { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .btn-compact { padding: 3px 8px; font-size: 11.5px; }
  .edit-form, .add-form { width: 100%; display: flex; flex-direction: column; gap: 8px; }
  .add-form { padding: 12px; border-radius: var(--radius-md); background: var(--bg-subtle); border: 1px solid var(--border-hairline); }
  .form-title { font-size: 12px; font-weight: 600; color: var(--text-secondary); }
  .form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .path-row { display: flex; align-items: center; gap: 8px; }
  .edit-actions { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .action-pair { display: flex; align-items: center; gap: 6px; }
  .field { flex: 1; min-width: 0; padding: 6px 9px; border-radius: var(--radius-sm); border: 1px solid var(--border-subtle); background: var(--bg-input); color: var(--text-primary); outline: none; }
  .field:focus { border-color: var(--accent); }
  .ws-item :global(svg), .add-form :global(svg) { pointer-events: none; }
</style>
