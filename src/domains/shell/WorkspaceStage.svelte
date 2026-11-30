<script lang="ts">
  import ApplicationsView from "../applications/ApplicationsView.svelte";
  import AuditLogView from "../command-center/AuditLogView.svelte";
  import CommandCenterView from "../command-center/CommandCenterView.svelte";
  import DataExplorerView from "../command-center/DataExplorerView.svelte";
  import ProjectDashboardView from "../command-center/ProjectDashboardView.svelte";
  import type { ConsoleTabsSession } from "../consoles/console-tabs-session.svelte";
  import type { ConsoleGroupId } from "../consoles/console-types";
  import type { DataSourceSession } from "../data-source/data-source-session.svelte";
  import type { QueryFilter } from "../data-source/generated-types";
  import type { ToastController } from "../design-system/toast-store.svelte";
  import CalendarView from "../calendar/CalendarView.svelte";
  import type { CalendarSession } from "../calendar/calendar-session.svelte";
  import DocsView from "../docs/DocsView.svelte";
  import type { DocsSession } from "../docs/docs-session.svelte";
  import type { FocusSession } from "../focus/focus-session.svelte";
  import type { IncidentsSession } from "../infrastructure/incidents-session.svelte";
  import IssuesView from "../issues/IssuesView.svelte";
  import type { IssuesSession } from "../issues/issues-session.svelte";
  import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
  import type { ProjectEntry } from "../inventory/inventory-types";
  import type { MediaAction } from "../media/media-service";
  import type { NowPlayingDisplay } from "../media/now-playing-display";
  import type { DeployInspectorSession } from "../netlify/deploy-inspector-session.svelte";
  import type { RunnerSession } from "../runner/runner-session.svelte";
  import type { IdeTarget } from "../runner/runner-types";
  import SettingsView from "../settings/SettingsView.svelte";
  import type { PreferencesSession } from "../settings/preferences-session.svelte";
  import type { SettingsSession } from "../settings/settings-session.svelte";
  import type { SettingsCategoryId } from "../settings/settings-types";
  import type { SpotifySession } from "../spotify/spotify-session.svelte";
  import type { StudioSession } from "../studio/studio-session.svelte";
  import DevWorkspaceView from "./DevWorkspaceView.svelte";
  import type { ActiveSection, DevTabId, SideAppId } from "./navigation-types";
  import type { WorkspaceSession } from "./workspace-session.svelte";

  interface Props {
    activeSection: ActiveSection;
    activeProjectId: string | null;
    activeProjectTabId: string;
    onSelectProjectTab: (tabId: string) => void;
    explorerConnectionId: string | null;
    explorerTableName: string | null;
    explorerFilter: QueryFilter | null;
    devTab: DevTabId;
    infraTab: InfrastructureTab;
    settingsCategory: SettingsCategoryId;
    activeProjectSheetId: string | null;
    gitProject: ProjectEntry | null;
    settings: SettingsSession;
    preferences: PreferencesSession;
    dataSources: DataSourceSession;
    toasts: ToastController;
    consoles: ConsoleTabsSession;
    incidents: IncidentsSession;
    issues: IssuesSession;
    docs: DocsSession;
    calendar: CalendarSession;
    focus: FocusSession;
    workspace: WorkspaceSession;
    runner: RunnerSession;
    inspector: DeployInspectorSession;
    spotify: SpotifySession;
    nowPlaying: NowPlayingDisplay;
    studio: StudioSession;
    suspended?: boolean;
    isCloudKeysOpen?: boolean;
    onCloudKeysOpenChange: (open: boolean) => void;
    onSelectDevTab: (tab: DevTabId) => void;
    onNavigateInfraTab: (tab: InfrastructureTab) => void;
    onNavigateSettingsCategory: (cat: SettingsCategoryId) => void;
    onOpenProjectDashboard: (connectionId: string) => void;
    onOpenExplorerTable: (
      connectionId: string,
      tableName: string,
      filter?: QueryFilter | null,
    ) => void;
    onOpenConsole: (title: string, url: string, group: ConsoleGroupId) => void;
    onSelectProjectSheet: (id: string | null) => void;
    onOpenGit: (project: ProjectEntry | null) => void;
    onToggleSideApp: (app: SideAppId) => void;
    onMediaAction: (action: MediaAction) => void;
    onOpenWorkspaceInIde: (ide: IdeTarget) => void;
    onRunProject: (project: ProjectEntry) => void;
    onOpenIde: (path: string) => void;
    onOpenFolder: (path: string) => void;
    onOpenUrl: (url: string) => void;
    onRefresh: () => void;
    onNavigate: (section: ActiveSection) => void;
    onCreateSpecDoc?: (issue: import("../issues/generated-types").IssueRecord) => Promise<void>;
    onScheduleInCalendar?: (issue: import("../issues/generated-types").IssueRecord) => Promise<void>;
    onPromoteTodo?: (input: { projectKey: string; content: string; docTitle: string }) => void;
  }

  let {
    activeSection,
    activeProjectId,
    activeProjectTabId,
    onSelectProjectTab,
    explorerConnectionId,
    explorerTableName,
    explorerFilter,
    devTab,
    infraTab,
    settingsCategory,
    activeProjectSheetId,
    gitProject,
    settings,
    preferences,
    dataSources,
    toasts,
    consoles,
    incidents,
    issues,
    docs,
    calendar,
    focus,
    workspace,
    runner,
    inspector,
    spotify,
    nowPlaying,
    studio,
    suspended = false,
    isCloudKeysOpen = false,
    onCloudKeysOpenChange,
    onSelectDevTab,
    onNavigateInfraTab,
    onNavigateSettingsCategory,
    onOpenProjectDashboard,
    onOpenExplorerTable,
    onOpenConsole,
    onSelectProjectSheet,
    onOpenGit,
    onToggleSideApp,
    onMediaAction,
    onOpenWorkspaceInIde,
    onRunProject,
    onOpenIde,
    onOpenFolder,
    onOpenUrl,
    onRefresh,
    onNavigate,
    onCreateSpecDoc,
    onScheduleInCalendar,
    onPromoteTodo,
  }: Props = $props();

  let activeConnection = $derived(
    dataSources.connections.find((c) => c.id === activeProjectId) ?? null,
  );
  let workspaceRoots = $derived(settings.workspaces.map((w) => w.rootPath));
  let issueProjectNames = $derived([
    ...new Set([
      ...dataSources.connections.map((c) => c.name),
      ...workspace.projects.map((p) => p.name),
    ]),
  ]);
</script>

<main class="main-pane">
  {#key activeSection}
    <div class="stage-shell stage-enter">
      {#if activeSection === "command-center"}
        <CommandCenterView
          {dataSources}
          {workspaceRoots}
          activeIncidents={incidents.activeIncidents}
          theme={settings.theme}
          issues={issues.issues}
          docPages={docs.pages}
          bookings={calendar.bookings}
          focusSummary={focus.summary}
          onOpenConnections={() => onNavigateSettingsCategory("connections")}
          onOpenProject={onOpenProjectDashboard}
          onOpenAudit={() => onNavigate("audit")}
          onOpenIssues={() => onNavigate("issues")}
          onOpenDoc={(pageId) => {
            onNavigate("docs");
            if (pageId) void docs.selectPage(pageId);
          }}
          onOpenCalendar={() => onNavigate("calendar")}
          onOpenFocus={() => focus.openCockpit()}
        />
  {:else if activeSection === "issues"}
    <IssuesView
      session={issues}
      projectNames={issueProjectNames}
      {toasts}
      onStartFocus={(iss) =>
        focus.startSession({
          title: iss.title,
          projectKey: iss.projectKey,
          issueId: iss.id,
          issueIdentifier: iss.identifier,
        })}
      {onCreateSpecDoc}
      {onScheduleInCalendar}
    />
  {:else if activeSection === "docs"}
    <DocsView session={docs} projectNames={issueProjectNames} {toasts} {onPromoteTodo} />
  {:else if activeSection === "calendar"}
    <CalendarView session={calendar} issues={issues.issues} projectNames={issueProjectNames} {toasts} />
  {:else if activeSection === "project"}
    <ProjectDashboardView
      connection={activeConnection}
      activeTabId={activeProjectTabId}
      onSelectTab={onSelectProjectTab}
      {dataSources}
      {toasts}
      theme={settings.theme}
      {onOpenExplorerTable}
      onOpenConnections={() => onNavigateSettingsCategory("connections")}
    />
  {:else if activeSection === "explorer"}
    <DataExplorerView
      {dataSources}
      {toasts}
      initialConnectionId={explorerConnectionId}
      initialTableName={explorerTableName}
      initialFilter={explorerFilter}
      onOpenConnections={() => onNavigateSettingsCategory("connections")}
    />
  {:else if activeSection === "audit"}
    <AuditLogView {dataSources} />
  {:else if activeSection === "dev"}
    <DevWorkspaceView
      {devTab}
      {infraTab}
      {activeProjectSheetId}
      {gitProject}
      {settings}
      {preferences}
      {consoles}
      {incidents}
      {workspace}
      {runner}
      {inspector}
      {studio}
      {suspended}
      {isCloudKeysOpen}
      {onSelectDevTab}
      {onNavigateInfraTab}
      {onCloudKeysOpenChange}
      {onOpenConsole}
      {onSelectProjectSheet}
      {onOpenGit}
      {onRunProject}
      {onOpenIde}
      {onOpenFolder}
      {onOpenUrl}
      {onRefresh}
    />
  {:else if activeSection === "applications"}
    <ApplicationsView
      enabledModules={settings.enabledModules}
      detectedIdes={settings.detectedIdes}
      activeIde={settings.activeIde}
      activeRootPath={settings.activeRootPath}
      spotifyConnected={spotify.isConnected}
      {nowPlaying}
      netlifyAccount={workspace.netlify?.account ?? null}
      netlifySitesCount={workspace.netlify?.sites.length ?? 0}
      cloudProviders={workspace.cloud?.providers ?? []}
      {preferences}
      {onToggleSideApp}
      {onMediaAction}
      {onOpenWorkspaceInIde}
      onSetDefaultIde={(ide) => {
        if (settings.activeWorkspace) {
          void settings.updateWorkspace(settings.activeWorkspace.id, { defaultIde: ide });
        }
      }}
      onOpenConsole={(title, url, grp) => onOpenConsole(title, url, grp)}
      onOpenInfraNetlify={() => onNavigateInfraTab("netlify")}
      onOpenSettingsCategory={onNavigateSettingsCategory}
      onOpenExternal={onOpenUrl}
    />
  {:else}
    <SettingsView
      activeCategory={settingsCategory}
      session={settings}
      {preferences}
      {dataSources}
      {toasts}
      consolesSession={consoles}
      incidentsSession={incidents}
      netlifyAccount={workspace.netlify?.account ?? null}
      cloudProviders={workspace.cloud?.providers ?? []}
      spotifySession={spotify}
      projectsCount={workspace.projects.length}
      onSelectCategory={onNavigateSettingsCategory}
      onOpenProject={onOpenProjectDashboard}
      onRefreshNetlify={onRefresh}
      onRefreshCloud={() => void workspace.refreshCloud()}
      onOpenCloudKeys={settings.enabledModules.cloud
        ? () => {
            onCloudKeysOpenChange(true);
            onNavigateInfraTab("cloud");
          }
        : undefined}
      {onOpenFolder}
    />
  {/if}
    </div>
  {/key}
</main>

<style>
  .main-pane { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
</style>
