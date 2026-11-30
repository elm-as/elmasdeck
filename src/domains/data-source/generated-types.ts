// Généré automatiquement depuis src-tauri via ts-rs. Ne pas éditer à la main.

export type AuditLogEntry = { id: number, createdAt: string, actor: string, action: string, projectId: string | null, target: string, beforeJson: string | null, afterJson: string | null, };

export type DataSourceKind = "postgres" | "supabaseRest" | "mysql" | "sqlite";

export type AccessMode = "readOnly" | "readWrite";

export type ConnectionStatus = "discovered" | "tested" | "connected" | "disconnected" | "error";

export type ColumnSensitivity = "public" | "masked" | "presenceOnly" | "excluded";

export type ConnectionProfile = { id: string, name: string, kind: DataSourceKind, accessMode: AccessMode, sourceHint: string, projectPath: string, envVarNames: Array<string>, hostSummary: string, status: ConnectionStatus, lastError: string | null, lastLatencyMs: number | null, };

export type DiscoveredDatabase = { candidateId: string, suggestedName: string, kind: DataSourceKind, projectPath: string, detectedFrom: string, envVarNames: Array<string>, hostSummary: string, hasCredentials: boolean, alreadyConnected: boolean, };

export type HealthReport = { ok: boolean, latencyMs: number, serverVersion: string | null, error: string | null, checkedAt: string, };

export type ForeignKeyRef = { targetTable: string, targetColumn: string, };

export type ColumnSchema = { name: string, dataType: string, nullable: boolean, isPrimaryKey: boolean, foreignKey: ForeignKeyRef | null, enumValues: Array<string>, sensitivity: ColumnSensitivity, };

export type TableSchema = { name: string, estimatedRows: number, columns: Array<ColumnSchema>, };

export type SchemaInfo = { connectionId: string, tables: Array<TableSchema>, introspectedAt: string, };

export type QueryFilter = { column: string, op: string, value: string, };

export type QuerySpec = { table: string, search: string | null, filters: Array<QueryFilter>, sortBy: string | null, sortDir: string | null, page: number, pageSize: number, };

export type PageResult = { table: string, columns: Array<ColumnSchema>, rows: Array<Record<string, unknown>>, totalEstimate: number, page: number, pageSize: number, };

export type SeriesPoint = { bucket: string, value: number, };

export type NumericStats = { sum: number, avg: number, min: number, max: number, count: number, };

export type BooleanStats = { trueCount: number, falseCount: number, total: number, };

export type HeatmapCell = { day: number, hour: number, value: number, };

export type SeriesResult = { name: string, points: Array<SeriesPoint>, };

export type BreakdownSlice = { label: string, value: number, };

export type CommandCenterAlert = { id: string, connectionId: string, connectionName: string, severity: string, title: string, detail: string, };

export type CommandCenterSummary = { connections: Array<ConnectionProfile>, totalTables: number, totalEstimatedRows: number, healthyCount: number, errorCount: number, activitySeries: Array<SeriesResult>, sourceBreakdown: Array<BreakdownSlice>, alerts: Array<CommandCenterAlert>, recentAudit: Array<AuditLogEntry>, generatedAt: string, };

export type KpiWidgetData = { id: string, label: string, formattedValue: string, rawValue: number, unit: string | null, deltaPercent: number | null, periodLabel: string, tone: string, sparkline: Array<number>, targetTable: string, filter: QueryFilter | null, };

export type AreaWidgetData = { id: string, title: string, subtitle: string, series: Array<SeriesResult>, };

export type DonutWidgetData = { id: string, title: string, subtitle: string, centerLabel: string, targetTable: string, filterColumn: string, slices: Array<BreakdownSlice>, };

export type BarWidgetData = { id: string, title: string, subtitle: string, unit: string, targetTable: string, slices: Array<BreakdownSlice>, };

export type HeatmapWidgetData = { id: string, title: string, subtitle: string, cells: Array<HeatmapCell>, };

export type FunnelStepData = { label: string, table: string, value: number, };

export type FunnelWidgetData = { id: string, title: string, subtitle: string, steps: Array<FunnelStepData>, };

export type NumericWidgetData = { id: string, title: string, table: string, column: string, unit: string | null, stats: NumericStats, };

export type BooleanWidgetData = { id: string, title: string, table: string, column: string, stats: BooleanStats, };

export type AttentionItem = { id: string, label: string, table: string, count: number, severity: string, filter: QueryFilter | null, };

export type DashboardTabSpec = { id: string, label: string, tables: Array<string>, };

export type ProjectDashboardSpec = { connectionId: string, connectionName: string, profileId: string | null, profileName: string | null, currency: string, rangeDays: number, tabs: Array<DashboardTabSpec>, kpis: Array<KpiWidgetData>, areaCharts: Array<AreaWidgetData>, donuts: Array<DonutWidgetData>, barCharts: Array<BarWidgetData>, heatmaps: Array<HeatmapWidgetData>, funnels: Array<FunnelWidgetData>, numericWidgets: Array<NumericWidgetData>, booleanWidgets: Array<BooleanWidgetData>, attentionItems: Array<AttentionItem>, visibleTables: Array<string>, generatedAt: string, };

export type TabKpiItem = { id: string, label: string, formattedValue: string, rawValue: number, tone: string, targetTable: string, filter: QueryFilter | null, };

export type ProjectTabAnalytics = { connectionId: string, tabId: string, tabLabel: string, kpis: Array<TabKpiItem>, donuts: Array<DonutWidgetData>, barCharts: Array<BarWidgetData>, tables: Array<string>, generatedAt: string, };
