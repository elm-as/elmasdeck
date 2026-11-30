use std::collections::HashMap;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::Utc;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Executor, PgPool, Row};

use super::postgres_analytics::{
    pg_boolean_stats, pg_breakdown_where, pg_count, pg_heatmap, pg_numeric_stats,
    pg_series_where, run_pg_query,
};
use super::sensitivity::{classify_column_sensitivity, validate_identifier};
use super::types::{
    AccessMode, BooleanStats, BreakdownSlice, ColumnSchema, ColumnSensitivity, ForeignKeyRef,
    HealthReport, HeatmapCell, NumericStats, PageResult, QueryFilter, QuerySpec, SchemaInfo,
    SeriesResult, TableSchema,
};
use super::{DataSource, RevealCellRequest};

const QUERY_TIMEOUT: Duration = Duration::from_secs(8);

pub struct PostgresSource {
    connection_id: String,
    pool: PgPool,
}

impl PostgresSource {
    pub async fn connect(
        connection_id: String,
        url: &str,
        access_mode: AccessMode,
    ) -> Result<Self, String> {
        let opts: PgConnectOptions = url
            .parse()
            .map_err(|e| format!("URL PostgreSQL invalide : {e}"))?;

        let read_only = access_mode == AccessMode::ReadOnly;
        let pool = tokio::time::timeout(
            QUERY_TIMEOUT,
            PgPoolOptions::new()
                .max_connections(4)
                .acquire_timeout(QUERY_TIMEOUT)
                .after_connect(move |conn, _meta| {
                    Box::pin(async move {
                        if read_only {
                            conn.execute("SET default_transaction_read_only = on").await?;
                        }
                        Ok(())
                    })
                })
                .connect_with(opts),
        )
        .await
        .map_err(|_| "Timeout connexion PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Connexion PostgreSQL impossible : {e}"))?;

        Ok(Self { connection_id, pool })
    }

    async fn read_table_columns(&self, table: &str) -> Result<Vec<ColumnSchema>, String> {
        let valid_table = validate_identifier(table)?;
        let pk_rows = sqlx::query(
            "SELECT kcu.column_name
             FROM information_schema.table_constraints tc
             JOIN information_schema.key_column_usage kcu
               ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema
             WHERE tc.constraint_type = 'PRIMARY KEY'
               AND tc.table_schema = 'public' AND tc.table_name = $1",
        )
        .bind(valid_table)
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let pks: Vec<String> = pk_rows
            .into_iter()
            .filter_map(|r| r.try_get::<String, _>("column_name").ok())
            .collect();

        let fk_rows = sqlx::query(
            "SELECT kcu.column_name, ccu.table_name AS target_table, ccu.column_name AS target_column
             FROM information_schema.table_constraints tc
             JOIN information_schema.key_column_usage kcu
               ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema
             JOIN information_schema.constraint_column_usage ccu
               ON ccu.constraint_name = tc.constraint_name AND ccu.table_schema = tc.table_schema
             WHERE tc.constraint_type = 'FOREIGN KEY'
               AND tc.table_schema = 'public' AND tc.table_name = $1",
        )
        .bind(valid_table)
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let mut fks: HashMap<String, ForeignKeyRef> = HashMap::new();
        for row in fk_rows {
            if let (Ok(col), Ok(t_tbl), Ok(t_col)) = (
                row.try_get::<String, _>("column_name"),
                row.try_get::<String, _>("target_table"),
                row.try_get::<String, _>("target_column"),
            ) {
                fks.insert(col, ForeignKeyRef { target_table: t_tbl, target_column: t_col });
            }
        }

        let enum_rows = sqlx::query(
            "SELECT c.column_name, e.enumlabel
             FROM information_schema.columns c
             JOIN pg_type t ON t.typname = c.udt_name
             JOIN pg_enum e ON e.enumtypid = t.oid
             WHERE c.table_schema = 'public' AND c.table_name = $1
             ORDER BY c.ordinal_position ASC, e.enumsortorder ASC",
        )
        .bind(valid_table)
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let mut enums_by_col: HashMap<String, Vec<String>> = HashMap::new();
        for erow in enum_rows {
            if let (Ok(cname), Ok(lbl)) = (
                erow.try_get::<String, _>("column_name"),
                erow.try_get::<String, _>("enumlabel"),
            ) {
                enums_by_col.entry(cname).or_default().push(lbl);
            }
        }

        let col_rows = sqlx::query(
            "SELECT column_name, data_type, is_nullable
             FROM information_schema.columns
             WHERE table_schema = 'public' AND table_name = $1
             ORDER BY ordinal_position ASC",
        )
        .bind(valid_table)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Erreur colonnes PostgreSQL ({valid_table}) : {e}"))?;

        let columns = col_rows
            .into_iter()
            .map(|row| {
                let name: String = row.try_get("column_name").unwrap_or_default();
                let data_type: String = row.try_get("data_type").unwrap_or_else(|_| "text".into());
                let nullable: String = row.try_get("is_nullable").unwrap_or_else(|_| "YES".into());
                ColumnSchema {
                    sensitivity: classify_column_sensitivity(valid_table, &name),
                    is_primary_key: pks.iter().any(|p| p == &name),
                    foreign_key: fks.get(&name).cloned(),
                    enum_values: enums_by_col.remove(&name).unwrap_or_default(),
                    name,
                    data_type,
                    nullable: nullable == "YES",
                }
            })
            .collect();

        Ok(columns)
    }
}

#[async_trait]
impl DataSource for PostgresSource {
    async fn health(&self) -> HealthReport {
        let started = Instant::now();
        let res = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query("SELECT version() AS v").fetch_one(&self.pool),
        )
        .await;
        let latency_ms = started.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        match res {
            Ok(Ok(row)) => HealthReport {
                ok: true,
                latency_ms,
                server_version: row
                    .try_get::<String, _>("v")
                    .ok()
                    .map(|s| s.split(',').next().unwrap_or(&s).to_string()),
                error: None,
                checked_at: Utc::now().to_rfc3339(),
            },
            Ok(Err(err)) => HealthReport {
                ok: false,
                latency_ms,
                server_version: None,
                error: Some(err.to_string()),
                checked_at: Utc::now().to_rfc3339(),
            },
            Err(_) => HealthReport {
                ok: false,
                latency_ms,
                server_version: None,
                error: Some("Timeout santé PostgreSQL (8 s)".into()),
                checked_at: Utc::now().to_rfc3339(),
            },
        }
    }

    async fn introspect(&self) -> Result<SchemaInfo, String> {
        let rows = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query(
                "SELECT t.table_name,
                        COALESCE(c.reltuples::bigint, 0) AS est_rows
                 FROM information_schema.tables t
                 LEFT JOIN pg_class c ON c.relname = t.table_name
                 LEFT JOIN pg_namespace n ON n.oid = c.relnamespace AND n.nspname = t.table_schema
                 WHERE t.table_schema = 'public' AND t.table_type = 'BASE TABLE'
                 ORDER BY t.table_name ASC",
            )
            .fetch_all(&self.pool),
        )
        .await
        .map_err(|_| "Timeout introspection PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Introspection PostgreSQL : {e}"))?;

        let mut tables = Vec::with_capacity(rows.len());
        for row in rows {
            let name: String = row.try_get("table_name").unwrap_or_default();
            if validate_identifier(&name).is_err() {
                continue;
            }
            let estimated_rows: i64 = row.try_get::<i64, _>("est_rows").unwrap_or(0).max(0);
            let columns = self.read_table_columns(&name).await?;
            tables.push(TableSchema { name, estimated_rows, columns });
        }

        Ok(SchemaInfo {
            connection_id: self.connection_id.clone(),
            tables,
            introspected_at: Utc::now().to_rfc3339(),
        })
    }

    async fn query(&self, spec: &QuerySpec) -> Result<PageResult, String> {
        let table = validate_identifier(&spec.table)?;
        let visible_cols: Vec<ColumnSchema> = self
            .read_table_columns(table)
            .await?
            .into_iter()
            .filter(|c| c.sensitivity != ColumnSensitivity::Excluded)
            .collect();
        if visible_cols.is_empty() {
            return Err("Aucune colonne autorisée sur cette table".into());
        }
        run_pg_query(&self.pool, spec, &visible_cols).await
    }

    async fn series(&self, table: &str, date_col: &str, days: u32) -> Result<SeriesResult, String> {
        pg_series_where(&self.pool, table, date_col, days, &[]).await
    }

    async fn breakdown(&self, table: &str, col: &str) -> Result<Vec<BreakdownSlice>, String> {
        pg_breakdown_where(&self.pool, table, col, &[]).await
    }

    async fn count_where(&self, table: &str, filters: &[QueryFilter]) -> Result<i64, String> {
        pg_count(&self.pool, table, filters).await
    }

    async fn series_where(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
        filters: &[QueryFilter],
    ) -> Result<SeriesResult, String> {
        pg_series_where(&self.pool, table, date_col, days, filters).await
    }

    async fn breakdown_where(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<Vec<BreakdownSlice>, String> {
        pg_breakdown_where(&self.pool, table, col, filters).await
    }

    async fn numeric_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<NumericStats, String> {
        pg_numeric_stats(&self.pool, table, col, filters).await
    }

    async fn boolean_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<BooleanStats, String> {
        pg_boolean_stats(&self.pool, table, col, filters).await
    }

    async fn weekday_hour_heatmap(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
    ) -> Result<Vec<HeatmapCell>, String> {
        pg_heatmap(&self.pool, table, date_col, days).await
    }

    async fn reveal_cell(&self, req: &RevealCellRequest) -> Result<String, String> {
        let table = validate_identifier(&req.table)?;
        let pk_col = validate_identifier(&req.pk_column)?;
        let col = validate_identifier(&req.column)?;
        if classify_column_sensitivity(table, col) == ColumnSensitivity::Excluded {
            return Err("Colonne exclue par la politique de sécurité".into());
        }
        let sql = format!(
            "SELECT \"{col}\"::text AS val FROM \"public\".\"{table}\" WHERE \"{pk_col}\"::text = $1 LIMIT 1"
        );
        let row = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query(&sql).bind(&req.pk_value).fetch_optional(&self.pool),
        )
        .await
        .map_err(|_| "Timeout révélation PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur révélation PostgreSQL : {e}"))?;

        Ok(row
            .and_then(|r| r.try_get::<Option<String>, _>("val").ok().flatten())
            .unwrap_or_default())
    }
}
