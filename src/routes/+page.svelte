<script lang="ts">
  import { onMount } from "svelte";
  import "../styles/theme.css";
  import "../styles/design-system.css";
  import "../styles/view-layout.css";

  import ToastRegion from "../domains/design-system/ToastRegion.svelte";
  import RunnerConsole from "../domains/runner/RunnerConsole.svelte";
  import { AppShellController } from "../domains/shell/app-shell-controller.svelte";
  import ShellOverlays from "../domains/shell/ShellOverlays.svelte";
  import ShellSidePanels from "../domains/shell/ShellSidePanels.svelte";
  import SidebarNav from "../domains/shell/SidebarNav.svelte";
  import TopBar from "../domains/shell/TopBar.svelte";
  import WorkspaceStage from "../domains/shell/WorkspaceStage.svelte";

  const app = new AppShellController();

  $effect(() => app.syncRootPath());
  $effect(() => app.syncMediaPolling());
  $effect(() => app.syncAudioLevels());
  $effect(() => app.syncModuleVisibility());
  $effect(() => app.syncIncidents());
  $effect(() => app.syncAutoRefresh());

  onMount(() => app.mount());
</script>

<svelte:window onkeydown={app.onWindowKeydown} />

<div class="app-shell">
  <TopBar
    sectionLabel={app.sectionLabel}
    contextLabel={app.contextLabel}
    account={app.workspace.netlify?.account ?? null}
    isLoading={app.workspace.isLoading || app.dataSources.isLoadingSummary}
    theme={app.settings.theme}
    showNetlifyStatus={app.settings.enabledModules.netlify}
    activeIncidentsCount={app.incidents.activeIncidents.length + app.dataSources.summary.errorCount}
    showIncidentBadge={app.preferences.prefs.notifications.incidentBadge}
    sidebarCollapsed={app.preferences.prefs.sidebarCollapsed}
    focusActive={app.focus.isActive}
    focusRunning={app.focus.isRunning}
    focusClock={app.focus.clockLabel}
    focusLabel={app.focus.activeTag}
    onToggleSidebar={() => app.preferences.toggleSidebar()}
    onRefresh={app.refreshAll}
    onOpenCommandPalette={() => app.settings.openCommandPalette()}
    onOpenNotifications={() => (app.isNotificationsOpen = !app.isNotificationsOpen)}
    onOpenStatusTarget={() => app.navigateInfraTab("incidents")}
    onToggleTheme={() => void app.settings.toggleTheme()}
    onOpenFocus={() => app.focus.openCockpit()}
    onOpenQuickCapture={() => (app.isQuickCaptureOpen = true)}
  />

  {#if app.globalError}
    <div class="global-error" role="alert">
      <span>{app.globalError}</span>
      <button type="button" class="btn btn-ghost btn-sm" onclick={() => (app.globalError = null)}>
        Fermer
      </button>
    </div>
  {/if}

  <div class="workspace">
    <SidebarNav
      activeSection={app.activeSection}
      activeProjectId={app.activeProjectId}
      activeProjectTabId={app.activeProjectTabId}
      connections={app.dataSources.connections}
      projectTabsByConnection={app.projectTabsByConnection}
      collapsed={app.preferences.prefs.sidebarCollapsed}
      activeIncidentsCount={app.incidents.activeIncidents.length}
      counts={app.counts}
      runningProcesses={app.runner.processes}
      enabledModules={app.settings.enabledModules}
      activeWorkspaceName={app.settings.activeWorkspace?.name ?? ""}
      activeWorkspacePath={app.settings.activeRootPath}
      onSelectSection={app.navigateSection}
      onSelectProject={app.openProjectDashboard}
      onSelectProjectTab={app.openProjectTab}
      onOpenConnections={() => app.navigateSettingsCategory("connections")}
      onOpenCommandPalette={() => app.settings.openCommandPalette()}
      onFocusRunner={(id) => app.runner.focus(id)}
      onStopRunner={(id) => void app.runner.stop(id)}
      onOpenWorkspaceSwitcher={() => app.navigateSettingsCategory("general")}
    />

    <div class="main-column">
      <div class="content-row">
        <WorkspaceStage
          activeSection={app.activeSection}
          activeProjectId={app.activeProjectId}
          activeProjectTabId={app.activeProjectTabId}
          onSelectProjectTab={(tabId) => (app.activeProjectTabId = tabId)}
          explorerConnectionId={app.explorerConnectionId}
          explorerTableName={app.explorerTableName}
          explorerFilter={app.explorerFilter}
          devTab={app.devTab}
          infraTab={app.infraTab}
          settingsCategory={app.settingsCategory}
          activeProjectSheetId={app.activeProjectSheetId}
          gitProject={app.gitProject}
          settings={app.settings}
          preferences={app.preferences}
          dataSources={app.dataSources}
          toasts={app.toasts}
          consoles={app.consoles}
          incidents={app.incidents}
          issues={app.issues}
          docs={app.docs}
          calendar={app.calendar}
          focus={app.focus}
          workspace={app.workspace}
          runner={app.runner}
          inspector={app.inspector}
          spotify={app.spotify}
          nowPlaying={app.nowPlaying}
          studio={app.studio}
          suspended={app.isOverlayOpen}
          isCloudKeysOpen={app.isCloudKeysOpen}
          onCloudKeysOpenChange={(open) => (app.isCloudKeysOpen = open)}
          onSelectDevTab={app.navigateDevTab}
          onNavigateInfraTab={app.navigateInfraTab}
          onNavigateSettingsCategory={app.navigateSettingsCategory}
          onOpenProjectDashboard={app.openProjectDashboard}
          onOpenExplorerTable={app.openExplorerTable}
          onOpenConsole={app.openConsoleTab}
          onSelectProjectSheet={(id) => (app.activeProjectSheetId = id)}
          onOpenGit={(project) => (app.gitProject = project)}
          onToggleSideApp={app.toggleSideApp}
          onMediaAction={app.handleMediaAction}
          onOpenWorkspaceInIde={app.openWorkspaceInSpecificIde}
          onRunProject={app.runProject}
          onOpenIde={app.openIde}
          onOpenFolder={app.openFolder}
          onOpenUrl={app.openUrl}
          onRefresh={app.refreshAll}
          onNavigate={app.navigateSection}
          onCreateSpecDoc={app.bridges.createSpecDoc}
          onScheduleInCalendar={app.bridges.scheduleIssue}
          onPromoteTodo={(input) => void app.bridges.promoteTodo(input)}
        />

        <ShellSidePanels
          activeSideApp={app.activeSideApp}
          enabledModules={app.settings.enabledModules}
          spotify={app.spotify}
          audioLevels={app.audioLevels.levels}
          hasAudioSignal={app.audioLevels.hasSignal}
          docked={app.isMainWebviewVisible}
          suspended={app.isOverlayOpen}
          onCloseSpotify={() => (app.activeSideApp = null)}
          onCloseDiscord={() => app.toggleSideApp("discord")}
          onOpenUrl={app.openUrl}
        />
      </div>

      {#if app.runner.isConsoleOpen}
        <RunnerConsole
          activeProjectId={app.runner.focusedProjectId}
          runningProcesses={app.runner.processes}
          logsByProject={app.runner.logsByProject}
          onSelectTab={(id) => (app.runner.focusedProjectId = id)}
          onStopProcess={(id) => void app.runner.stop(id)}
          onClearLogs={(id) => app.runner.clearLogs(id)}
          onClose={() => (app.runner.isConsoleOpen = false)}
        />
      {/if}
    </div>
  </div>

  <ShellOverlays
    settings={app.settings}
    preferences={app.preferences}
    dataSources={app.dataSources}
    incidents={app.incidents}
    workspace={app.workspace}
    issuesSession={app.issues}
    docsSession={app.docs}
    calendarSession={app.calendar}
    focus={app.focus}
    toasts={app.toasts}
    nowPlaying={app.nowPlaying}
    audioLevels={app.audioLevels.levels}
    hasAudioSignal={app.audioLevels.hasSignal}
    activeSideApp={app.activeSideApp}
    isMainWebviewVisible={app.isMainWebviewVisible}
    isNotificationsOpen={app.isNotificationsOpen}
    isOnboardingExtraOpen={app.isOnboardingExtraOpen}
    isIntroSplashOpen={app.isIntroSplashOpen}
    isQuickCaptureOpen={app.isQuickCaptureOpen}
    onCloseNotifications={() => (app.isNotificationsOpen = false)}
    onNavigate={app.navigateSection}
    onOpenDocPage={(pageId) => {
      app.navigateSection("docs");
      void app.docs.selectPage(pageId);
    }}
    onCreateDocPage={() => {
      app.navigateSection("docs");
      void app.docs.createPage({ parentId: null, projectKey: "Personnel", title: "Nouvelle page", icon: "file-text" });
    }}
    onOpenConnectedProject={app.openProjectDashboard}
    onNavigateInfraTab={app.navigateInfraTab}
    onNavigateSettingsCategory={app.navigateSettingsCategory}
    onToggleSideApp={app.toggleSideApp}
    onMediaAction={app.handleMediaAction}
    onToggleSidebar={() => app.preferences.toggleSidebar()}
    onOpenProjectSheet={app.openProjectSheet}
    onOpenSite={app.openSiteInspector}
    onOpenConsole={app.openConsoleTab}
    onTriggerFavorite={app.triggerFavorite}
    onOpenOnboarding={() => (app.isOnboardingExtraOpen = true)}
    onCloseOnboarding={() => (app.isOnboardingExtraOpen = false)}
    onReplayIntro={() => (app.isIntroSplashOpen = true)}
    onCloseIntroSplash={() => (app.isIntroSplashOpen = false)}
    onOpenQuickCapture={() => (app.isQuickCaptureOpen = true)}
    onCloseQuickCapture={() => (app.isQuickCaptureOpen = false)}
    onCompleteFocusIssue={app.bridges.completeIssue}
    onAppendFocusNotes={app.bridges.appendIssueNotes}
    onRefresh={app.refreshAll}
  />

  <ToastRegion controller={app.toasts} />
</div>

<style>
  .app-shell { height: 100vh; display: flex; flex-direction: column; overflow: hidden; }
  .global-error { padding: 7px 16px; background: var(--danger-dim); border-bottom: 1px solid var(--danger-border); color: var(--danger-text); display: flex; align-items: center; justify-content: space-between; font-size: 12px; }
  .workspace { flex: 1; min-height: 0; display: flex; }
  .main-column { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .content-row { flex: 1; min-height: 0; display: flex; }
</style>
