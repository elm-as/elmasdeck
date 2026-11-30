export type ConsoleGroupId = "admin" | "cloud" | "local" | "custom";

export interface ConsoleTab {
  id: string;
  viewId: string;
  title: string;
  url: string;
  group: ConsoleGroupId;
  history: string[];
  historyIndex: number;
}

export interface ConsoleHistoryEntry {
  url: string;
  title: string;
  group: ConsoleGroupId;
  visitedAt: string;
}

export interface ConsoleCandidate {
  id: string;
  title: string;
  subtitle: string;
  url: string;
  group: ConsoleGroupId;
  reachable: boolean | null;
  statusCode: number | null;
  latencyMs: number | null;
  localPath: string | null;
}

export const CONSOLES_STORAGE_KEY = "elmasdeck.consoles.v1";

export const CONSOLE_GROUP_META: Record<ConsoleGroupId, { label: string; badgeTone: "accent" | "info" | "ok" | "neutral" }> = {
  admin: { label: "Admin", badgeTone: "info" },
  cloud: { label: "Cloud", badgeTone: "neutral" },
  local: { label: "Localhost", badgeTone: "ok" },
  custom: { label: "Web", badgeTone: "neutral" },
};
