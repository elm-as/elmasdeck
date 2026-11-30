import { DEFAULT_ENABLED_MODULES, type EnabledModulesDto } from "../settings/settings-types";
import type { AppIconName } from "./app-icons";
import type { ActiveSection, SideAppId } from "./navigation-types";

export interface NavSectionSpec {
  id: ActiveSection;
  label: string;
  shortLabel: string;
  icon: AppIconName;
  pinnedBottom?: boolean;
}

export interface SideAppSpec {
  id: SideAppId;
  label: string;
  icon: AppIconName;
  dotColor: string;
}

export const ALL_NAV_SECTIONS: readonly NavSectionSpec[] = [
  { id: "command-center", label: "Command Center", shortLabel: "Hub", icon: "overview" },
  { id: "issues", label: "Tâches", shortLabel: "Tâches", icon: "check-circle" },
  { id: "docs", label: "Docs", shortLabel: "Docs", icon: "file-text" },
  { id: "calendar", label: "Agenda", shortLabel: "Agenda", icon: "calendar" },
  { id: "explorer", label: "Explorateur", shortLabel: "Explorateur", icon: "database" },
  { id: "audit", label: "Audit", shortLabel: "Audit", icon: "history" },
  { id: "dev", label: "Dev", shortLabel: "Dev", icon: "code" },
  { id: "applications", label: "Applications", shortLabel: "Apps", icon: "applications" },
  { id: "settings", label: "Paramètres", shortLabel: "Paramètres", icon: "settings", pinnedBottom: true },
];

export const ALL_SIDE_APPS: readonly SideAppSpec[] = [
  { id: "spotify", label: "Spotify", icon: "spotify", dotColor: "#34D399" },
  { id: "discord", label: "Discord", icon: "discord", dotColor: "#6C7CFF" },
];

/**
 * Retourne les espaces de navigation principaux dans l'ordre des raccourcis (`Ctrl+1..6`).
 */
export function getVisibleSections(
  _enabledModules: EnabledModulesDto = DEFAULT_ENABLED_MODULES,
): readonly NavSectionSpec[] {
  return ALL_NAV_SECTIONS;
}

/**
 * Retourne les sections principales hors Paramètres épinglés en bas.
 */
export function getPrimaryWorkspaceSections(
  enabledModules: EnabledModulesDto = DEFAULT_ENABLED_MODULES,
): readonly NavSectionSpec[] {
  return getVisibleSections(enabledModules).filter((item) => !item.pinnedBottom);
}

/**
 * Retourne les applications intégrées actives (affichées uniquement dans Applications).
 */
export function getVisibleSideApps(
  enabledModules: EnabledModulesDto = DEFAULT_ENABLED_MODULES,
): readonly SideAppSpec[] {
  return ALL_SIDE_APPS.filter((app) => {
    if (app.id === "spotify") return enabledModules.spotify;
    if (app.id === "discord") return enabledModules.discord;
    return true;
  });
}
