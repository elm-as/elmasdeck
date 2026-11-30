<script lang="ts">
  import ConsolesView from "../consoles/ConsolesView.svelte";
  import type { ConsoleTabsSession } from "../consoles/console-tabs-session.svelte";
  import type { ConsoleGroupId } from "../consoles/console-types";
  import GitPanel from "../git/GitPanel.svelte";
  import InfrastructureView from "../infrastructure/InfrastructureView.svelte";
  import type { IncidentsSession } from "../infrastructure/incidents-session.svelte";
  import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
  import ProjectTable from "../inventory/ProjectTable.svelte";
  import type { ProjectEntry } from "../inventory/inventory-types";
  import type { DeployInspectorSession } from "../netlify/deploy-inspector-session.svelte";
  import type { RunnerSession } from "../runner/runner-session.svelte";
  import type { PreferencesSession } from "../settings/preferences-session.svelte";
  import type { SettingsSession } from "../settings/settings-session.svelte";
  import type { StudioSession } from "../studio/studio-session.svelte";
  import AppIcon from "./AppIcon.svelte";
  import type { DevTabId } from "./navigation-types";
  import type { WorkspaceSession } from "./workspace-session.svelte";

  interface Props {
    devTab: DevTabId;
    infraTab: InfrastructureTab;
    activeProjectSheetId: string | null;
    gitProject: ProjectEntry | null;
    settings: SettingsSession;
    preferences: PreferencesSession;
    consoles: ConsoleTabsSession;
    incidents: IncidentsSession;
    workspace: WorkspaceSession;
    runner: RunnerSession;
    inspector: DeployInspectorSession;
    studio: StudioSession;
    suspended?: boolean;
    isCloudKeysOpen?: boolean;
    onSelectDevTab: (tab: DevTabId) => void;
    onNavigateInfraTab: (tab: InfrastructureTab) => void;
    onCloudKeysOpenChange: (open: boolean) => void;
    onOpenConsole: (title: string, url: string, group: ConsoleGroupId) => void;
    onSelectProjectSheet: (id: string | null) => void;
    onOpenGit: (project: ProjectEntry | null) => void;
    onRunProject: (project: ProjectEntry) => void;
    onOpenIde: (path: string) => void;
    onOpenFolder: (path: string) => void;
    onOpenUrl: (url: string) => void;
    onRefresh: () => void;
  }

  let {
    devTab,
    infraTab,
    activeProjectSheetId,
    gitProject,
    settings,
    preferences,
    consoles,
    incidents,
    workspace,
    runner,
    inspector,
    studio,
    suspended = false,
    isCloudKeysOpen = false,
    onSelectDevTab,
    onNavigateInfraTab,
    onCloudKeysOpenChange,
    onOpenConsole,
    onSelectProjectSheet,
    onOpenGit,
    onRunProject,
    onOpenIde,
    onOpenFolder,
    onOpenUrl,
    onRefresh,
  }: Props = $props();
</script>

<section class="dev-shell">
  <nav class="underline-tabs" aria-label="Sous-sections Dev">
    <button
      type="button"
      class="underline-tab"
      role="tab"
      aria-selected={devTab === "infrastructure"}
      onclick={() => onSelectDevTab("infrastructure")}
    >
      <AppIcon name="infrastructure" size={14} />
      <span>Infra</span>
    </button>
    <button
      type="button"
      class="underline-tab"
      role="tab"
      aria-selected={devTab === "consoles"}
      onclick={() => onSelectDevTab("consoles")}
    >
      <AppIcon name="consoles" size={14} />
      <span>Consoles</span>
    </button>
    <button
      type="button"
      class="underline-tab"
      role="tab"
      aria-selected={devTab === "projects"}
      onclick={() => onSelectDevTab("projects")}
    >
      <AppIcon name="projects" size={14} />
      <span>Projets & Git</span>
    </button>
  </nav>

  <div class="dev-body">
    {#if devTab === "infrastructure"}
      <InfrastructureView
        activeTab={infraTab}
        enabledModules={settings.enabledModules}
        netlifyAccount={workspace.netlify?.account ?? null}
        sites={workspace.netlify?.sites ?? []}
        localBySiteId={workspace.localBySiteId}
        cloudOverview={workspace.cloud}
        healthChecks={workspace.healthChecks}
        healthByUrl={workspace.healthByUrl}
        activePorts={workspace.activePorts}
        {incidents}
        {inspector}
        isLoading={workspace.isLoading}
        isCheckingHealth={workspace.isCheckingHealth}
        isRefreshingCloud={workspace.isRefreshingCloud}
        {isCloudKeysOpen}
        onSelectTab={onNavigateInfraTab}
        {onCloudKeysOpenChange}
        onRefreshCloud={() => void workspace.refreshCloud()}
        onRunHealthChecks={() => void workspace.runHealthChecks()}
        onOpenConsole={(title, url, grp) => onOpenConsole(title, url, grp)}
        {onOpenUrl}
        {onOpenIde}
        {onOpenFolder}
        onRunLocal={onRunProject}
      />
    {:else if devTab === "consoles"}
      <ConsolesView
        session={consoles}
        {preferences}
        portals={workspace.adminPortals}
        cloudServices={workspace.cloud?.services ?? []}
        activePorts={workspace.activePorts}
        isProbing={workspace.isProbingAdmins}
        {suspended}
        onReprobe={() => void workspace.runAdminProbes()}
        onOpenExternal={onOpenUrl}
        {onOpenIde}
      />
    {:else}
      <div class="projects-split">
        <div class="projects-main">
          <ProjectTable
            projects={workspace.projects}
            sites={workspace.netlify?.sites ?? []}
            metaById={studio.projects}
            runningProcesses={runner.processes}
            {preferences}
            activeSheetId={activeProjectSheetId}
            isLoading={workspace.isLoading}
            onSelectSheet={onSelectProjectSheet}
            onSaveMeta={(id, meta) => void studio.updateMeta(id, meta)}
            {onOpenIde}
            {onOpenFolder}
            {onRunProject}
            onStopProject={(id) => void runner.stop(id)}
            onOpenGit={(project) => onOpenGit(project)}
            onOpenExternal={onOpenUrl}
          />
        </div>

        {#if gitProject}
          {#key gitProject.path}
            <GitPanel
              projectName={gitProject.name}
              projectPath={gitProject.path}
              onClose={() => onOpenGit(null)}
              onChanged={onRefresh}
            />
          {/key}
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .dev-shell {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .dev-body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .projects-split {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  .projects-main {
    flex: 1;
    min-width: 0;
    min-height: 0;
  }
</style>
