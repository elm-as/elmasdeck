use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::audit::AuditLogEntry;

/// Moteur de source de données supporté par l'abstraction `DataSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DataSourceKind {
    Postgres,
    SupabaseRest,
    Mysql,
    Sqlite,
}

/// Niveau d'autorisation d'une connexion (lecture seule par défaut).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AccessMode {
    #[default]
    ReadOnly,
    ReadWrite,
}

/// État courant d'une connexion ou d'un candidat découvert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ConnectionStatus {
    Discovered,
    Tested,
    Connected,
    Disconnected,
    Error,
}

/// Niveau de protection appliqué automatiquement à une colonne selon son nom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ColumnSensitivity {
    Public,
    Masked,
    PresenceOnly,
    Excluded,
}

/// Profil d'une source persisté dans `connections.toml` (strictement sans secret).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ConnectionProfile {
    pub id: String,
    pub name: String,
    pub kind: DataSourceKind,
    pub access_mode: AccessMode,
    pub source_hint: String,
    pub project_path: String,
    pub env_var_names: Vec<String>,
    pub host_summary: String,
    pub status: ConnectionStatus,
    pub last_error: Option<String>,
    pub last_latency_ms: Option<u32>,
}

/// Base détectée dans un workspace avant validation explicite par l'utilisateur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DiscoveredDatabase {
    pub candidate_id: String,
    pub suggested_name: String,
    pub kind: DataSourceKind,
    pub project_path: String,
    pub detected_from: String,
    pub env_var_names: Vec<String>,
    pub host_summary: String,
    pub has_credentials: bool,
    pub already_connected: bool,
}

/// Résultat d'une sonde de santé sur une source de données.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HealthReport {
    pub ok: bool,
    pub latency_ms: u32,
    pub server_version: Option<String>,
    pub error: Option<String>,
    pub checked_at: String,
}

/// Référence de clé étrangère détectée lors de l'introspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ForeignKeyRef {
    pub target_table: String,
    pub target_column: String,
}

/// Description d'une colonne introspectée avec sa politique de confidentialité.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ColumnSchema {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub is_primary_key: bool,
    pub foreign_key: Option<ForeignKeyRef>,
    pub enum_values: Vec<String>,
    pub sensitivity: ColumnSensitivity,
}

/// Description d'une table introspectée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TableSchema {
    pub name: String,
    #[ts(type = "number")]
    pub estimated_rows: i64,
    pub columns: Vec<ColumnSchema>,
}

/// Schéma complet d'une source de données (hors colonnes exclues exposées seulement par métadonnée).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SchemaInfo {
    pub connection_id: String,
    pub tables: Vec<TableSchema>,
    pub introspected_at: String,
}

/// Filtre structuré envoyé au moteur `DataSource` (aucun SQL libre accepté).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QueryFilter {
    pub column: String,
    pub op: String,
    pub value: String,
}

/// Requête structurée paginée pour l'Explorateur de données.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QuerySpec {
    pub table: String,
    pub search: Option<String>,
    pub filters: Vec<QueryFilter>,
    pub sort_by: Option<String>,
    pub sort_dir: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

/// Page de résultats retournée par `query_data_source`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PageResult {
    pub table: String,
    pub columns: Vec<ColumnSchema>,
    #[ts(type = "Array<Record<string, unknown>>")]
    pub rows: Vec<serde_json::Value>,
    #[ts(type = "number")]
    pub total_estimate: i64,
    pub page: u32,
    pub page_size: u32,
}

/// Point d'une série temporelle agrégée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SeriesPoint {
    pub bucket: String,
    #[ts(type = "number")]
    pub value: i64,
}

/// Statistiques agrégées d'une colonne numérique ou financière.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NumericStats {
    pub sum: f64,
    pub avg: f64,
    pub min: f64,
    pub max: f64,
    #[ts(type = "number")]
    pub count: i64,
}

/// Répartition d'une colonne booléenne.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BooleanStats {
    #[ts(type = "number")]
    pub true_count: i64,
    #[ts(type = "number")]
    pub false_count: i64,
    #[ts(type = "number")]
    pub total: i64,
}

/// Cellule d'activité jour de semaine (0 = lundi .. 6 = dimanche) × heure (0..23).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeatmapCell {
    pub day: u8,
    pub hour: u8,
    #[ts(type = "number")]
    pub value: i64,
}

/// Série temporelle nommée pour les graphes Command Center.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SeriesResult {
    pub name: String,
    pub points: Vec<SeriesPoint>,
}

/// Tranche de répartition (donut / bar chart).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BreakdownSlice {
    pub label: String,
    #[ts(type = "number")]
    pub value: i64,
}

/// Alerte opérationnelle réelle remontée sur le Command Center.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CommandCenterAlert {
    pub id: String,
    pub connection_id: String,
    pub connection_name: String,
    pub severity: String,
    pub title: String,
    pub detail: String,
}

/// Agrégat réel du Command Center multi-projets (zéro donnée mockée).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CommandCenterSummary {
    pub connections: Vec<ConnectionProfile>,
    pub total_tables: u32,
    #[ts(type = "number")]
    pub total_estimated_rows: i64,
    pub healthy_count: u32,
    pub error_count: u32,
    pub activity_series: Vec<SeriesResult>,
    pub source_breakdown: Vec<BreakdownSlice>,
    pub alerts: Vec<CommandCenterAlert>,
    pub recent_audit: Vec<AuditLogEntry>,
    pub generated_at: String,
}
