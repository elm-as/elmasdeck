import { invoke, isTauri } from "@tauri-apps/api/core";
import type { IdeTarget } from "../runner/runner-types";
import {
  DEFAULT_ENABLED_MODULES,
  type AppSettingsDto,
  type DetectedIde,
  type EnabledModulesDto,
  type ThemeMode,
  type WorkspaceDraft,
  type WorkspaceEntry,
} from "./settings-types";

export const SETTINGS_STORAGE_KEY = "elmasdeck.settings.v1";

const FALLBACK_IDES: readonly DetectedIde[] = [
  { id: "agy", label: "Antigravity", path: "", available: false },
  { id: "code", label: "VS Code", path: "", available: false },
  { id: "cursor", label: "Cursor", path: "", available: false },
];

/**
 * Creates a clean default settings payload with all modules enabled and no workspaces.
 */
export function createDefaultSettings(): AppSettingsDto {
  return {
    workspaces: [],
    activeWorkspaceId: null,
    theme: "dark",
    enabledModules: { ...DEFAULT_ENABLED_MODULES },
    onboardingCompleted: false,
  };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readString(value: unknown): string {
  return typeof value === "string" ? value.trim() : "";
}

function readModuleFlag(raw: Record<string, unknown>, key: keyof EnabledModulesDto): boolean {
  const value = raw[key];
  return typeof value === "boolean" ? value : DEFAULT_ENABLED_MODULES[key];
}

/**
 * Normalizes an arbitrary IDE value to a supported IdeTarget, defaulting to `"agy"`.
 */
export function normalizeIdeTarget(raw?: unknown): IdeTarget {
  const normalized = readString(raw).toLowerCase();
  if (normalized === "code") return "code";
  if (normalized === "cursor") return "cursor";
  return "agy";
}

/**
 * Normalizes a theme value to `"dark"` or `"light"`, defaulting to `"dark"`.
 */
export function normalizeThemeMode(raw?: unknown): ThemeMode {
  return readString(raw).toLowerCase() === "light" ? "light" : "dark";
}

/**
 * Derives a short display name from a filesystem path when no explicit name is given.
 */
export function extractWorkspaceName(rootPath: string): string {
  const trimmed = readString(rootPath).replace(/[\\/]+$/, "");
  if (!trimmed) return "Workspace";
  const parts = trimmed.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? trimmed;
}

function normalizeEnabledModules(raw?: unknown): EnabledModulesDto {
  if (!isRecord(raw)) return { ...DEFAULT_ENABLED_MODULES };
  return {
    netlify: readModuleFlag(raw, "netlify"),
    cloud: readModuleFlag(raw, "cloud"),
    spotify: readModuleFlag(raw, "spotify"),
    discord: readModuleFlag(raw, "discord"),
  };
}

function normalizeWorkspaceEntry(raw: unknown): WorkspaceEntry | null {
  if (!isRecord(raw)) return null;
  const rootPath = readString(raw.rootPath);
  if (!rootPath) return null;
  const name = readString(raw.name) || extractWorkspaceName(rootPath);
  const id = readString(raw.id) || createWorkspaceId(name);
  return {
    id,
    name,
    rootPath,
    defaultIde: normalizeIdeTarget(raw.defaultIde),
  };
}

function createWorkspaceId(name: string): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return crypto.randomUUID();
  }
  const slug = name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
  return `${slug || "workspace"}-${Date.now().toString(36)}`;
}

/**
 * Returns a sanitized, immutable AppSettingsDto with valid workspace references and defaults.
 */
export function normalizeAppSettings(raw?: unknown): AppSettingsDto {
  if (!isRecord(raw)) return createDefaultSettings();
  const workspaces = Array.isArray(raw.workspaces)
    ? raw.workspaces
        .map((entry) => normalizeWorkspaceEntry(entry))
        .filter((entry): entry is WorkspaceEntry => entry !== null)
    : [];
  const requestedId = readString(raw.activeWorkspaceId);
  const activeExists = workspaces.some((ws) => ws.id === requestedId);
  const activeWorkspaceId = activeExists ? requestedId : (workspaces[0]?.id ?? null);

  return {
    workspaces,
    activeWorkspaceId,
    theme: normalizeThemeMode(raw.theme),
    enabledModules: normalizeEnabledModules(raw.enabledModules),
    onboardingCompleted: typeof raw.onboardingCompleted === "boolean" ? raw.onboardingCompleted : false,
  };
}

/**
 * Resolves the active workspace from settings, falling back to the first entry or null.
 */
export function resolveActiveWorkspace(settings: AppSettingsDto): WorkspaceEntry | null {
  if (settings.workspaces.length === 0) return null;
  const match = settings.workspaces.find((ws) => ws.id === settings.activeWorkspaceId);
  return match ?? settings.workspaces[0] ?? null;
}

/**
 * Creates a new immutable WorkspaceEntry from a validated draft.
 */
export function createWorkspaceEntry(draft: WorkspaceDraft): WorkspaceEntry {
  const rootPath = draft.rootPath.trim();
  const name = draft.name.trim() || extractWorkspaceName(rootPath);
  return {
    id: createWorkspaceId(name),
    name,
    rootPath,
    defaultIde: normalizeIdeTarget(draft.defaultIde),
  };
}

/**
 * Returns a new workspace list with the entry inserted or updated by id.
 */
export function upsertWorkspace(
  workspaces: readonly WorkspaceEntry[],
  entry: WorkspaceEntry,
): WorkspaceEntry[] {
  const index = workspaces.findIndex((item) => item.id === entry.id);
  if (index === -1) return [...workspaces, { ...entry }];
  return workspaces.map((item, idx) => (idx === index ? { ...entry } : item));
}

/**
 * Returns a new workspace list excluding the entry matching id.
 */
export function removeWorkspaceById(
  workspaces: readonly WorkspaceEntry[],
  id: string,
): WorkspaceEntry[] {
  return workspaces.filter((item) => item.id !== id);
}

/**
 * Applies the selected theme (`dark` or `light`) onto the document root element.
 */
export function applyThemeToDocument(theme: ThemeMode): void {
  if (typeof document === "undefined") return;
  document.documentElement.dataset.theme = normalizeThemeMode(theme);
}

function readBrowserStorage(): AppSettingsDto {
  if (typeof localStorage === "undefined") return createDefaultSettings();
  const raw = localStorage.getItem(SETTINGS_STORAGE_KEY);
  if (!raw) return createDefaultSettings();
  try {
    const parsed = JSON.parse(raw) as Partial<AppSettingsDto>;
    return normalizeAppSettings(parsed);
  } catch {
    return createDefaultSettings();
  }
}

function writeBrowserStorage(settings: AppSettingsDto): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // Storage quota errors should not block Tauri IPC persistence.
  }
}

/**
 * Loads application settings from Tauri backend IPC or localStorage in browser mode.
 */
export async function loadAppSettings(): Promise<AppSettingsDto> {
  if (!isTauri()) return readBrowserStorage();
  const dto = await invoke<AppSettingsDto>("load_app_settings");
  const normalized = normalizeAppSettings(dto);
  writeBrowserStorage(normalized);
  return normalized;
}

/**
 * Normalizes and persists application settings to localStorage and Tauri backend IPC.
 */
export async function saveAppSettings(settings: AppSettingsDto): Promise<AppSettingsDto> {
  const normalized = normalizeAppSettings(settings);
  writeBrowserStorage(normalized);
  if (isTauri()) {
    await invoke("save_app_settings", { settings: normalized });
  }
  return normalized;
}

/**
 * Probes locally installed IDEs via Tauri backend, or returns standard IDE stubs in browser mode.
 */
export async function detectInstalledIdes(): Promise<DetectedIde[]> {
  if (!isTauri()) return FALLBACK_IDES.map((ide) => ({ ...ide }));
  const detected = await invoke<DetectedIde[]>("detect_installed_ides");
  if (!Array.isArray(detected) || detected.length === 0) {
    return FALLBACK_IDES.map((ide) => ({ ...ide }));
  }
  return detected;
}

/**
 * Opens the native Windows folder selection dialog in Tauri mode; returns null in browser mode.
 */
export async function pickWorkspaceFolder(): Promise<string | null> {
  if (!isTauri()) return null;
  return invoke<string | null>("pick_workspace_folder");
}
