import type { AppIconName } from "../shell/app-icons";
import type { IdeTarget } from "../runner/runner-types";

export type ThemeMode = "dark" | "light";

export type ToggleableModuleId = "netlify" | "cloud" | "spotify" | "discord";

export type SettingsCategoryId =
  | "connections"
  | "general"
  | "appearance"
  | "navigation"
  | "integrations"
  | "shortcuts"
  | "storage"
  | "notifications"
  | "preferences"
  | "about";

export interface EnabledModulesDto {
  netlify: boolean;
  cloud: boolean;
  spotify: boolean;
  discord: boolean;
}

export type EnabledModules = EnabledModulesDto;

export interface WorkspaceEntry {
  id: string;
  name: string;
  rootPath: string;
  defaultIde: IdeTarget;
}

export interface WorkspaceDraft {
  name: string;
  rootPath: string;
  defaultIde: IdeTarget;
}

export interface DetectedIde {
  id: IdeTarget | string;
  label: string;
  path: string;
  available: boolean;
}

export interface AppSettingsDto {
  workspaces: WorkspaceEntry[];
  activeWorkspaceId: string | null;
  theme: ThemeMode;
  enabledModules: EnabledModulesDto;
  onboardingCompleted: boolean;
}

export type AppSettings = AppSettingsDto;

export interface ToggleableModuleMeta {
  id: ToggleableModuleId;
  label: string;
  description: string;
  icon: AppIconName;
}

export const DEFAULT_ENABLED_MODULES: EnabledModulesDto = {
  netlify: true,
  cloud: true,
  spotify: true,
  discord: true,
};

export const TOGGLEABLE_MODULES_META: readonly ToggleableModuleMeta[] = [
  {
    id: "netlify",
    label: "Sites Netlify",
    description: "Synchronisation des sites, inspecteur de déploiements et sondes /admin associées.",
    icon: "netlify",
  },
  {
    id: "cloud",
    label: "Serveurs Cloud",
    description: "Supervision Render, Railway, Supabase, Vercel et consoles intégrées.",
    icon: "cloud",
  },
  {
    id: "spotify",
    label: "Spotify & Audio SMTC",
    description: "Lecteur Spotify OAuth PKCE, spectre audio et contrôle média Windows.",
    icon: "spotify",
  },
  {
    id: "discord",
    label: "Discord",
    description: "Session Discord persistante intégrée dans le workspace.",
    icon: "discord",
  },
];
