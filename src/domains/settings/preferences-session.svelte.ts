import {
  createDefaultPreferences,
  DEFAULT_NOTIFICATIONS,
  DEFAULT_OVERVIEW_WIDGETS,
  PREFERENCES_STORAGE_KEY,
  type AutoRefreshMinutes,
  type FavoriteItem,
  type NotificationPrefs,
  type OverviewWidgetsConfig,
  type ProjectsDefaultView,
  type UiDensity,
  type WorkspacePreferences,
} from "./preferences-types";

function isRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === "object" && val !== null && !Array.isArray(val);
}

/**
 * Sanitizes persisted desktop preferences into an immutable WorkspacePreferences object.
 */
export function normalizePreferences(raw: unknown): WorkspacePreferences {
  const fallback = createDefaultPreferences();
  if (!isRecord(raw)) return fallback;

  const density: UiDensity = raw.density === "compact" ? "compact" : "comfortable";
  const defaultProjectsView: ProjectsDefaultView =
    raw.defaultProjectsView === "cards" ? "cards" : "table";
  const autoRefreshMinutes: AutoRefreshMinutes =
    raw.autoRefreshMinutes === 1 || raw.autoRefreshMinutes === 5 ? raw.autoRefreshMinutes : 0;

  const rawWidgets = isRecord(raw.overviewWidgets) ? raw.overviewWidgets : {};
  const overviewWidgets: OverviewWidgetsConfig = {
    incidents: typeof rawWidgets.incidents === "boolean" ? rawWidgets.incidents : DEFAULT_OVERVIEW_WIDGETS.incidents,
    recentProjects: typeof rawWidgets.recentProjects === "boolean" ? rawWidgets.recentProjects : DEFAULT_OVERVIEW_WIDGETS.recentProjects,
    httpAndPorts: typeof rawWidgets.httpAndPorts === "boolean" ? rawWidgets.httpAndPorts : DEFAULT_OVERVIEW_WIDGETS.httpAndPorts,
    quickConsoles: typeof rawWidgets.quickConsoles === "boolean" ? rawWidgets.quickConsoles : DEFAULT_OVERVIEW_WIDGETS.quickConsoles,
    tasks: typeof rawWidgets.tasks === "boolean" ? rawWidgets.tasks : DEFAULT_OVERVIEW_WIDGETS.tasks,
    techAndIntegrations: typeof rawWidgets.techAndIntegrations === "boolean" ? rawWidgets.techAndIntegrations : DEFAULT_OVERVIEW_WIDGETS.techAndIntegrations,
  };

  const rawNotif = isRecord(raw.notifications) ? raw.notifications : {};
  const notifications: NotificationPrefs = {
    incidentBadge: typeof rawNotif.incidentBadge === "boolean" ? rawNotif.incidentBadge : DEFAULT_NOTIFICATIONS.incidentBadge,
    httpAlerts: typeof rawNotif.httpAlerts === "boolean" ? rawNotif.httpAlerts : DEFAULT_NOTIFICATIONS.httpAlerts,
    deployAlerts: typeof rawNotif.deployAlerts === "boolean" ? rawNotif.deployAlerts : DEFAULT_NOTIFICATIONS.deployAlerts,
    runnerExitAlerts: typeof rawNotif.runnerExitAlerts === "boolean" ? rawNotif.runnerExitAlerts : DEFAULT_NOTIFICATIONS.runnerExitAlerts,
  };

  const favorites: FavoriteItem[] = Array.isArray(raw.favorites)
    ? raw.favorites
        .filter((f): f is FavoriteItem =>
          isRecord(f) &&
          typeof f.id === "string" &&
          (f.kind === "project" || f.kind === "console" || f.kind === "app") &&
          typeof f.label === "string" &&
          typeof f.target === "string",
        )
        .slice(0, 24)
    : [];

  return {
    density,
    reducedMotion: Boolean(raw.reducedMotion),
    sidebarCollapsed: Boolean(raw.sidebarCollapsed),
    defaultProjectsView,
    confirmStopRunner: typeof raw.confirmStopRunner === "boolean" ? raw.confirmStopRunner : true,
    autoRefreshMinutes,
    overviewWidgets,
    notifications,
    favorites,
  };
}

/**
 * Applies density and motion attributes onto `document.documentElement`.
 */
export function applyPreferencesToDocument(prefs: WorkspacePreferences): void {
  if (typeof document === "undefined") return;
  document.documentElement.dataset.density = prefs.density;
  document.documentElement.dataset.motion = prefs.reducedMotion ? "reduced" : "standard";
}

/**
 * Reactive owner of desktop layout preferences, favorites, widget visibility, and notification flags.
 */
export class PreferencesSession {
  prefs = $state<WorkspacePreferences>(createDefaultPreferences());

  constructor() {
    this.load();
  }

  load(): void {
    if (typeof localStorage === "undefined") return;
    try {
      const raw = localStorage.getItem(PREFERENCES_STORAGE_KEY);
      this.prefs = raw ? normalizePreferences(JSON.parse(raw)) : createDefaultPreferences();
      applyPreferencesToDocument(this.prefs);
    } catch {
      this.prefs = createDefaultPreferences();
    }
  }

  #save(next: WorkspacePreferences): void {
    const normalized = normalizePreferences(next);
    this.prefs = normalized;
    applyPreferencesToDocument(normalized);
    if (typeof localStorage === "undefined") return;
    try {
      localStorage.setItem(PREFERENCES_STORAGE_KEY, JSON.stringify(normalized));
    } catch {
      // Ignore quota errors in restricted sandboxes.
    }
  }

  setDensity(density: UiDensity): void {
    this.#save({ ...this.prefs, density });
  }

  setReducedMotion(reducedMotion: boolean): void {
    this.#save({ ...this.prefs, reducedMotion });
  }

  toggleSidebar(): void {
    this.#save({ ...this.prefs, sidebarCollapsed: !this.prefs.sidebarCollapsed });
  }

  setSidebarCollapsed(sidebarCollapsed: boolean): void {
    this.#save({ ...this.prefs, sidebarCollapsed });
  }

  setDefaultProjectsView(defaultProjectsView: ProjectsDefaultView): void {
    this.#save({ ...this.prefs, defaultProjectsView });
  }

  setConfirmStopRunner(confirmStopRunner: boolean): void {
    this.#save({ ...this.prefs, confirmStopRunner });
  }

  setAutoRefreshMinutes(autoRefreshMinutes: AutoRefreshMinutes): void {
    this.#save({ ...this.prefs, autoRefreshMinutes });
  }

  toggleOverviewWidget(key: keyof OverviewWidgetsConfig): void {
    this.#save({
      ...this.prefs,
      overviewWidgets: {
        ...this.prefs.overviewWidgets,
        [key]: !this.prefs.overviewWidgets[key],
      },
    });
  }

  toggleNotification(key: keyof NotificationPrefs): void {
    this.#save({
      ...this.prefs,
      notifications: {
        ...this.prefs.notifications,
        [key]: !this.prefs.notifications[key],
      },
    });
  }

  isFavorite(id: string): boolean {
    return this.prefs.favorites.some((item) => item.id === id);
  }

  toggleFavorite(item: FavoriteItem): void {
    const exists = this.isFavorite(item.id);
    const favorites = exists
      ? this.prefs.favorites.filter((f) => f.id !== item.id)
      : [...this.prefs.favorites, item];
    this.#save({ ...this.prefs, favorites });
  }

  resetDefaults(): void {
    this.#save(createDefaultPreferences());
  }
}
