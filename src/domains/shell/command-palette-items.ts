import type { AdminPortalEntry } from "../admin-portal/admin-portal-types";
import type { BookingRecord } from "../calendar/generated-types";
import type { ConnectionProfile } from "../data-source/generated-types";
import type { DocPageSummary } from "../docs/generated-types";
import type { ActivePort } from "../health/health-types";
import type { InfrastructureTab } from "../infrastructure/infrastructure-types";
import type { ProjectEntry } from "../inventory/inventory-types";
import type { IssueRecord } from "../issues/generated-types";
import type { NetlifySiteSummary } from "../netlify/netlify-types";
import type { FavoriteItem } from "../settings/preferences-types";
import {
  DEFAULT_ENABLED_MODULES,
  type DetectedIde,
  type EnabledModulesDto,
  type SettingsCategoryId,
  type ThemeMode,
  type WorkspaceEntry,
} from "../settings/settings-types";
import type { AppIconName } from "./app-icons";
import { getVisibleSections, getVisibleSideApps } from "./navigation-catalog";
import type { ActiveSection, SideAppId } from "./navigation-types";
import { appendWorkspacePaletteItems } from "./palette-workspace-items";

export type PaletteGroupId =
  | "favorites"
  | "navigation"
  | "workspace"
  | "projects"
  | "sites"
  | "consoles"
  | "apps"
  | "actions"
  | "settings";

export interface PaletteItem {
  id: string;
  group: PaletteGroupId;
  groupLabel: string;
  kindTag: string;
  label: string;
  hint?: string;
  shortcut?: string;
  icon: AppIconName;
  isActive?: boolean;
  keywords: string;
  onSelect: () => void;
}

export interface BuildPaletteOptions {
  enabledModules?: EnabledModulesDto;
  workspaces?: readonly WorkspaceEntry[];
  activeWorkspaceId?: string | null;
  theme?: ThemeMode;
  connections?: readonly ConnectionProfile[];
  projects?: readonly ProjectEntry[];
  sites?: readonly NetlifySiteSummary[];
  adminPortals?: readonly AdminPortalEntry[];
  activePorts?: readonly ActivePort[];
  detectedIdes?: readonly DetectedIde[];
  favorites?: readonly FavoriteItem[];
  issues?: readonly IssueRecord[];
  docPages?: readonly DocPageSummary[];
  bookings?: readonly BookingRecord[];
  onSelectSection?: (section: ActiveSection) => void;
  onOpenDocPage?: (pageId: string) => void;
  onCreateDocPage?: () => void;
  onOpenConnectedProject?: (connectionId: string) => void;
  onNavigateInfraTab?: (tab: InfrastructureTab) => void;
  onNavigateSettingsCategory?: (category: SettingsCategoryId) => void;
  onToggleSideApp?: (app: SideAppId) => void;
  onSelectWorkspace?: (workspaceId: string) => void;
  onToggleTheme?: () => void;
  onToggleSidebar?: () => void;
  onRefresh?: () => void;
  onOpenOnboarding?: () => void;
  onOpenTribute?: () => void;
  onShellAction?: (id: "focus" | "capture") => void;
  onOpenProject?: (projectId: string) => void;
  onOpenSite?: (site: NetlifySiteSummary) => void;
  onOpenConsole?: (title: string, url: string, group: "admin" | "local") => void;
  onTriggerFavorite?: (fav: FavoriteItem) => void;
}

const GROUP_ORDER: readonly { id: PaletteGroupId; label: string }[] = [
  { id: "favorites", label: "Favoris" },
  { id: "navigation", label: "Pages & Espaces" },
  { id: "workspace", label: "Tâches, Docs & Agenda" },
  { id: "projects", label: "Projets & Bases" },
  { id: "sites", label: "Sites Netlify" },
  { id: "consoles", label: "Consoles & Ports" },
  { id: "apps", label: "Applications" },
  { id: "actions", label: "Actions & Workspaces" },
  { id: "settings", label: "Paramètres & Connexions" },
];

function appendNavigation(items: PaletteItem[], opts: BuildPaletteOptions): void {
  const modules = opts.enabledModules ?? DEFAULT_ENABLED_MODULES;
  const sections = getVisibleSections(modules);
  sections.forEach((sec, idx) => {
    items.push({
      id: `nav-${sec.id}`,
      group: "navigation",
      groupLabel: "Pages & Espaces",
      kindTag: "Page",
      label: sec.label,
      shortcut: `Ctrl+${idx + 1}`,
      icon: sec.icon,
      keywords: `${sec.label} ${sec.id} espace page`,
      onSelect: () => opts.onSelectSection?.(sec.id),
    });
  });

  if (modules.netlify) {
    items.push({
      id: "nav-sub-netlify",
      group: "navigation",
      groupLabel: "Pages & Espaces",
      kindTag: "Dev · Infra",
      label: "Sites Netlify",
      hint: "Dev / Infra",
      icon: "netlify",
      keywords: "netlify sites deploy production domaine",
      onSelect: () => opts.onNavigateInfraTab?.("netlify"),
    });
  }
  items.push({
    id: "nav-sub-health",
    group: "navigation",
    groupLabel: "Pages & Espaces",
    kindTag: "Dev · Infra",
    label: "Santé HTTP & Ports actifs",
    hint: "Dev / Infra",
    icon: "health",
    keywords: "sante health ports http latence tcp monitoring",
    onSelect: () => opts.onNavigateInfraTab?.("health"),
  });
}

function appendDomainEntities(items: PaletteItem[], opts: BuildPaletteOptions): void {
  const modules = opts.enabledModules ?? DEFAULT_ENABLED_MODULES;

  for (const conn of opts.connections ?? []) {
    items.push({
      id: `conn-${conn.id}`,
      group: "projects",
      groupLabel: "Projets & Bases",
      kindTag: "Source BD",
      label: conn.name,
      hint: conn.hostSummary,
      icon: "database",
      keywords: `${conn.name} ${conn.hostSummary} ${conn.kind} base`,
      onSelect: () => opts.onOpenConnectedProject?.(conn.id),
    });
  }

  for (const fav of opts.favorites ?? []) {
    items.push({
      id: `fav-${fav.id}`,
      group: "favorites",
      groupLabel: "Favoris",
      kindTag: "Favori",
      label: fav.label,
      hint: fav.target,
      icon: "star-filled",
      keywords: `${fav.label} ${fav.target} favori`,
      onSelect: () => opts.onTriggerFavorite?.(fav),
    });
  }

  for (const proj of opts.projects ?? []) {
    items.push({
      id: `proj-${proj.id}`,
      group: "projects",
      groupLabel: "Projets & Bases",
      kindTag: "Dépôt",
      label: proj.name,
      hint: `${proj.stacks[0] ?? "Local"} · ${proj.relativePath || proj.path}`,
      icon: "projects",
      keywords: `${proj.name} ${proj.relativePath} ${proj.stacks.join(" ")} git projet`,
      onSelect: () => opts.onOpenProject?.(proj.id),
    });
  }

  if (modules.netlify) {
    for (const site of opts.sites ?? []) {
      items.push({
        id: `site-${site.id}`,
        group: "sites",
        groupLabel: "Sites Netlify",
        kindTag: "Site",
        label: site.name,
        hint: (site.sslUrl ?? site.url).replace(/^https?:\/\//, ""),
        icon: "globe",
        keywords: `${site.name} ${site.url} netlify site deploy`,
        onSelect: () => opts.onOpenSite?.(site),
      });
    }
  }

  for (const port of (opts.activePorts ?? []).slice(0, 10)) {
    items.push({
      id: `port-${port.port}`,
      group: "consoles",
      groupLabel: "Consoles & Ports",
      kindTag: "Port local",
      label: `localhost:${port.port}`,
      hint: `${port.processName} (PID ${port.pid})`,
      icon: "terminal",
      keywords: `localhost ${port.port} ${port.processName} port console`,
      onSelect: () => opts.onOpenConsole?.(`${port.processName} :${port.port}`, `http://localhost:${port.port}`, "local"),
    });
  }
}

function appendAppsActionsAndSettings(items: PaletteItem[], opts: BuildPaletteOptions): void {
  const modules = opts.enabledModules ?? DEFAULT_ENABLED_MODULES;
  for (const app of getVisibleSideApps(modules)) {
    items.push({
      id: `app-${app.id}`,
      group: "apps",
      groupLabel: "Applications",
      kindTag: "Application",
      label: `Ouvrir ${app.label}`,
      icon: app.icon,
      keywords: `${app.label} ${app.id} application`,
      onSelect: () => opts.onToggleSideApp?.(app.id),
    });
  }

  for (const ide of (opts.detectedIdes ?? []).filter((d) => d.available)) {
    items.push({
      id: `ide-${ide.id}`,
      group: "apps",
      groupLabel: "Applications",
      kindTag: "IDE",
      label: ide.label,
      hint: "Applications",
      icon: "code",
      keywords: `${ide.label} ${ide.id} ide`,
      onSelect: () => opts.onSelectSection?.("applications"),
    });
  }

  for (const ws of opts.workspaces ?? []) {
    items.push({
      id: `ws-${ws.id}`,
      group: "actions",
      groupLabel: "Actions & Workspaces",
      kindTag: "Workspace",
      label: ws.name,
      hint: ws.rootPath,
      icon: "workspace",
      isActive: ws.id === opts.activeWorkspaceId,
      keywords: `${ws.name} ${ws.rootPath} workspace`,
      onSelect: () => opts.onSelectWorkspace?.(ws.id),
    });
  }

  const isDark = (opts.theme ?? "dark") === "dark";
  items.push(
    {
      id: "action-refresh",
      group: "actions",
      groupLabel: "Actions & Workspaces",
      kindTag: "Action",
      label: "Actualiser le Command Center",
      shortcut: "Ctrl+R",
      icon: "refresh",
      keywords: "actualiser refresh sync scanner",
      onSelect: () => opts.onRefresh?.(),
    },
    {
      id: "action-sidebar",
      group: "actions",
      groupLabel: "Actions & Workspaces",
      kindTag: "Action",
      label: "Basculer la barre latérale",
      shortcut: "Ctrl+B",
      icon: "sidebar-left",
      keywords: "sidebar barre laterale reduire",
      onSelect: () => opts.onToggleSidebar?.(),
    },
    {
      id: "action-theme",
      group: "actions",
      groupLabel: "Actions & Workspaces",
      kindTag: "Apparence",
      label: isDark ? "Passer en thème clair" : "Passer en thème sombre",
      icon: isDark ? "sun" : "moon",
      keywords: "theme light dark clair sombre apparence",
      onSelect: () => opts.onToggleTheme?.(),
    },
  );

  const settingsEntries: readonly { id: SettingsCategoryId; label: string; kw: string }[] = [
    { id: "connections", label: "Connexions BD & Découverte .env", kw: "connexions bd postgres supabase sqlite env" },
    { id: "general", label: "Paramètres · Général & Workspaces", kw: "general workspaces ide" },
    { id: "integrations", label: "Paramètres · Modules & Intégrations", kw: "modules integrations cles api" },
  ];
  for (const s of settingsEntries) {
    items.push({
      id: `settings-${s.id}`,
      group: "settings",
      groupLabel: "Paramètres & Connexions",
      kindTag: "Paramètre",
      label: s.label,
      icon: s.id === "connections" ? "database" : "settings",
      keywords: `parametres settings ${s.kw}`,
      onSelect: () => opts.onNavigateSettingsCategory?.(s.id),
    });
  }
}

export function buildCommandPaletteItems(options: BuildPaletteOptions): PaletteItem[] {
  const items: PaletteItem[] = [];
  appendDomainEntities(items, options);
  appendWorkspacePaletteItems(items, options);
  appendNavigation(items, options);
  appendAppsActionsAndSettings(items, options);
  return items;
}

export function filterPaletteItems(items: readonly PaletteItem[], query: string): PaletteItem[] {
  const normalized = query.trim().toLowerCase();
  if (!normalized) return [...items];
  const tokens = normalized.split(/\s+/).filter(Boolean);
  return items.filter((item) => {
    const haystack = `${item.label} ${item.hint ?? ""} ${item.kindTag} ${item.keywords}`.toLowerCase();
    return tokens.every((token) => haystack.includes(token));
  });
}

export function groupPaletteItems(
  items: readonly PaletteItem[],
): { group: PaletteGroupId; label: string; items: PaletteItem[] }[] {
  return GROUP_ORDER.map((meta) => ({
    group: meta.id,
    label: meta.label,
    items: items.filter((item) => item.group === meta.id),
  })).filter((section) => section.items.length > 0);
}
