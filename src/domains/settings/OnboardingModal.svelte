<script lang="ts">
  import { isTauri } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { hideAllEmbeddedViews } from "../embedded-view/embedded-view-service";
  import type { IdeTarget } from "../runner/runner-types";
  import AppIcon from "../shell/AppIcon.svelte";
  import { extractWorkspaceName, normalizeIdeTarget } from "./settings-service";
  import type { SettingsSession } from "./settings-session.svelte";
  import type { ThemeMode } from "./settings-types";

  interface Props {
    open: boolean;
    session: SettingsSession;
    canDismiss?: boolean;
    onClose?: () => void;
    onCompleted?: () => void;
  }

  let { open, session, canDismiss = false, onClose, onCompleted }: Props = $props();

  let workspaceName = $state("");
  let rootPath = $state("");
  let selectedIde = $state<IdeTarget>("agy");
  let selectedTheme = $state<ThemeMode>("dark");
  let localError = $state<string | null>(null);
  let wasOpen = false;
  let userPickedIde = false;

  let ideOptions = $derived(
    session.detectedIdes.length > 0
      ? session.detectedIdes
      : [
          { id: "agy", label: "Antigravity", path: "", available: false },
          { id: "code", label: "VS Code", path: "", available: false },
          { id: "cursor", label: "Cursor", path: "", available: false },
        ],
  );

  $effect(() => {
    if (open && !wasOpen) {
      workspaceName = "";
      rootPath = "";
      localError = null;
      userPickedIde = false;
      selectedTheme = untrack(() => session.theme);
      const firstAvailable = untrack(() => session.detectedIdes).find((ide) => ide.available);
      selectedIde = firstAvailable ? normalizeIdeTarget(firstAvailable.id) : "agy";
    }
    wasOpen = open;
  });

  $effect(() => {
    if (!open || userPickedIde) return;
    const firstAvailable = session.detectedIdes.find((ide) => ide.available);
    if (firstAvailable) {
      selectedIde = normalizeIdeTarget(firstAvailable.id);
    }
  });

  $effect(() => {
    if (open && isTauri()) {
      void hideAllEmbeddedViews().catch(() => {});
    }
  });

  async function handlePickFolder() {
    localError = null;
    const picked = await session.pickFolder();
    if (!picked) return;
    rootPath = picked;
    if (!workspaceName.trim()) {
      workspaceName = extractWorkspaceName(picked);
    }
  }

  async function handleSubmit(event: Event) {
    event.preventDefault();
    localError = null;
    if (!rootPath.trim()) {
      localError = "Sélectionnez ou saisissez un dossier de projets.";
      return;
    }
    const ok = await session.completeOnboarding(
      {
        name: workspaceName.trim() || extractWorkspaceName(rootPath),
        rootPath,
        defaultIde: selectedIde,
      },
      selectedTheme,
    );
    if (!ok) {
      localError = session.error ?? "Impossible d'enregistrer la configuration.";
      return;
    }
    onCompleted?.();
    onClose?.();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!open || !canDismiss || event.key !== "Escape") return;
    event.stopPropagation();
    onClose?.();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
  <div class="modal-backdrop">
    <div
      class="modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="onboarding-title"
    >
      <header class="modal-header">
        <div class="brand-lockup">
          <span class="brand-mark">
            <AppIcon name="workspace" size={16} />
          </span>
          <div>
            <h2 id="onboarding-title">Configurer votre workspace</h2>
            <p class="subtitle">
              Choisissez le dossier contenant vos dépôts et l'éditeur principal.
            </p>
          </div>
        </div>
        {#if canDismiss && onClose}
          <button type="button" class="icon-btn" aria-label="Fermer" onclick={onClose}>
            <AppIcon name="close" size={15} />
          </button>
        {/if}
      </header>

      <form class="modal-body" onsubmit={handleSubmit}>
        <label class="field-group">
          <span class="field-label">Dossier racine des projets</span>
          <div class="path-row">
            <input
              class="field tabular"
              type="text"
              bind:value={rootPath}
              placeholder="D:\Workspaces\Projets"
            />
            <button
              type="button"
              class="btn"
              onclick={() => void handlePickFolder()}
              disabled={session.isPickingFolder}
            >
              <AppIcon name="folder" size={14} />
              <span>{session.isPickingFolder ? "Ouverture…" : "Parcourir"}</span>
            </button>
          </div>
        </label>

        <label class="field-group">
          <span class="field-label">Nom du workspace</span>
          <input
            class="field"
            type="text"
            bind:value={workspaceName}
            placeholder={rootPath.trim() ? extractWorkspaceName(rootPath) : "Studio Principal"}
          />
        </label>

        <div class="field-group">
          <span class="field-label">IDE par défaut (détection locale)</span>
          <div class="ide-grid">
            {#each ideOptions as ide (ide.id)}
              {@const normalized = normalizeIdeTarget(ide.id)}
              <button
                type="button"
                class="ide-card"
                class:selected={selectedIde === normalized}
                onclick={() => {
                  userPickedIde = true;
                  selectedIde = normalized;
                }}
              >
                <div class="ide-card-top">
                  <span class="ide-name">{ide.label}</span>
                  <span class="badge {ide.available ? 'badge-ok' : ''}">
                    {ide.available ? "Détecté" : "Manuel"}
                  </span>
                </div>
                <span class="ide-path tabular">{ide.path || "Commande PATH"}</span>
              </button>
            {/each}
          </div>
        </div>

        <div class="theme-row">
          <span class="field-label">Thème de l'interface</span>
          <div class="segmented" role="group" aria-label="Choix du thème">
            <button
              type="button"
              class:active={selectedTheme === "dark"}
              onclick={() => {
                selectedTheme = "dark";
                void session.setTheme("dark");
              }}
            >
              <AppIcon name="moon" size={13} />
              <span>Sombre</span>
            </button>
            <button
              type="button"
              class:active={selectedTheme === "light"}
              onclick={() => {
                selectedTheme = "light";
                void session.setTheme("light");
              }}
            >
              <AppIcon name="sun" size={13} />
              <span>Clair</span>
            </button>
          </div>
        </div>

        {#if localError || session.error}
          <p class="error-banner" role="alert">{localError ?? session.error}</p>
        {/if}

        <footer class="modal-footer">
          {#if canDismiss && onClose}
            <button type="button" class="btn btn-ghost" onclick={onClose}>Annuler</button>
          {/if}
          <button
            type="submit"
            class="btn btn-accent"
            disabled={session.isSaving || !rootPath.trim()}
          >
            <AppIcon name="check" size={14} />
            <span>{session.isSaving ? "Enregistrement…" : "Enregistrer et ouvrir"}</span>
          </button>
        </footer>
      </form>
    </div>
  </div>
{/if}

<style>
  .modal-backdrop { position: fixed; inset: 0; z-index: 70; background: rgba(10, 11, 14, 0.72); backdrop-filter: blur(6px); display: flex; align-items: center; justify-content: center; padding: 20px; }
  .modal { width: min(560px, 100%); max-height: calc(100vh - 40px); overflow-y: auto; background: var(--bg-surface); border: 1px solid var(--border-strong); border-radius: var(--radius-lg); box-shadow: var(--shadow-panel); display: flex; flex-direction: column; }
  .modal-header { padding: 16px 20px; border-bottom: 1px solid var(--border-hairline); display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
  .brand-lockup { display: flex; align-items: center; gap: 12px; }
  .brand-mark { width: 34px; height: 34px; border-radius: var(--radius-sm); background: var(--accent-dim); border: 1px solid var(--accent-border); color: var(--accent-text); display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .modal-header h2 { margin: 0; font-size: 16px; font-weight: 600; color: var(--text-primary); }
  .subtitle { margin: 2px 0 0; font-size: 12px; color: var(--text-muted); }
  .modal-body { padding: 18px 20px; display: flex; flex-direction: column; gap: 15px; }
  .field-group { display: flex; flex-direction: column; gap: 6px; }
  .field-label { font-size: 12px; font-weight: 600; color: var(--text-secondary); }
  .path-row { display: flex; align-items: center; gap: 8px; }
  .field { flex: 1; min-width: 0; padding: 7px 10px; border-radius: var(--radius-sm); border: 1px solid var(--border-subtle); background: var(--bg-input); color: var(--text-primary); outline: none; }
  .field:focus { border-color: var(--accent); }
  .ide-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
  .ide-card { padding: 10px; border-radius: var(--radius-sm); border: 1px solid var(--border-hairline); background: var(--bg-input); text-align: left; cursor: pointer; display: flex; flex-direction: column; gap: 6px; transition: border-color 0.12s ease, background-color 0.12s ease; }
  .ide-card:hover { border-color: var(--border-strong); background: var(--bg-surface-hover); }
  .ide-card.selected { border-color: var(--accent-border); background: var(--accent-dim); }
  .ide-card-top { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .ide-name { font-size: 12.5px; font-weight: 600; color: var(--text-primary); }
  .ide-path { font-size: 10.5px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .theme-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .error-banner { margin: 0; padding: 8px 10px; border-radius: var(--radius-sm); background: var(--status-err-dim); border: 1px solid var(--status-err-border); color: var(--status-err-text); font-size: 12px; }
  .modal-footer { padding-top: 6px; display: flex; align-items: center; justify-content: flex-end; gap: 8px; }
  .modal :global(svg) { pointer-events: none; }
</style>
