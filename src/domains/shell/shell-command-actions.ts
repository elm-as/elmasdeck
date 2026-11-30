import type { ConsoleTabsSession } from "../consoles/console-tabs-session.svelte";
import type { DataSourceSession } from "../data-source/data-source-session.svelte";
import type { DashboardTabSpec } from "../data-source/generated-types";
import type { EmbeddedSlot } from "../embedded-view/embedded-view-service";
import type { IncidentsSession } from "../infrastructure/incidents-session.svelte";
import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
import type { ProjectEntry } from "../inventory/inventory-types";
import { sendMediaCommand, type MediaAction } from "../media/media-service";
import type { SystemMediaSession } from "../media/system-media-session.svelte";
import type { DeployInspectorSession } from "../netlify/deploy-inspector-session.svelte";
import type { RunnerSession } from "../runner/runner-session.svelte";
import type { PreferencesSession } from "../settings/preferences-session.svelte";
import type { SettingsSession } from "../settings/settings-session.svelte";
import type { EnabledModulesDto } from "../settings/settings-types";
import type { SpotifySession } from "../spotify/spotify-session.svelte";
import type { FocusSession } from "../focus/focus-session.svelte";
import { handleAppShortcut } from "./keyboard-shortcuts";
import type { ActiveSection, DevTabId, SideAppId } from "./navigation-types";
import type { WorkspaceSession } from "./workspace-session.svelte";

export interface ModuleVisibilitySnapshot {
  netlify: boolean;
  cloud: boolean;
  discord: boolean;
}

export interface ShellModuleSyncHost {
  settings: SettingsSession;
  workspace: WorkspaceSession;
  inspector: DeployInspectorSession;
  infraTab: InfrastructureTab;
  activeSideApp: SideAppId | null;
  isCloudKeysOpen: boolean;
  hideViews: (slot?: EmbeddedSlot) => void;
}

export interface ShellMediaActionDeps {
  spotify: SpotifySession;
  systemMedia: SystemMediaSession;
  onError: (message: string) => void;
}

export interface ShellIncidentSyncDeps {
  incidents: IncidentsSession;
  preferences: PreferencesSession;
  workspace: WorkspaceSession;
}

export interface ShellShortcutHost {
  settings: SettingsSession;
  preferences: PreferencesSession;
  inspector: DeployInspectorSession;
  focus: FocusSession;
  activeSection: ActiveSection;
  previousSection: ActiveSection;
  devTab: DevTabId;
  infraTab: InfrastructureTab;
  isOverlayOpen: boolean;
  isOnboardingExtraOpen: boolean;
  isQuickCaptureOpen: boolean;
  isNotificationsOpen: boolean;
  isCloudKeysOpen: boolean;
  gitProject: ProjectEntry | null;
  activeProjectSheetId: string | null;
  activeSideApp: SideAppId | null;
  navigateSection: (section: ActiveSection) => void;
  refreshAll: () => void;
  closeSideApp: () => void;
}

const DEV_TAB_LABELS: Record<DevTabId, string> = {
  infrastructure: "Infra",
  consoles: "Consoles",
  projects: "Projets & Git",
};

/**
 * Computes the contextual breadcrumb label for the active section, project, or Dev sub-tab.
 */
export function deriveShellContextLabel(input: {
  activeSection: ActiveSection;
  activeProjectId: string | null;
  devTab: DevTabId;
  infraTab: InfrastructureTab;
  consoles: ConsoleTabsSession;
  dataSources: DataSourceSession;
}): string {
  if (input.activeSection === "project" && input.activeProjectId) {
    return input.dataSources.connections.find((c) => c.id === input.activeProjectId)?.name ?? "";
  }
  if (input.activeSection === "dev") {
    if (input.devTab === "consoles" && input.consoles.activeTab) {
      return `${DEV_TAB_LABELS.consoles} · ${input.consoles.activeTab.title}`;
    }
    return DEV_TAB_LABELS[input.devTab];
  }
  return "";
}

/**
 * Computes sidebar badge counters for Command Center sections.
 */
export function computeShellNavCounts(
  workspace: WorkspaceSession,
  consoles: ConsoleTabsSession,
  settings: SettingsSession,
) {
  return {
    dev: workspace.projects.length + workspace.activePorts.length + (workspace.netlify?.sites.length ?? 0),
    consoles: consoles.tabs.length || workspace.detectedAdminCount,
    applications:
      (settings.enabledModules.spotify ? 1 : 0) +
      (settings.enabledModules.discord ? 1 : 0) +
      settings.detectedIdes.filter((i) => i.available).length,
  };
}

export async function runSafeShellAction(
  task: () => Promise<void>,
  onError: (message: string) => void,
): Promise<void> {
  try {
    await task();
  } catch (err) {
    onError(err instanceof Error ? err.message : String(err));
  }
}

export function executeShellMediaAction(deps: ShellMediaActionDeps, action: MediaAction): void {
  if (deps.spotify.isConnected) {
    if (action === "play_pause") void deps.spotify.togglePlay();
    else void deps.spotify.run({ type: action });
    return;
  }
  void runSafeShellAction(() => sendMediaCommand(action), deps.onError);
  setTimeout(() => void deps.systemMedia.refresh(), 450);
}

export function launchShellProject(runner: RunnerSession, project: ProjectEntry): void {
  if (!project.devCommand) return;
  void runner.start({
    projectId: project.id,
    projectPath: project.path,
    command: project.devCommand,
  });
}

export function reconcileShellIncidents(deps: ShellIncidentSyncDeps): void {
  const notif = deps.preferences.prefs.notifications;
  deps.incidents.reconcile({
    healthChecks: notif.httpAlerts ? deps.workspace.healthChecks : [],
    sites: notif.deployAlerts ? (deps.workspace.netlify?.sites ?? []) : [],
    cloud: notif.deployAlerts ? deps.workspace.cloud : null,
  });
}

function syncNetlifyToggle(host: ShellModuleSyncHost, wasEnabled: boolean, mods: EnabledModulesDto): void {
  if (mods.netlify === wasEnabled) return;
  if (!mods.netlify) {
    if (host.infraTab === "netlify") host.infraTab = "supervision";
    host.inspector.close();
    host.workspace.clearNetlifyData();
    return;
  }
  if (host.settings.activeRootPath.trim()) {
    void host.workspace.refreshAll(host.settings.activeRootPath, mods);
  }
}

function syncCloudToggle(host: ShellModuleSyncHost, wasEnabled: boolean, mods: EnabledModulesDto): void {
  if (mods.cloud === wasEnabled) return;
  if (!mods.cloud) {
    if (host.infraTab === "cloud") host.infraTab = "supervision";
    host.isCloudKeysOpen = false;
    host.workspace.clearCloudData();
    return;
  }
  if (host.settings.activeRootPath.trim()) {
    void host.workspace.refreshCloud();
  }
}

function syncDiscordToggle(host: ShellModuleSyncHost, wasEnabled: boolean, mods: EnabledModulesDto): void {
  if (mods.discord === wasEnabled || mods.discord) return;
  if (host.activeSideApp === "discord") {
    host.hideViews("drawer");
    host.activeSideApp = null;
  }
}

export function reconcileModuleToggles(
  host: ShellModuleSyncHost,
  prev: ModuleVisibilitySnapshot,
): ModuleVisibilitySnapshot {
  if (!host.settings.isInitialized) return prev;
  const mods = host.settings.enabledModules;
  syncNetlifyToggle(host, prev.netlify, mods);
  syncCloudToggle(host, prev.cloud, mods);
  syncDiscordToggle(host, prev.discord, mods);
  return { netlify: mods.netlify, cloud: mods.cloud, discord: mods.discord };
}

export function handleShellKeydown(event: KeyboardEvent, host: ShellShortcutHost): void {
  if (event.key === "Escape" && !host.isOverlayOpen && host.activeSection === "settings") {
    event.preventDefault();
    host.navigateSection(host.previousSection === "settings" ? "command-center" : host.previousSection);
    return;
  }
  handleAppShortcut(event, {
    settings: host.settings,
    isOnboardingExtraOpen: host.isOnboardingExtraOpen,
    isFocusCockpitOpen: host.focus.isCockpitOpen,
    isQuickCaptureOpen: host.isQuickCaptureOpen,
    isNotificationsOpen: host.isNotificationsOpen,
    isCloudKeysOpen: host.activeSection === "dev" && host.devTab === "infrastructure" && host.infraTab === "cloud" && host.isCloudKeysOpen,
    isGitOpen: host.activeSection === "dev" && host.devTab === "projects" && host.gitProject !== null,
    isInspectorOpen: host.activeSection === "dev" && host.devTab === "infrastructure" && host.infraTab === "netlify" && host.inspector.site !== null,
    isProjectSheetOpen: host.activeSection === "dev" && host.devTab === "projects" && host.activeProjectSheetId !== null,
    hasActiveSideApp: host.activeSideApp !== null,
    onNavigate: host.navigateSection,
    onToggleSidebar: () => host.preferences.toggleSidebar(),
    onRefresh: host.refreshAll,
    onToggleFocusCockpit: () => (host.focus.isCockpitOpen ? host.focus.closeCockpit() : host.focus.openCockpit()),
    onToggleQuickCapture: () => (host.isQuickCaptureOpen = !host.isQuickCaptureOpen),
    closeOnboardingExtra: () => (host.isOnboardingExtraOpen = false),
    closeFocusCockpit: () => host.focus.closeCockpit(),
    closeQuickCapture: () => (host.isQuickCaptureOpen = false),
    closeNotifications: () => (host.isNotificationsOpen = false),
    closeCloudKeys: () => (host.isCloudKeysOpen = false),
    closeGit: () => (host.gitProject = null),
    closeInspector: () => host.inspector.close(),
    closeProjectSheet: () => (host.activeProjectSheetId = null),
    closeSideApp: host.closeSideApp,
  });
}

/**
 * Extrait l'onglet de synthèse associé à chaque connexion active pour la sidebar.
 */
export function buildProjectTabsMap(
  dashboardsByKey: Readonly<Record<string, { tabs: DashboardTabSpec[] }>>,
): Record<string, DashboardTabSpec[]> {
  const map: Record<string, DashboardTabSpec[]> = {};
  for (const [key, spec] of Object.entries(dashboardsByKey)) {
    const connId = key.split(":")[0];
    if (connId && spec.tabs.length > 0 && !map[connId]) {
      map[connId] = spec.tabs;
    }
  }
  return map;
}
