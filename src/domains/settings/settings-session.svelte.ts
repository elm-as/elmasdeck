import type { IdeTarget } from "../runner/runner-types";
import {
  applyThemeToDocument,
  createDefaultSettings,
  createWorkspaceEntry,
  detectInstalledIdes,
  extractWorkspaceName,
  loadAppSettings,
  normalizeAppSettings,
  normalizeIdeTarget,
  pickWorkspaceFolder,
  removeWorkspaceById,
  resolveActiveWorkspace,
  saveAppSettings,
  upsertWorkspace,
} from "./settings-service";
import type {
  AppSettingsDto,
  DetectedIde,
  EnabledModulesDto,
  ThemeMode,
  ToggleableModuleId,
  WorkspaceDraft,
  WorkspaceEntry,
} from "./settings-types";

function toErrorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

/**
 * Reactive owner of multi-workspace configuration, theme, module flags, and overlay state.
 */
export class SettingsSession {
  settings = $state<AppSettingsDto>(createDefaultSettings());
  detectedIdes = $state<DetectedIde[]>([]);
  isInitialized = $state(false);
  isLoading = $state(false);
  isSaving = $state(false);
  isPickingFolder = $state(false);
  error = $state<string | null>(null);

  isSettingsOpen = $state(false);
  isCommandPaletteOpen = $state(false);

  workspaces = $derived(this.settings.workspaces);
  activeWorkspace = $derived(resolveActiveWorkspace(this.settings));
  activeRootPath = $derived(this.activeWorkspace?.rootPath ?? "");
  activeIde = $derived<IdeTarget>(this.activeWorkspace?.defaultIde ?? "agy");
  theme = $derived<ThemeMode>(this.settings.theme);
  enabledModules = $derived<EnabledModulesDto>(this.settings.enabledModules);
  onboardingCompleted = $derived(this.settings.onboardingCompleted);
  needsOnboarding = $derived(
    this.isInitialized &&
      (!this.settings.onboardingCompleted || this.settings.workspaces.length === 0),
  );
  hasActiveOverlay = $derived(
    this.isSettingsOpen || this.isCommandPaletteOpen || this.needsOnboarding,
  );

  #reportError?: (message: string) => void;

  constructor(reportError?: (message: string) => void) {
    this.#reportError = reportError;
  }

  clearError(): void {
    this.error = null;
  }

  async initialize(): Promise<void> {
    this.isLoading = true;
    this.error = null;
    try {
      const [loaded, ides] = await Promise.all([loadAppSettings(), detectInstalledIdes()]);
      this.settings = loaded;
      this.detectedIdes = ides;
      applyThemeToDocument(loaded.theme);
      this.isInitialized = true;
    } catch (err) {
      this.#handleFailure(err);
      this.isInitialized = true;
    } finally {
      this.isLoading = false;
    }
  }

  async refreshDetectedIdes(): Promise<void> {
    try {
      this.detectedIdes = await detectInstalledIdes();
    } catch (err) {
      this.#handleFailure(err);
    }
  }

  async pickFolder(): Promise<string | null> {
    if (this.isPickingFolder) return null;
    this.isPickingFolder = true;
    this.error = null;
    try {
      return await pickWorkspaceFolder();
    } catch (err) {
      this.#handleFailure(err);
      return null;
    } finally {
      this.isPickingFolder = false;
    }
  }

  async setTheme(next: ThemeMode): Promise<void> {
    applyThemeToDocument(next);
    await this.#persist({ ...this.settings, theme: next });
  }

  async toggleTheme(): Promise<void> {
    const next: ThemeMode = this.theme === "dark" ? "light" : "dark";
    await this.setTheme(next);
  }

  isModuleEnabled(moduleId: ToggleableModuleId): boolean {
    return this.settings.enabledModules[moduleId];
  }

  async setModuleEnabled(moduleId: ToggleableModuleId, enabled: boolean): Promise<void> {
    const nextModules: EnabledModulesDto = {
      ...this.settings.enabledModules,
      [moduleId]: enabled,
    };
    await this.#persist({ ...this.settings, enabledModules: nextModules });
  }

  async toggleModule(moduleId: ToggleableModuleId): Promise<void> {
    await this.setModuleEnabled(moduleId, !this.isModuleEnabled(moduleId));
  }

  async addWorkspace(draft: WorkspaceDraft): Promise<WorkspaceEntry | null> {
    const trimmedPath = draft.rootPath.trim();
    if (!trimmedPath) {
      this.#handleFailure("Le chemin du dossier workspace est requis.");
      return null;
    }
    const entry = this.#resolveWorkspaceEntry(draft, trimmedPath);
    const nextWorkspaces = upsertWorkspace(this.settings.workspaces, entry);
    const saved = await this.#persist({
      ...this.settings,
      workspaces: nextWorkspaces,
      activeWorkspaceId: entry.id,
    });
    return saved ? entry : null;
  }

  async updateWorkspace(id: string, patch: Partial<WorkspaceDraft>): Promise<void> {
    const existing = this.settings.workspaces.find((ws) => ws.id === id);
    if (!existing) return;
    const nextRoot = patch.rootPath !== undefined ? patch.rootPath.trim() : existing.rootPath;
    if (!nextRoot) {
      this.#handleFailure("Le chemin du workspace ne peut pas être vide.");
      return;
    }
    const nextName =
      patch.name !== undefined
        ? patch.name.trim() || extractWorkspaceName(nextRoot)
        : existing.name;
    const updated: WorkspaceEntry = {
      id: existing.id,
      name: nextName,
      rootPath: nextRoot,
      defaultIde:
        patch.defaultIde !== undefined
          ? normalizeIdeTarget(patch.defaultIde)
          : existing.defaultIde,
    };
    const nextWorkspaces = upsertWorkspace(this.settings.workspaces, updated);
    await this.#persist({ ...this.settings, workspaces: nextWorkspaces });
  }

  async removeWorkspace(id: string): Promise<void> {
    const nextWorkspaces = removeWorkspaceById(this.settings.workspaces, id);
    const nextActiveId =
      this.settings.activeWorkspaceId === id
        ? (nextWorkspaces[0]?.id ?? null)
        : this.settings.activeWorkspaceId;
    if (nextWorkspaces.length === 0) {
      this.isSettingsOpen = false;
      this.isCommandPaletteOpen = false;
    }
    await this.#persist({
      ...this.settings,
      workspaces: nextWorkspaces,
      activeWorkspaceId: nextActiveId,
    });
  }

  async setActiveWorkspace(id: string): Promise<void> {
    const exists = this.settings.workspaces.some((ws) => ws.id === id);
    if (!exists) return;
    await this.#persist({ ...this.settings, activeWorkspaceId: id });
  }

  async completeOnboarding(draft: WorkspaceDraft, theme?: ThemeMode): Promise<boolean> {
    const trimmedPath = draft.rootPath.trim();
    if (!trimmedPath) {
      this.#handleFailure("Sélectionnez ou saisissez un dossier workspace.");
      return false;
    }
    const entry = this.#resolveWorkspaceEntry(draft, trimmedPath);
    const nextTheme = theme ?? this.settings.theme;
    applyThemeToDocument(nextTheme);
    const nextWorkspaces = upsertWorkspace(this.settings.workspaces, entry);
    return this.#persist({
      ...this.settings,
      workspaces: nextWorkspaces,
      activeWorkspaceId: entry.id,
      theme: nextTheme,
      onboardingCompleted: true,
    });
  }

  openSettings(): void {
    if (this.needsOnboarding) {
      this.isSettingsOpen = false;
      this.isCommandPaletteOpen = false;
      return;
    }
    this.isCommandPaletteOpen = false;
    this.isSettingsOpen = true;
  }

  closeSettings(): void {
    this.isSettingsOpen = false;
  }

  toggleSettings(): void {
    if (this.needsOnboarding) {
      this.isSettingsOpen = false;
      return;
    }
    if (this.isSettingsOpen) {
      this.closeSettings();
      return;
    }
    this.openSettings();
  }

  openCommandPalette(): void {
    if (this.needsOnboarding) {
      this.isCommandPaletteOpen = false;
      return;
    }
    this.isSettingsOpen = false;
    this.isCommandPaletteOpen = true;
  }

  closeCommandPalette(): void {
    this.isCommandPaletteOpen = false;
  }

  toggleCommandPalette(): void {
    if (this.needsOnboarding) {
      this.isCommandPaletteOpen = false;
      return;
    }
    if (this.isCommandPaletteOpen) {
      this.closeCommandPalette();
      return;
    }
    this.openCommandPalette();
  }

  #resolveWorkspaceEntry(draft: WorkspaceDraft, trimmedPath: string): WorkspaceEntry {
    const normalizedPath = trimmedPath.toLowerCase();
    const existing = this.settings.workspaces.find(
      (ws) => ws.rootPath.trim().toLowerCase() === normalizedPath,
    );
    if (!existing) {
      return createWorkspaceEntry({ ...draft, rootPath: trimmedPath });
    }
    return {
      ...existing,
      name: draft.name.trim() || existing.name,
      rootPath: trimmedPath,
      defaultIde: normalizeIdeTarget(draft.defaultIde),
    };
  }

  async #persist(candidate: AppSettingsDto): Promise<boolean> {
    this.isSaving = true;
    this.error = null;
    const normalized = normalizeAppSettings(candidate);
    this.settings = normalized;
    try {
      this.settings = await saveAppSettings(normalized);
      return true;
    } catch (err) {
      this.#handleFailure(err);
      return false;
    } finally {
      this.isSaving = false;
    }
  }

  #handleFailure(err: unknown): void {
    const message = toErrorMessage(err);
    this.error = message;
    this.#reportError?.(message);
  }
}
