import {
  connectDataSource,
  EMPTY_COMMAND_CENTER_SUMMARY,
  fetchCommandCenterSummary,
  fetchProjectDashboard,
  fetchProjectTabSummary,
  importEnvFile,
  introspectDataSource,
  listAuditLogs,
  listConnections,
  pickEnvFile,
  queryDataSource,
  removeDataSource,
  revealSensitiveCell,
  scanWorkspaceDatabases,
  testConnectionCandidate,
} from "./data-source-service";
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

/**
 * État réactif Svelte 5 des sources de données réelles, de la découverte et de l'audit.
 */
export class DataSourceSession {
  connections = $state<ConnectionProfile[]>([]);
  discovered = $state<DiscoveredDatabase[]>([]);
  summary = $state<CommandCenterSummary>(EMPTY_COMMAND_CENTER_SUMMARY);
  schemasByConnection = $state<Record<string, SchemaInfo>>({});
  dashboardsByKey = $state<Record<string, ProjectDashboardSpec>>({});
  tabAnalyticsByKey = $state<Record<string, ProjectTabAnalytics>>({});
  auditLogs = $state<AuditLogEntry[]>([]);
  testReports = $state<Record<string, HealthReport>>({});

  isLoadingSummary = $state(false);
  isScanning = $state(false);
  isLoadingAudit = $state(false);
  busyCandidateId = $state<string | null>(null);
  error = $state<string | null>(null);

  async refreshAll(): Promise<void> {
    this.isLoadingSummary = true;
    this.error = null;
    try {
      const [conns, sum, logs] = await Promise.all([
        listConnections(),
        fetchCommandCenterSummary(),
        listAuditLogs(150),
      ]);
      this.connections = sum.connections.length > 0 ? sum.connections : conns;
      this.summary = sum;
      this.auditLogs = logs;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.isLoadingSummary = false;
    }
  }

  async scanWorkspaces(roots: readonly string[]): Promise<DiscoveredDatabase[]> {
    this.isScanning = true;
    this.error = null;
    try {
      const found = await scanWorkspaceDatabases(roots);
      this.discovered = found;
      return found;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return [];
    } finally {
      this.isScanning = false;
    }
  }

  async importEnvFromPicker(): Promise<DiscoveredDatabase[]> {
    this.error = null;
    try {
      const picked = await pickEnvFile();
      if (!picked) return [];
      const found = await importEnvFile(picked);
      const existingIds = new Set(found.map((f) => f.candidateId));
      this.discovered = [
        ...found,
        ...this.discovered.filter((d) => !existingIds.has(d.candidateId)),
      ];
      return found;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return [];
    }
  }

  async testCandidate(candidateId: string): Promise<HealthReport | null> {
    this.busyCandidateId = candidateId;
    this.error = null;
    try {
      const report = await testConnectionCandidate(candidateId);
      this.testReports = { ...this.testReports, [candidateId]: report };
      return report;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.busyCandidateId = null;
    }
  }

  async connectCandidate(input: {
    candidateId: string;
    displayName?: string;
    accessMode: AccessMode;
  }): Promise<ConnectionProfile | null> {
    this.busyCandidateId = input.candidateId;
    this.error = null;
    try {
      const profile = await connectDataSource(input);
      this.discovered = this.discovered.map((d) =>
        d.candidateId === input.candidateId ? { ...d, alreadyConnected: true } : d,
      );
      await this.refreshAll();
      return profile;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.busyCandidateId = null;
    }
  }

  async removeConnection(connectionId: string): Promise<boolean> {
    this.busyCandidateId = connectionId;
    this.error = null;
    try {
      await removeDataSource(connectionId);
      const nextSchemas = { ...this.schemasByConnection };
      delete nextSchemas[connectionId];
      this.schemasByConnection = nextSchemas;
      const nextDashes: Record<string, ProjectDashboardSpec> = {};
      for (const [k, v] of Object.entries(this.dashboardsByKey)) {
        if (!k.startsWith(`${connectionId}:`)) nextDashes[k] = v;
      }
      this.dashboardsByKey = nextDashes;
      const nextTabs: Record<string, ProjectTabAnalytics> = {};
      for (const [k, v] of Object.entries(this.tabAnalyticsByKey)) {
        if (!k.startsWith(`${connectionId}:`)) nextTabs[k] = v;
      }
      this.tabAnalyticsByKey = nextTabs;
      await this.refreshAll();
      return true;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      this.busyCandidateId = null;
    }
  }

  async loadProjectDashboard(
    connectionId: string,
    rangeDays = 30,
    forceRefresh = false,
  ): Promise<ProjectDashboardSpec | null> {
    const key = `${connectionId}:${rangeDays}`;
    if (!forceRefresh && this.dashboardsByKey[key]) {
      return this.dashboardsByKey[key];
    }
    try {
      const dash = await fetchProjectDashboard(connectionId, rangeDays, forceRefresh);
      this.dashboardsByKey = { ...this.dashboardsByKey, [key]: dash };
      return dash;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    }
  }

  async loadProjectTabSummary(
    connectionId: string,
    tabId: string,
    forceRefresh = false,
  ): Promise<ProjectTabAnalytics | null> {
    const key = `${connectionId}:${tabId}`;
    if (!forceRefresh && this.tabAnalyticsByKey[key]) {
      return this.tabAnalyticsByKey[key];
    }
    try {
      const data = await fetchProjectTabSummary(connectionId, tabId, forceRefresh);
      this.tabAnalyticsByKey = { ...this.tabAnalyticsByKey, [key]: data };
      return data;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    }
  }

  async loadSchema(connectionId: string, forceRefresh = false): Promise<SchemaInfo | null> {
    if (!forceRefresh && this.schemasByConnection[connectionId]) {
      return this.schemasByConnection[connectionId];
    }
    try {
      const schema = await introspectDataSource(connectionId, forceRefresh);
      this.schemasByConnection = { ...this.schemasByConnection, [connectionId]: schema };
      return schema;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    }
  }

  async queryTable(connectionId: string, spec: QuerySpec): Promise<PageResult> {
    return queryDataSource(connectionId, spec);
  }

  async revealCell(input: {
    connectionId: string;
    table: string;
    pkColumn: string;
    pkValue: string;
    column: string;
  }): Promise<string> {
    const val = await revealSensitiveCell(input);
    this.auditLogs = await listAuditLogs(150);
    return val;
  }

  async refreshAuditLogs(): Promise<void> {
    this.isLoadingAudit = true;
    try {
      this.auditLogs = await listAuditLogs(150);
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.isLoadingAudit = false;
    }
  }
}
