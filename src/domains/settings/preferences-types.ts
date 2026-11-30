export type UiDensity = "comfortable" | "compact";
export type ProjectsDefaultView = "table" | "cards";
export type AutoRefreshMinutes = 0 | 1 | 5;

export interface OverviewWidgetsConfig {
  incidents: boolean;
  recentProjects: boolean;
  httpAndPorts: boolean;
  quickConsoles: boolean;
  tasks: boolean;
  techAndIntegrations: boolean;
}

export interface NotificationPrefs {
  incidentBadge: boolean;
  httpAlerts: boolean;
  deployAlerts: boolean;
  runnerExitAlerts: boolean;
}

export interface FavoriteItem {
  id: string;
  kind: "project" | "console" | "app";
  label: string;
  target: string;
}

export interface WorkspacePreferences {
  density: UiDensity;
  reducedMotion: boolean;
  sidebarCollapsed: boolean;
  defaultProjectsView: ProjectsDefaultView;
  confirmStopRunner: boolean;
  autoRefreshMinutes: AutoRefreshMinutes;
  overviewWidgets: OverviewWidgetsConfig;
  notifications: NotificationPrefs;
  favorites: FavoriteItem[];
}

export const PREFERENCES_STORAGE_KEY = "elmasdeck.preferences.v1";

export const DEFAULT_OVERVIEW_WIDGETS: OverviewWidgetsConfig = {
  incidents: true,
  recentProjects: true,
  httpAndPorts: true,
  quickConsoles: true,
  tasks: true,
  techAndIntegrations: true,
};

export const DEFAULT_NOTIFICATIONS: NotificationPrefs = {
  incidentBadge: true,
  httpAlerts: true,
  deployAlerts: true,
  runnerExitAlerts: true,
};

/**
 * Returns default desktop UI preferences when no local profile exists yet.
 */
export function createDefaultPreferences(): WorkspacePreferences {
  return {
    density: "comfortable",
    reducedMotion: false,
    sidebarCollapsed: false,
    defaultProjectsView: "table",
    confirmStopRunner: true,
    autoRefreshMinutes: 0,
    overviewWidgets: { ...DEFAULT_OVERVIEW_WIDGETS },
    notifications: { ...DEFAULT_NOTIFICATIONS },
    favorites: [],
  };
}
