import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
import type { SettingsCategoryId } from "../settings/settings-types";

export type ActiveSection =
  | "command-center"
  | "issues"
  | "docs"
  | "calendar"
  | "project"
  | "explorer"
  | "audit"
  | "dev"
  | "applications"
  | "settings";

export type DevTabId = "infrastructure" | "consoles" | "projects";

export type SideAppId = "spotify" | "discord";

export type SectionCounts = Partial<Record<ActiveSection, number>>;

export interface DeepRouteTarget {
  section: ActiveSection;
  devTab?: DevTabId;
  infraTab?: InfrastructureTab;
  settingsCategory?: SettingsCategoryId;
}
