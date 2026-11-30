import { isTauri } from "@tauri-apps/api/core";
import { ConsoleTabsSession } from "../consoles/console-tabs-session.svelte";
import type { ConsoleGroupId } from "../consoles/console-types";
import { DataSourceSession } from "../data-source/data-source-session.svelte";
import type { DashboardTabSpec, QueryFilter } from "../data-source/generated-types";
import { ToastController } from "../design-system/toast-store.svelte";
import { hideAllEmbeddedViews, type EmbeddedSlot } from "../embedded-view/embedded-view-service";
import { IncidentsSession } from "../infrastructure/incidents-session.svelte";
import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
import type { ProjectEntry } from "../inventory/inventory-types";
import { AudioLevelsSession } from "../media/audio-levels-session.svelte";
import type { MediaAction } from "../media/media-service";
import { resolveNowPlayingDisplay } from "../media/now-playing-display";
import { SystemMediaSession } from "../media/system-media-session.svelte";
import { DeployInspectorSession } from "../netlify/deploy-inspector-session.svelte";
import type { NetlifySiteSummary } from "../netlify/netlify-types";
import { RunnerSession } from "../runner/runner-session.svelte";
import { openExternalUrl, openProjectFolder, openProjectInIde } from "../runner/runner-service";
import type { IdeTarget } from "../runner/runner-types";
import { PreferencesSession } from "../settings/preferences-session.svelte";
import type { FavoriteItem } from "../settings/preferences-types";
import { SettingsSession } from "../settings/settings-session.svelte";
import { CalendarSession } from "../calendar/calendar-session.svelte";
import { DocsSession } from "../docs/docs-session.svelte";
import { FocusSession } from "../focus/focus-session.svelte";
import { IssuesSession } from "../issues/issues-session.svelte";
import type { SettingsCategoryId } from "../settings/settings-types";
import { SpotifySession } from "../spotify/spotify-session.svelte";
import { StudioSession } from "../studio/studio-session.svelte";
import { ALL_NAV_SECTIONS } from "./navigation-catalog";
import type { ActiveSection, DevTabId, SideAppId } from "./navigation-types";
import { createWorkspaceBridges } from "./workspace-bridges";
import {
  buildProjectTabsMap,
  computeShellNavCounts,
  deriveShellContextLabel,
  executeShellMediaAction,
  handleShellKeydown,
  launchShellProject,
  reconcileModuleToggles,
  reconcileShellIncidents,
  runSafeShellAction,
  type ModuleVisibilitySnapshot,
} from "./shell-command-actions";
import { WorkspaceSession } from "./workspace-session.svelte";

/**
 * Coordonne le Command Center réel, les sources de données, les onglets Dev et les paramètres.
 */
export class AppShellController {
  activeSection = $state<ActiveSection>("command-center");
  previousSection = $state<ActiveSection>("command-center");
  activeProjectId = $state<string | null>(null);
  activeProjectTabId = $state("overview");
  explorerConnectionId = $state<string | null>(null);
  explorerTableName = $state<string | null>(null);
  explorerFilter = $state<QueryFilter | null>(null);
  devTab = $state<DevTabId>("infrastructure");
  infraTab = $state<InfrastructureTab>("supervision");
  settingsCategory = $state<SettingsCategoryId>("connections");
  activeSideApp = $state<SideAppId | null>(null);
  activeProjectSheetId = $state<string | null>(null);
  isCloudKeysOpen = $state(false);
  isNotificationsOpen = $state(false);
  isOnboardingExtraOpen = $state(false);
  isIntroSplashOpen = $state(true);
  isQuickCaptureOpen = $state(false);
  gitProject = $state<ProjectEntry | null>(null);
  globalError = $state<string | null>(null);

  readonly reportError = (message: string) => {
    this.globalError = message;
  };
  readonly toasts = new ToastController();
  readonly dataSources = new DataSourceSession();
  readonly settings = new SettingsSession(this.reportError);
  readonly issues = new IssuesSession();
  readonly docs = new DocsSession();
  readonly calendar = new CalendarSession();
  readonly focus = new FocusSession();
  readonly preferences = new PreferencesSession();
  readonly consoles = new ConsoleTabsSession();
  readonly incidents = new IncidentsSession();
  readonly workspace = new WorkspaceSession(this.reportError);
  readonly runner = new RunnerSession(this.reportError);
  readonly inspector = new DeployInspectorSession();
  readonly spotify = new SpotifySession();
  readonly systemMedia = new SystemMediaSession();
  readonly audioLevels = new AudioLevelsSession();
  readonly studio = new StudioSession(this.reportError);

  #lastScannedRoot = "";
  #isMediaRunning = false;
  #moduleSnapshot: ModuleVisibilitySnapshot = { netlify: true, cloud: true, discord: true };
  #autoRefreshTimer: ReturnType<typeof setInterval> | null = null;

  nowPlaying = $derived(resolveNowPlayingDisplay(this.spotify.playback, this.systemMedia.info));
  isOverlayOpen = $derived(
    this.settings.hasActiveOverlay ||
      this.isOnboardingExtraOpen ||
      this.isNotificationsOpen ||
      this.isIntroSplashOpen ||
      this.focus.isCockpitOpen ||
      this.isQuickCaptureOpen,
  );
  isMainWebviewVisible = $derived(
    this.activeSection === "dev" && this.devTab === "consoles" && this.consoles.activeTab !== null,
  );
  counts = $derived({
    ...computeShellNavCounts(this.workspace, this.consoles, this.settings),
    issues: this.issues.openCount,
    docs: this.docs.pageCount,
    calendar: this.calendar.upcomingCount,
  });
  projectTabsByConnection = $derived(buildProjectTabsMap(this.dataSources.dashboardsByKey));
  sectionLabel = $derived(
    ALL_NAV_SECTIONS.find((s) => s.id === this.activeSection)?.label ??
      (this.activeSection === "project" ? "Projet" : "Command Center"),
  );
  contextLabel = $derived(
    deriveShellContextLabel({
      activeSection: this.activeSection,
      activeProjectId: this.activeProjectId,
      devTab: this.devTab,
      infraTab: this.infraTab,
      consoles: this.consoles,
      dataSources: this.dataSources,
    }),
  );

  hideViews = (slot?: EmbeddedSlot): void => {
    if (isTauri()) void hideAllEmbeddedViews(slot).catch(() => {});
  };

  resetWorkspaceViewState(): void {
    this.gitProject = null;
    this.activeProjectSheetId = null;
    this.isCloudKeysOpen = false;
    this.inspector.close();
    this.consoles.openCatalog();
    this.hideViews("main");
  }

  syncRootPath(): void {
    if (!this.settings.isInitialized) return;
    const root = this.settings.activeRootPath.trim();
    if (!root) {
      if (this.#lastScannedRoot === "") return;
      this.#lastScannedRoot = "";
      this.resetWorkspaceViewState();
      this.workspace.clearWorkspaceData();
      return;
    }
    if (root === this.#lastScannedRoot) return;
    this.#lastScannedRoot = root;
    this.resetWorkspaceViewState();
    this.workspace.clearWorkspaceData();
    void this.workspace.refreshAll(root, this.settings.enabledModules);
  }

  syncIncidents(): void {
    reconcileShellIncidents({
      incidents: this.incidents,
      preferences: this.preferences,
      workspace: this.workspace,
    });
  }

  syncAutoRefresh(): () => void {
    if (this.#autoRefreshTimer) clearInterval(this.#autoRefreshTimer);
    this.#autoRefreshTimer = null;
    const mins = this.preferences.prefs.autoRefreshMinutes;
    if (mins > 0) this.#autoRefreshTimer = setInterval(() => this.refreshAll(), mins * 60_000);
    return () => {
      if (this.#autoRefreshTimer) clearInterval(this.#autoRefreshTimer);
      this.#autoRefreshTimer = null;
    };
  }

  syncMediaPolling(): void {
    const enabled = this.settings.isInitialized && this.settings.enabledModules.spotify;
    if (enabled && !this.#isMediaRunning) {
      this.#isMediaRunning = true;
      void this.spotify.start();
      this.systemMedia.start();
      return;
    }
    if (!enabled && this.#isMediaRunning) {
      this.#isMediaRunning = false;
      this.spotify.stop();
      this.systemMedia.stop();
      this.audioLevels.setActive(false);
      if (this.activeSideApp === "spotify") this.activeSideApp = null;
    }
  }

  syncAudioLevels(): void {
    this.audioLevels.setActive(
      this.settings.isInitialized && this.settings.enabledModules.spotify && this.nowPlaying.isPlaying,
    );
  }

  syncModuleVisibility(): void {
    this.#moduleSnapshot = reconcileModuleToggles(this, this.#moduleSnapshot);
  }

  navigateSection = (next: ActiveSection): void => {
    if (next !== "dev" || this.devTab !== "consoles") this.hideViews("main");
    if (next === "settings" && this.activeSection !== "settings") {
      this.previousSection = this.activeSection;
    }
    this.activeSection = next;
  };

  openProjectDashboard = (connectionId: string): void => {
    this.hideViews("main");
    this.activeProjectId = connectionId;
    this.activeProjectTabId = "overview";
    this.activeSection = "project";
  };

  openProjectTab = (connectionId: string, tabId: string): void => {
    this.hideViews("main");
    this.activeProjectId = connectionId;
    this.activeProjectTabId = tabId;
    this.activeSection = "project";
  };

  openExplorerTable = (
    connectionId: string,
    tableName: string,
    filter: QueryFilter | null = null,
  ): void => {
    this.hideViews("main");
    this.explorerConnectionId = connectionId;
    this.explorerTableName = tableName;
    this.explorerFilter = filter;
    this.activeSection = "explorer";
  };

  navigateDevTab = (tab: DevTabId): void => {
    if (tab !== "consoles") this.hideViews("main");
    this.devTab = tab;
    this.activeSection = "dev";
  };

  navigateInfraTab = (tab: InfrastructureTab): void => {
    this.hideViews("main");
    this.infraTab = tab;
    this.devTab = "infrastructure";
    this.activeSection = "dev";
  };

  navigateSettingsCategory = (cat: SettingsCategoryId): void => {
    this.hideViews("main");
    if (this.activeSection !== "settings") this.previousSection = this.activeSection;
    this.settingsCategory = cat;
    this.activeSection = "settings";
  };

  openConsoleTab = (title: string, url: string, group: ConsoleGroupId): void => {
    this.consoles.openOrFocusTab({ title, url, group });
    this.devTab = "consoles";
    this.activeSection = "dev";
  };

  openSiteInspector = (site: NetlifySiteSummary): void => {
    this.hideViews("main");
    this.infraTab = "netlify";
    this.devTab = "infrastructure";
    this.activeSection = "dev";
    void this.inspector.open(site);
  };

  triggerFavorite = (fav: FavoriteItem): void => {
    if (fav.kind === "project") this.openProjectSheet(fav.target);
    else if (fav.kind === "console") this.openConsoleTab(fav.label, fav.target, "admin");
    else if (fav.id === "app-spotify") this.toggleSideApp("spotify");
    else if (fav.id === "app-discord") this.toggleSideApp("discord");
    else this.navigateSection("applications");
  };

  toggleSideApp = (app: SideAppId): void => {
    if (this.activeSideApp === "discord") this.hideViews("drawer");
    this.activeSideApp = this.activeSideApp === app ? null : app;
  };

  closeSideApp = (): void => {
    if (this.activeSideApp === "discord") this.hideViews("drawer");
    this.activeSideApp = null;
  };

  openProjectSheet = (projectId: string): void => {
    this.hideViews("main");
    this.activeProjectSheetId = projectId;
    this.devTab = "projects";
    this.activeSection = "dev";
  };

  handleMediaAction = (action: MediaAction): void => {
    executeShellMediaAction(
      { spotify: this.spotify, systemMedia: this.systemMedia, onError: this.reportError },
      action,
    );
  };

  runProject = (project: ProjectEntry): void => launchShellProject(this.runner, project);

  refreshAll = (): void => {
    this.globalError = null;
    void this.dataSources.refreshAll();
    void this.issues.refresh();
    void this.docs.refresh();
    void this.calendar.refresh();
    void this.focus.refresh();
    const root = this.settings.activeRootPath.trim();
    if (!root || root !== this.#lastScannedRoot) return;
    void this.workspace.refreshAll(root, this.settings.enabledModules);
  };

  onWindowKeydown = (event: KeyboardEvent): void => handleShellKeydown(event, this);

  openUrl = (url: string): void => void runSafeShellAction(() => openExternalUrl(url), this.reportError);
  openIde = (path: string): void =>
    void runSafeShellAction(() => openProjectInIde(path, this.settings.activeIde), this.reportError);
  openWorkspaceInSpecificIde = (ide: IdeTarget): void => {
    if (!this.settings.activeRootPath) return;
    void runSafeShellAction(() => openProjectInIde(this.settings.activeRootPath, ide), this.reportError);
  };
  openFolder = (path: string): void =>
    void runSafeShellAction(() => openProjectFolder(path), this.reportError);

  mount(): () => void {
    let detachRunner: (() => void) | null = null;
    let detachAudio: (() => void) | null = null;
    void this.runner.attach().then((detach) => (detachRunner = detach));
    void this.audioLevels.attach().then((detach) => (detachAudio = detach));
    void this.studio.load();
    void this.settings.initialize();
    void this.dataSources.refreshAll();
    void this.issues.refresh();
    void this.docs.refresh();
    void this.calendar.refresh();
    void this.focus.refresh();
    return () => {
      detachRunner?.();
      detachAudio?.();
      this.focus.destroy();
      this.spotify.stop();
      this.systemMedia.stop();
    };
  }
  readonly bridges = createWorkspaceBridges({
    docs: this.docs,
    calendar: this.calendar,
    issues: this.issues,
    toasts: this.toasts,
    navigateSection: (sec) => this.navigateSection(sec),
  });
}
