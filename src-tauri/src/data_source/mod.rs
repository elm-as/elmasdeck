pub mod commands;
pub mod config_store;
pub mod filter_sql;
pub mod mysql_analytics;
pub mod mysql_source;
pub mod postgres_analytics;
pub mod postgres_helpers;
pub mod postgres_source;
pub mod sensitivity;
pub mod sqlite_analytics;
pub mod sqlite_helpers;
pub mod sqlite_source;
pub mod summary;
pub mod supabase_rest_analytics;
pub mod supabase_rest_helpers;
pub mod supabase_rest_source;
pub mod types;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio::sync::Mutex;

pub use commands::*;
use config_store::{load_secret_from_keyring, SecretPayload};
use mysql_source::MysqlSource;
use postgres_source::PostgresSource;
use sqlite_source::SqliteSource;
use supabase_rest_source::SupabaseRestSource;
use types::{
    AccessMode, BooleanStats, BreakdownSlice, ConnectionProfile, DataSourceKind, HealthReport,
    HeatmapCell, NumericStats, PageResult, QueryFilter, QuerySpec, SchemaInfo, SeriesResult,
};

const CACHE_TTL: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub struct RevealCellRequest {
    pub table: String,
    pub pk_column: String,
    pub pk_value: String,
    pub column: String,
}

#[async_trait]
pub trait DataSource: Send + Sync {
    async fn health(&self) -> HealthReport;
    async fn introspect(&self) -> Result<SchemaInfo, String>;
    async fn query(&self, spec: &QuerySpec) -> Result<PageResult, String>;
    async fn series(&self, table: &str, date_col: &str, days: u32) -> Result<SeriesResult, String>;
    #[allow(dead_code)]
    async fn breakdown(&self, table: &str, col: &str) -> Result<Vec<BreakdownSlice>, String>;
    async fn count_where(&self, table: &str, filters: &[QueryFilter]) -> Result<i64, String>;
    async fn series_where(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
        filters: &[QueryFilter],
    ) -> Result<SeriesResult, String>;
    async fn breakdown_where(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<Vec<BreakdownSlice>, String>;
    async fn numeric_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<NumericStats, String>;
    async fn boolean_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<BooleanStats, String>;
    async fn weekday_hour_heatmap(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
    ) -> Result<Vec<HeatmapCell>, String>;
    async fn reveal_cell(&self, req: &RevealCellRequest) -> Result<String, String>;
}

pub(crate) struct CachedSchema {
    pub fetched_at: Instant,
    pub schema: SchemaInfo,
}

#[derive(Default)]
pub struct DataSourceRegistry {
    pub(crate) sources: Mutex<HashMap<String, Arc<dyn DataSource>>>,
    pub(crate) schemas: Mutex<HashMap<String, CachedSchema>>,
}

impl DataSourceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn get_or_connect(
        &self,
        profile: &ConnectionProfile,
    ) -> Result<Arc<dyn DataSource>, String> {
        if let Some(existing) = self.sources.lock().await.get(&profile.id).cloned() {
            return Ok(existing);
        }
        let secret = load_secret_from_keyring(&profile.id)?;
        let source = open_source(profile.id.clone(), profile.kind, profile.access_mode, &secret).await?;
        self.sources.lock().await.insert(profile.id.clone(), source.clone());
        Ok(source)
    }

    pub(crate) async fn get_cached_schema(
        &self,
        connection_id: &str,
        source: &Arc<dyn DataSource>,
    ) -> Result<SchemaInfo, String> {
        if let Some(entry) = self.schemas.lock().await.get(connection_id) {
            if entry.fetched_at.elapsed() < CACHE_TTL {
                return Ok(entry.schema.clone());
            }
        }
        let fresh = source.introspect().await?;
        self.schemas.lock().await.insert(
            connection_id.to_string(),
            CachedSchema { fetched_at: Instant::now(), schema: fresh.clone() },
        );
        Ok(fresh)
    }
}

pub(crate) async fn open_source(
    id: String,
    kind: DataSourceKind,
    mode: AccessMode,
    secret: &SecretPayload,
) -> Result<Arc<dyn DataSource>, String> {
    match kind {
        DataSourceKind::Sqlite => {
            let url = secret.connection_url.as_deref().ok_or("Chemin SQLite manquant")?;
            Ok(Arc::new(SqliteSource::connect(id, url, mode).await?))
        }
        DataSourceKind::Postgres => {
            let url = secret.connection_url.as_deref().ok_or("URL PostgreSQL manquante")?;
            Ok(Arc::new(PostgresSource::connect(id, url, mode).await?))
        }
        DataSourceKind::Mysql => {
            let url = secret.connection_url.as_deref().ok_or("URL MySQL manquante")?;
            Ok(Arc::new(MysqlSource::connect(id, url, mode).await?))
        }
        DataSourceKind::SupabaseRest => {
            let url = secret.supabase_url.as_deref().ok_or("URL Supabase manquante")?;
            let key = secret.supabase_key.as_deref().ok_or("Clé Supabase manquante")?;
            Ok(Arc::new(SupabaseRestSource::new(id, url.to_string(), key.to_string())?))
        }
    }
}

#[cfg(test)]
mod tests {
    use ts_rs::TS;
    use super::types::*;
    use crate::audit::AuditLogEntry;

    #[test]
    fn export_ts_bindings_to_frontend() {
        use crate::dashboard::types::*;
        let header = "// Généré automatiquement depuis src-tauri via ts-rs. Ne pas éditer à la main.\n\n";
        let decls = [
            AuditLogEntry::decl(),
            DataSourceKind::decl(),
            AccessMode::decl(),
            ConnectionStatus::decl(),
            ColumnSensitivity::decl(),
            ConnectionProfile::decl(),
            DiscoveredDatabase::decl(),
            HealthReport::decl(),
            ForeignKeyRef::decl(),
            ColumnSchema::decl(),
            TableSchema::decl(),
            SchemaInfo::decl(),
            QueryFilter::decl(),
            QuerySpec::decl(),
            PageResult::decl(),
            SeriesPoint::decl(),
            NumericStats::decl(),
            BooleanStats::decl(),
            HeatmapCell::decl(),
            SeriesResult::decl(),
            BreakdownSlice::decl(),
            CommandCenterAlert::decl(),
            CommandCenterSummary::decl(),
            KpiWidgetData::decl(),
            AreaWidgetData::decl(),
            DonutWidgetData::decl(),
            BarWidgetData::decl(),
            HeatmapWidgetData::decl(),
            FunnelStepData::decl(),
            FunnelWidgetData::decl(),
            NumericWidgetData::decl(),
            BooleanWidgetData::decl(),
            AttentionItem::decl(),
            DashboardTabSpec::decl(),
            ProjectDashboardSpec::decl(),
            TabKpiItem::decl(),
            ProjectTabAnalytics::decl(),
        ];
        let body = decls
            .into_iter()
            .map(|d| if d.starts_with("export ") { d } else { format!("export {d}") })
            .collect::<Vec<_>>()
            .join("\n\n");
        let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("src")
            .join("domains")
            .join("data-source")
            .join("generated-types.ts");
        std::fs::create_dir_all(target.parent().unwrap()).expect("mkdir data-source");
        std::fs::write(target, format!("{header}{body}\n")).expect("write generated-types.ts");
    }
}
