<script lang="ts">
  import AppIcon from "../shell/AppIcon.svelte";
  import type { PreferencesSession } from "./preferences-session.svelte";
  import type { OverviewWidgetsConfig } from "./preferences-types";
  import type { SettingsSession } from "./settings-session.svelte";
  import type { SettingsCategoryId } from "./settings-types";

  interface Props {
    category: Extract<SettingsCategoryId, "appearance" | "navigation" | "notifications" | "preferences">;
    session: SettingsSession;
    preferences: PreferencesSession;
  }

  let { category, session, preferences }: Props = $props();

  const WIDGET_ITEMS: readonly { key: keyof OverviewWidgetsConfig; label: string; desc: string }[] = [
    { key: "incidents", label: "Incidents détectés", desc: "Affiche le bandeau d'alertes ou l'état nominal en tête." },
    { key: "recentProjects", label: "Projets actifs & récents", desc: "Liste rapide des dépôts, branches et serveurs actifs." },
    { key: "httpAndPorts", label: "Santé HTTP & Ports TCP", desc: "Barres de latence HTTP et processus locaux en écoute." },
    { key: "quickConsoles", label: "Raccourcis Consoles", desc: "Accès direct aux portails /admin et dashboards Cloud." },
    { key: "tasks", label: "Tâches & Échéances", desc: "To-dos consolidés depuis les fiches Studio des projets." },
    { key: "techAndIntegrations", label: "Technologies & Intégrations", desc: "Répartition des stacks et état des connecteurs." },
  ];
</script>

{#if category === "appearance"}
  <div class="set-stack">
    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Thème de couleurs</h3>
        <p>Thème sombre Graphite &amp; Ambre/Cuivre (#101216 · #E59A3C) ou thème clair pierre chaude haute lisibilité.</p>
      </div>
      <div class="segmented" role="group" aria-label="Thème d'affichage">
        <button type="button" class:active={session.theme === "dark"} onclick={() => void session.setTheme("dark")}>
          <AppIcon name="moon" size={13} />
          <span>Sombre</span>
        </button>
        <button type="button" class:active={session.theme === "light"} onclick={() => void session.setTheme("light")}>
          <AppIcon name="sun" size={13} />
          <span>Clair</span>
        </button>
      </div>
    </div>

    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Densité de l'interface</h3>
        <p>Ajuste la hauteur des lignes de tableaux et le rembourrage des panneaux.</p>
      </div>
      <div class="segmented" role="group" aria-label="Densité">
        <button
          type="button"
          class:active={preferences.prefs.density === "comfortable"}
          onclick={() => preferences.setDensity("comfortable")}
        >
          Équilibrée
        </button>
        <button
          type="button"
          class:active={preferences.prefs.density === "compact"}
          onclick={() => preferences.setDensity("compact")}
        >
          Compacte
        </button>
      </div>
    </div>

    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Réduction des animations</h3>
        <p>Désactive les transitions d'interface pour un affichage instantané.</p>
      </div>
      <button
        type="button"
        class="switch-pill"
        class:on={preferences.prefs.reducedMotion}
        role="switch"
        aria-checked={preferences.prefs.reducedMotion}
        aria-label="Activer la réduction des animations"
        onclick={() => preferences.setReducedMotion(!preferences.prefs.reducedMotion)}
      >
        <span class="knob"></span>
      </button>
    </div>
  </div>
{:else if category === "navigation"}
  <div class="set-stack">
    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Barre latérale réduite</h3>
        <p>Conserve uniquement les icônes de navigation (raccourci Ctrl+B).</p>
      </div>
      <button
        type="button"
        class="switch-pill"
        class:on={preferences.prefs.sidebarCollapsed}
        role="switch"
        aria-checked={preferences.prefs.sidebarCollapsed}
        aria-label="Barre latérale réduite"
        onclick={() => preferences.toggleSidebar()}
      >
        <span class="knob"></span>
      </button>
    </div>

    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Vue par défaut dans Projets & Git</h3>
        <p>Choisissez la présentation ouverte à l'arrivée dans l'inventaire des projets.</p>
      </div>
      <div class="segmented" role="group" aria-label="Vue projets par défaut">
        <button
          type="button"
          class:active={preferences.prefs.defaultProjectsView === "table"}
          onclick={() => preferences.setDefaultProjectsView("table")}
        >
          Liste
        </button>
        <button
          type="button"
          class:active={preferences.prefs.defaultProjectsView === "cards"}
          onclick={() => preferences.setDefaultProjectsView("cards")}
        >
          Grille
        </button>
      </div>
    </div>

    <div class="surface-card set-group">
      <div class="group-head">
        <h3>Widgets affichés dans Overview</h3>
        <p>Personnalisez les blocs visibles sur votre centre de contrôle principal.</p>
      </div>
      {#each WIDGET_ITEMS as w (w.key)}
        {@const active = preferences.prefs.overviewWidgets[w.key]}
        <div class="sub-row">
          <div>
            <div class="sub-title">{w.label}</div>
            <div class="sub-desc">{w.desc}</div>
          </div>
          <button
            type="button"
            class="switch-pill"
            class:on={active}
            role="switch"
            aria-checked={active}
            aria-label={`Afficher ${w.label}`}
            onclick={() => preferences.toggleOverviewWidget(w.key)}
          >
            <span class="knob"></span>
          </button>
        </div>
      {/each}
    </div>
  </div>
{:else if category === "notifications"}
  <div class="set-stack">
    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Badge compteur d'incidents dans la barre supérieure</h3>
        <p>Affiche le nombre d'alertes actives sur la cloche de la TopBar et dans la Sidebar.</p>
      </div>
      <button
        type="button"
        class="switch-pill"
        class:on={preferences.prefs.notifications.incidentBadge}
        role="switch"
        aria-checked={preferences.prefs.notifications.incidentBadge}
        aria-label="Badge compteur d'incidents"
        onclick={() => preferences.toggleNotification("incidentBadge")}
      >
        <span class="knob"></span>
      </button>
    </div>

    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Alertes de santé HTTP & Réseau</h3>
        <p>Journalise automatiquement les réponses HTTP 4xx/5xx et timeouts DNS/TLS.</p>
      </div>
      <button
        type="button"
        class="switch-pill"
        class:on={preferences.prefs.notifications.httpAlerts}
        role="switch"
        aria-checked={preferences.prefs.notifications.httpAlerts}
        aria-label="Alertes HTTP"
        onclick={() => preferences.toggleNotification("httpAlerts")}
      >
        <span class="knob"></span>
      </button>
    </div>

    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Alertes d'échec de déploiement Netlify / Cloud</h3>
        <p>Signale immédiatement un build en erreur dans le centre d'incidents.</p>
      </div>
      <button
        type="button"
        class="switch-pill"
        class:on={preferences.prefs.notifications.deployAlerts}
        role="switch"
        aria-checked={preferences.prefs.notifications.deployAlerts}
        aria-label="Alertes déploiement"
        onclick={() => preferences.toggleNotification("deployAlerts")}
      >
        <span class="knob"></span>
      </button>
    </div>

    <div class="surface-card info-callout">
      <strong>Notifications système Windows (Toast OS) : Indisponible</strong>
      <p>Les alertes restent confinées à l'application ElmasDeck sans enregistrer de service d'arrière-plan Windows intrusif.</p>
    </div>
  </div>
{:else}
  <div class="set-stack">
    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Actualisation périodique automatique</h3>
        <p>Relance automatiquement le scan des sondes HTTP, ports TCP et services Cloud.</p>
      </div>
      <div class="segmented" role="group" aria-label="Fréquence d'actualisation">
        <button type="button" class:active={preferences.prefs.autoRefreshMinutes === 0} onclick={() => preferences.setAutoRefreshMinutes(0)}>
          Manuelle
        </button>
        <button type="button" class:active={preferences.prefs.autoRefreshMinutes === 1} onclick={() => preferences.setAutoRefreshMinutes(1)}>
          1 min
        </button>
        <button type="button" class:active={preferences.prefs.autoRefreshMinutes === 5} onclick={() => preferences.setAutoRefreshMinutes(5)}>
          5 min
        </button>
      </div>
    </div>

    <div class="surface-card set-row">
      <div class="row-copy">
        <h3>Confirmation avant arrêt d'un serveur local</h3>
        <p>Demande validation avant d'interrompre un arbre de processus depuis Projets & Git.</p>
      </div>
      <button
        type="button"
        class="switch-pill"
        class:on={preferences.prefs.confirmStopRunner}
        role="switch"
        aria-checked={preferences.prefs.confirmStopRunner}
        aria-label="Confirmer avant arrêt de serveur"
        onclick={() => preferences.setConfirmStopRunner(!preferences.prefs.confirmStopRunner)}
      >
        <span class="knob"></span>
      </button>
    </div>
  </div>
{/if}

<style>
  .set-stack { display: flex; flex-direction: column; gap: 12px; }
  .set-row { padding: 14px 16px; display: flex; align-items: center; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .row-copy { flex: 1; min-width: 210px; }
  .row-copy h3, .group-head h3 { margin: 0; font-size: 13px; font-weight: 600; color: var(--text-primary); }
  .row-copy p, .group-head p { margin: 3px 0 0; font-size: 12px; color: var(--text-secondary); }
  .set-group { overflow: hidden; }
  .group-head { padding: 14px 16px; border-bottom: 1px solid var(--border-hairline); }
  .sub-row { padding: 10px 16px; border-bottom: 1px solid var(--border-hairline); display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .sub-row:last-child { border-bottom: none; }
  .sub-title { font-size: 12.5px; font-weight: 500; color: var(--text-primary); }
  .sub-desc { font-size: 11.5px; color: var(--text-muted); }
  .switch-pill { width: 38px; height: 22px; padding: 2px; border-radius: 999px; border: 1px solid var(--border-strong); background: var(--bg-input); cursor: pointer; display: inline-flex; align-items: center; flex-shrink: 0; transition: background-color var(--transition-fast); }
  .switch-pill.on { background: var(--accent); border-color: var(--accent); }
  .knob { width: 16px; height: 16px; border-radius: 50%; background: var(--text-primary); transition: transform var(--transition-fast); }
  .switch-pill.on .knob { transform: translateX(16px); background: var(--text-on-accent); }
  .info-callout { padding: 12px 16px; border-color: var(--border-subtle); background: var(--bg-elevated); font-size: 12px; }
  .info-callout p { margin: 4px 0 0; color: var(--text-secondary); }
</style>
