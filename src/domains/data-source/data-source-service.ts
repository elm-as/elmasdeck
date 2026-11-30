import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  AccessMode,
  AuditLogEntry,
  CommandCenterSummary,
  ConnectionProfile,
  DiscoveredDatabase,
  HealthReport,
  PageResult,
  ProjectDashboardSpec,
  ProjectTabAnalytics,
  QuerySpec,
  SchemaInfo,
} from "./generated-types";

export const EMPTY_COMMAND_CENTER_SUMMARY: CommandCenterSummary = {
  connections: [],
  totalTables: 0,
  totalEstimatedRows: 0,
  healthyCount: 0,
  errorCount: 0,
  activitySeries: [],
  sourceBreakdown: [],
  alerts: [],
  recentAudit: [],
  generatedAt: "",
};

/**
 * Liste les connexions enregistrées dans `connections.toml` (sans secret).
 */
export async function listConnections(): Promise<ConnectionProfile[]> {
  if (!isTauri()) return [];
  return invoke<ConnectionProfile[]>("list_connections");
}

/**
 * Scanne les racines de workspaces configurées pour détecter les bases sans s'y connecter.
 */
export async function scanWorkspaceDatabases(roots: readonly string[]): Promise<DiscoveredDatabase[]> {
  if (!isTauri()) return [];
  return invoke<DiscoveredDatabase[]>("scan_workspace_databases", { roots: [...roots] });
}

/**
 * Ouvre le sélecteur de fichier natif pour importer un `.env*` de projet.
 */
export async function pickEnvFile(): Promise<string | null> {
  if (!isTauri()) return null;
  return invoke<string | null>("pick_env_file");
}

/**
 * Analyse un fichier `.env` côté Rust et retourne uniquement les métadonnées sans secret.
 */
export async function importEnvFile(
  path: string,
  projectName?: string,
): Promise<DiscoveredDatabase[]> {
  if (!isTauri()) return [];
  return invoke<DiscoveredDatabase[]>("import_env_file", {
    path,
    projectName: projectName ?? null,
  });
}

/**
 * Teste la connectivité d'un candidat découvert avant sa validation.
 */
export async function testConnectionCandidate(candidateId: string): Promise<HealthReport> {
  if (!isTauri()) {
    throw new Error("Test de connexion disponible uniquement dans l'application desktop.");
  }
  return invoke<HealthReport>("test_connection_candidate", { candidateId });
}

/**
 * Valide un candidat, stocke son secret dans le keychain OS et enregistre le profil.
 */
export async function connectDataSource(input: {
  candidateId: string;
  displayName?: string;
  accessMode: AccessMode;
}): Promise<ConnectionProfile> {
  if (!isTauri()) {
    throw new Error("Connexion aux bases disponible uniquement dans l'application desktop.");
  }
  return invoke<ConnectionProfile>("connect_data_source", {
    candidateId: input.candidateId,
    displayName: input.displayName ?? null,
    accessMode: input.accessMode,
  });
}

/**
 * Supprime une connexion et efface son secret du keychain OS.
 */
export async function removeDataSource(connectionId: string): Promise<void> {
  if (!isTauri()) return;
  await invoke<void>("remove_data_source", { connectionId });
}

/**
 * Agrège les métriques réelles de toutes les sources connectées (cache TTL 60 s côté Rust).
 */
export async function fetchCommandCenterSummary(): Promise<CommandCenterSummary> {
  if (!isTauri()) return EMPTY_COMMAND_CENTER_SUMMARY;
  return invoke<CommandCenterSummary>("fetch_command_center_summary");
}

/**
 * Introspecte les tables, colonnes, clés et niveaux de confidentialité d'une source.
 */
export async function introspectDataSource(
  connectionId: string,
  forceRefresh = false,
): Promise<SchemaInfo> {
  if (!isTauri()) {
    throw new Error("Introspection disponible uniquement dans l'application desktop.");
  }
  return invoke<SchemaInfo>("introspect_data_source", { connectionId, forceRefresh });
}

/**
 * Construit ou récupère (cache Rust 60 s) le dashboard auto-généré ou profilé d'un projet.
 */
export async function fetchProjectDashboard(
  connectionId: string,
  rangeDays = 30,
  forceRefresh = false,
): Promise<ProjectDashboardSpec> {
  if (!isTauri()) {
    throw new Error("Dashboard projet disponible uniquement dans l'application desktop.");
  }
  return invoke<ProjectDashboardSpec>("fetch_project_dashboard", {
    connectionId,
    rangeDays,
    forceRefresh,
  });
}

/**
 * Charge les KPIs et répartitions spécialisés d'un sous-onglet métier d'un projet.
 */
export async function fetchProjectTabSummary(
  connectionId: string,
  tabId: string,
  forceRefresh = false,
): Promise<ProjectTabAnalytics> {
  if (!isTauri()) {
    throw new Error("Vue métier disponible uniquement dans l'application desktop.");
  }
  return invoke<ProjectTabAnalytics>("fetch_project_tab_summary", {
    connectionId,
    tabId,
    forceRefresh,
  });
}

/**
 * Exécute une requête structurée paginée côté serveur (aucun SQL libre).
 */
export async function queryDataSource(
  connectionId: string,
  spec: QuerySpec,
): Promise<PageResult> {
  if (!isTauri()) {
    throw new Error("Exploration disponible uniquement dans l'application desktop.");
  }
  return invoke<PageResult>("query_data_source", { connectionId, spec });
}

/**
 * Révèle une cellule masquée et consigne obligatoirement la lecture dans `audit.sqlite`.
 */
export async function revealSensitiveCell(input: {
  connectionId: string;
  table: string;
  pkColumn: string;
  pkValue: string;
  column: string;
}): Promise<string> {
  if (!isTauri()) {
    throw new Error("Révélation auditée disponible uniquement dans l'application desktop.");
  }
  return invoke<string>("reveal_sensitive_cell", input);
}

/**
 * Liste les entrées récentes du journal d'audit local SQLite.
 */
export async function listAuditLogs(
  limit = 150,
  projectId?: string,
): Promise<AuditLogEntry[]> {
  if (!isTauri()) return [];
  return invoke<AuditLogEntry[]>("list_audit_logs", {
    limit,
    projectId: projectId ?? null,
  });
}
