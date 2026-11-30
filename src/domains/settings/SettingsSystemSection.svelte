<script lang="ts">
  import type { ConsoleTabsSession } from "../consoles/console-tabs-session.svelte";
  import type { IncidentsSession } from "../infrastructure/incidents-session.svelte";
  import ConfirmDialog from "../shell/ConfirmDialog.svelte";
  import StatusBadge from "../shell/StatusBadge.svelte";
  import type { PreferencesSession } from "./preferences-session.svelte";
  import type { SettingsSession } from "./settings-session.svelte";
  import type { SettingsCategoryId } from "./settings-types";

  interface Props {
    category: Extract<SettingsCategoryId, "shortcuts" | "storage" | "about">;
    session: SettingsSession;
    preferences: PreferencesSession;
    consolesSession: ConsoleTabsSession;
    incidentsSession: IncidentsSession;
    projectsCount: number;
    onOpenFolder: (path: string) => void;
  }

  let {
    category,
    session,
    preferences,
    consolesSession,
    incidentsSession,
    projectsCount,
    onOpenFolder,
  }: Props = $props();

  let pendingConfirm = $state<"history" | "tabs" | "incidents" | "prefs" | null>(null);

  const SHORTCUTS = [
    { keys: "Ctrl + K", action: "Ouvrir la Command Palette globale" },
    { keys: "Ctrl + 1", action: "Aller à Overview (Centre de contrôle)" },
    { keys: "Ctrl + 2", action: "Aller à Infrastructure (Sites, Cloud, Santé, Incidents)" },
    { keys: "Ctrl + 3", action: "Aller à Consoles (Navigateur intégré multi-onglets)" },
    { keys: "Ctrl + 4", action: "Aller à Projets & Git" },
    { keys: "Ctrl + 5", action: "Aller à Applications" },
    { keys: "Ctrl + 6  /  Ctrl + ,", action: "Ouvrir les Paramètres" },
    { keys: "Ctrl + B", action: "Réduire ou déployer la barre latérale" },
    { keys: "Ctrl + R", action: "Actualiser le workspace et relancer les sondes" },
    { keys: "Escape", action: "Fermer la modale, le tiroir ou l'inspecteur actif" },
  ];

  const STORAGE_PATHS = [
    { file: "%APPDATA%\\ElmasDeck\\settings.json", role: "Workspaces, IDE par défaut, thème et modules actifs" },
    { file: "%APPDATA%\\ElmasDeck\\secrets.json", role: "Clés API Cloud stockées hors du code source" },
    { file: "%APPDATA%\\ElmasDeck\\spotify.json", role: "Jetons OAuth PKCE Spotify Web API" },
    { file: "%APPDATA%\\ElmasDeck\\studio.json", role: "Notes, statuts, échéances, médias et tâches des projets" },
    { file: "%LOCALAPPDATA%\\com.elmas.elmasdeck\\embedded-sessions", role: "Profil isolé cookies & sessions des WebViews intégrées" },
  ];

  function executeConfirmed() {
    if (pendingConfirm === "history") consolesSession.clearHistory();
    else if (pendingConfirm === "tabs") consolesSession.closeAllTabs();
    else if (pendingConfirm === "incidents") incidentsSession.clearAll();
    else if (pendingConfirm === "prefs") preferences.resetDefaults();
    pendingConfirm = null;
  }
</script>

{#if category === "shortcuts"}
  <div class="surface-card table-card">
    <table class="data-table">
      <thead>
        <tr>
          <th>Action</th>
          <th class="right">Combinaison</th>
        </tr>
      </thead>
      <tbody>
        {#each SHORTCUTS as item (item.keys)}
          <tr>
            <td class="cell-title">{item.action}</td>
            <td class="right"><kbd class="kbd-pill tabular">{item.keys}</kbd></td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else if category === "storage"}
  <div class="sys-stack">
    <div class="surface-card metrics-strip">
      <div class="m-cell">
        <span class="m-label">Workspaces</span>
        <strong class="tabular">{session.workspaces.length}</strong>
      </div>
      <div class="m-cell">
        <span class="m-label">Favoris épinglés</span>
        <strong class="tabular">{preferences.prefs.favorites.length}</strong>
      </div>
      <div class="m-cell">
        <span class="m-label">Onglets Consoles</span>
        <strong class="tabular">{consolesSession.tabs.length}</strong>
      </div>
      <div class="m-cell">
        <span class="m-label">Incidents stockés</span>
        <strong class="tabular">{incidentsSession.records.length}</strong>
      </div>
    </div>

    <div class="surface-card table-card">
      <table class="data-table">
        <thead>
          <tr>
            <th>Emplacement système</th>
            <th>Données persistées</th>
          </tr>
        </thead>
        <tbody>
          {#each STORAGE_PATHS as row (row.file)}
            <tr>
              <td class="tabular path-col">{row.file}</td>
              <td class="cell-sub">{row.role}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <div class="surface-card actions-card">
      <div>
        <h3>Maintenance du stockage local</h3>
        <p>Nettoyez les journaux ou réinitialisez vos préférences d'affichage sans toucher à vos projets.</p>
      </div>
      <div class="btn-wrap">
        <button type="button" class="btn" onclick={() => (pendingConfirm = "history")}>
          Vider l'historique Consoles ({consolesSession.history.length})
        </button>
        <button type="button" class="btn" onclick={() => (pendingConfirm = "tabs")}>
          Fermer tous les onglets ({consolesSession.tabs.length})
        </button>
        <button type="button" class="btn" onclick={() => (pendingConfirm = "incidents")}>
          Purger le journal d'incidents ({incidentsSession.records.length})
        </button>
        <button type="button" class="btn btn-danger" onclick={() => (pendingConfirm = "prefs")}>
          Réinitialiser les préférences UI
        </button>
      </div>
    </div>
  </div>
{:else}
  <div class="sys-stack">
    <div class="surface-card about-card">
      <div class="about-top">
        <div>
          <h3>ElmasDeck</h3>
          <p class="cell-sub">Poste de contrôle et Developer Workspace personnel</p>
        </div>
        <StatusBadge tone="accent" mono>v0.2.0</StatusBadge>
      </div>

      <div class="spec-grid">
        <div class="spec-item">
          <span class="spec-k">Runtime Desktop</span>
          <span class="spec-v tabular">Tauri v2 · Rust · WebView2</span>
        </div>
        <div class="spec-item">
          <span class="spec-k">Interface</span>
          <span class="spec-v tabular">Svelte 5 Runes · TypeScript</span>
        </div>
        <div class="spec-item">
          <span class="spec-k">Projets inventoriés</span>
          <span class="spec-v tabular">{projectsCount} dépôt(s) dans le workspace actif</span>
        </div>
        <div class="spec-item">
          <span class="spec-k">Éditeurs détectés</span>
          <span class="spec-v tabular">
            {session.detectedIdes.filter((i) => i.available).map((i) => i.label).join(", ") || "Aucun"}
          </span>
        </div>
      </div>

      {#if session.activeRootPath}
        <div class="about-foot">
          <span class="cell-sub tabular">{session.activeRootPath}</span>
          <button type="button" class="btn btn-soft btn-sm" onclick={() => onOpenFolder(session.activeRootPath)}>
            Ouvrir le dossier racine
          </button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<ConfirmDialog
  open={pendingConfirm !== null}
  title="Confirmer l'opération de nettoyage"
  description="Cette action effacera immédiatement les éléments sélectionnés du stockage local d'ElmasDeck."
  confirmLabel="Exécuter"
  danger={pendingConfirm === "prefs"}
  onCancel={() => (pendingConfirm = null)}
  onConfirm={executeConfirmed}
/>

<style>
  .sys-stack { display: flex; flex-direction: column; gap: 12px; }
  .table-card { overflow: hidden; }
  .right { text-align: right; }
  .kbd-pill { padding: 2px 7px; border-radius: var(--radius-xs); border: 1px solid var(--border-subtle); background: var(--bg-elevated); color: var(--text-primary); font-size: 11px; }
  .metrics-strip { display: grid; grid-template-columns: repeat(4, 1fr); overflow: hidden; }
  .m-cell { padding: 12px 15px; border-right: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 3px; }
  .m-cell:last-child { border-right: none; }
  .m-label { font-size: 11.5px; color: var(--text-muted); }
  .m-cell strong { font-size: 18px; color: var(--text-primary); }
  .path-col { font-size: 11.5px; color: var(--accent-text); }
  .actions-card, .about-card { padding: 16px; display: flex; flex-direction: column; gap: 12px; }
  .actions-card h3, .about-card h3 { margin: 0; font-size: 13.5px; font-weight: 600; }
  .actions-card p { margin: 3px 0 0; font-size: 12px; color: var(--text-secondary); }
  .btn-wrap { display: flex; flex-wrap: wrap; gap: 8px; }
  .about-top, .about-foot { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .about-foot { padding-top: 10px; border-top: 1px solid var(--border-hairline); }
  .spec-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  .spec-item { padding: 10px 12px; border-radius: var(--radius-sm); background: var(--bg-input); border: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 2px; }
  .spec-k { font-size: 11px; color: var(--text-muted); }
  .spec-v { font-size: 12px; font-weight: 500; color: var(--text-primary); }
</style>
