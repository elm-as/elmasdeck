use std::collections::HashMap;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::Utc;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};

use super::sensitivity::{classify_column_sensitivity, validate_identifier};
use super::sqlite_analytics::{
    run_sqlite_query, sqlite_boolean_stats, sqlite_breakdown_where, sqlite_count, sqlite_heatmap,
    sqlite_numeric_stats, sqlite_series_where,
};
use super::types::{
    AccessMode, BooleanStats, BreakdownSlice, ColumnSchema, ColumnSensitivity, ForeignKeyRef,
    HealthReport, HeatmapCell, NumericStats, PageResult, QueryFilter, QuerySpec, SchemaInfo,
    SeriesResult, TableSchema,
};
use super::{DataSource, RevealCellRequest};

const QUERY_TIMEOUT: Duration = Duration::from_secs(8);

pub struct SqliteSource {
    connection_id: String,
    pool: SqlitePool,
}

impl SqliteSource {
    pub async fn connect(
        connection_id: String,
        url_or_path: &str,
        access_mode: AccessMode,
    ) -> Result<Self, String> {
        let path_clean = url_or_path.strip_prefix("sqlite://").unwrap_or(url_or_path);
        let opts = SqliteConnectOptions::new()
            .filename(path_clean)
            .read_only(access_mode == AccessMode::ReadOnly)
            .create_if_missing(false);

        let pool = tokio::time::timeout(
            QUERY_TIMEOUT,
            SqlitePoolOptions::new().max_connections(3).connect_with(opts),
        )
        .await
        .map_err(|_| "Timeout connexion SQLite (8 s)".to_string())?
        .map_err(|e| format!("Connexion SQLite impossible : {e}"))?;

        Ok(Self { connection_id, pool })
    }

    async fn read_table_columns(&self, table: &str) -> Result<Vec<ColumnSchema>, String> {
        let valid_table = validate_identifier(table)?;
        let fk_sql = format!("PRAGMA foreign_key_list(\"{valid_table}\")");
        let fk_rows = sqlx::query(&fk_sql)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| format!("Erreur FK SQLite ({valid_table}) : {e}"))?;

        let mut fks: HashMap<String, ForeignKeyRef> = HashMap::new();
        for row in fk_rows {
            let from: String = row.try_get("from").unwrap_or_default();
            let to_table: String = row.try_get("table").unwrap_or_default();
            let to_col: String = row.try_get("to").unwrap_or_default();
            fks.insert(from, ForeignKeyRef { target_table: to_table, target_column: to_col });
        }

        let info_sql = format!("PRAGMA table_info(\"{valid_table}\")");
        let col_rows = sqlx::query(&info_sql)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| format!("Erreur colonnes SQLite ({valid_table}) : {e}"))?;

        let mut columns = Vec::with_capacity(col_rows.len());
        for row in col_rows {
            let name: String = row.try_get("name").unwrap_or_default();
            let data_type: String = row.try_get("type").unwrap_or_else(|_| "TEXT".into());
            let notnull: i64 = row.try_get("notnull").unwrap_or(0);
            let pk: i64 = row.try_get("pk").unwrap_or(0);
            columns.push(ColumnSchema {
                sensitivity: classify_column_sensitivity(valid_table, &name),
                foreign_key: fks.get(&name).cloned(),
                name,
                data_type,
                nullable: notnull == 0,
                is_primary_key: pk > 0,
                enum_values: Vec::new(),
            });
        }
        Ok(columns)
    }

    async fn count_table_rows(&self, table: &str) -> Result<i64, String> {
        let valid_table = validate_identifier(table)?;
        let sql = format!("SELECT COUNT(*) AS cnt FROM \"{valid_table}\"");
        let row = sqlx::query(&sql)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| format!("Comptage SQLite ({valid_table}) : {e}"))?;
        Ok(row.try_get::<i64, _>("cnt").unwrap_or(0))
    }
}

#[async_trait]
impl DataSource for SqliteSource {
    async fn health(&self) -> HealthReport {
        let started = Instant::now();
        let res = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query("SELECT sqlite_version() AS v").fetch_one(&self.pool),
        )
        .await;
        let latency_ms = started.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        match res {
            Ok(Ok(row)) => HealthReport {
                ok: true,
                latency_ms,
                server_version: row.try_get::<String, _>("v").ok().map(|v| format!("SQLite {v}")),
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
                error: Some("Timeout santé SQLite (8 s)".into()),
                checked_at: Utc::now().to_rfc3339(),
            },
        }
    }

    async fn introspect(&self) -> Result<SchemaInfo, String> {
        let rows = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query(
                "SELECT name FROM sqlite_master
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
                 ORDER BY name ASC",
            )
            .fetch_all(&self.pool),
        )
        .await
        .map_err(|_| "Timeout introspection SQLite (8 s)".to_string())?
        .map_err(|e| format!("Introspection SQLite : {e}"))?;

        let mut tables = Vec::with_capacity(rows.len());
        for row in rows {
            let name: String = row.try_get("name").unwrap_or_default();
            if validate_identifier(&name).is_err() {
                continue;
            }
            let columns = self.read_table_columns(&name).await?;
            let estimated_rows = self.count_table_rows(&name).await.unwrap_or(0);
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
        run_sqlite_query(&self.pool, spec, &visible_cols).await
    }

    async fn series(&self, table: &str, date_col: &str, days: u32) -> Result<SeriesResult, String> {
        sqlite_series_where(&self.pool, table, date_col, days, &[]).await
    }

    async fn breakdown(&self, table: &str, col: &str) -> Result<Vec<BreakdownSlice>, String> {
        sqlite_breakdown_where(&self.pool, table, col, &[]).await
    }

    async fn count_where(&self, table: &str, filters: &[QueryFilter]) -> Result<i64, String> {
        sqlite_count(&self.pool, table, filters).await
    }

    async fn series_where(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
        filters: &[QueryFilter],
    ) -> Result<SeriesResult, String> {
        sqlite_series_where(&self.pool, table, date_col, days, filters).await
    }

    async fn breakdown_where(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<Vec<BreakdownSlice>, String> {
        sqlite_breakdown_where(&self.pool, table, col, filters).await
    }

    async fn numeric_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<NumericStats, String> {
        sqlite_numeric_stats(&self.pool, table, col, filters).await
    }

    async fn boolean_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<BooleanStats, String> {
        sqlite_boolean_stats(&self.pool, table, col, filters).await
    }

    async fn weekday_hour_heatmap(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
    ) -> Result<Vec<HeatmapCell>, String> {
        sqlite_heatmap(&self.pool, table, date_col, days).await
    }

    async fn reveal_cell(&self, req: &RevealCellRequest) -> Result<String, String> {
        let table = validate_identifier(&req.table)?;
        let pk_col = validate_identifier(&req.pk_column)?;
        let col = validate_identifier(&req.column)?;
        if classify_column_sensitivity(table, col) == ColumnSensitivity::Excluded {
            return Err("Colonne exclue par la politique de sécurité".into());
        }
        let sql = format!(
            "SELECT CAST(\"{col}\" AS TEXT) AS val FROM \"{table}\" WHERE CAST(\"{pk_col}\" AS TEXT) = ?1 LIMIT 1"
        );
        let row = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query(&sql).bind(&req.pk_value).fetch_optional(&self.pool),
        )
        .await
        .map_err(|_| "Timeout révélation SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur révélation SQLite : {e}"))?;

        Ok(row
            .and_then(|r| r.try_get::<Option<String>, _>("val").ok().flatten())
            .unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[tokio::test]
    async fn sqlite_source_introspects_excludes_secrets_and_masks_phone() {
        let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("elmas_sqlite_{}_{}", std::process::id(), nanos));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let db_path = dir.join("sample.sqlite");
        let pool = SqlitePoolOptions::new()
            .connect_with(SqliteConnectOptions::new().filename(&db_path).create_if_missing(true))
            .await
            .expect("create db");

        sqlx::query("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT, phone TEXT, password_hash TEXT)")
            .execute(&pool)
            .await
            .expect("create table");
        sqlx::query("INSERT INTO users (id, name, phone, password_hash) VALUES (1, 'Awa', '0748921234', 'secret')")
            .execute(&pool)
            .await
            .expect("insert");
        pool.close().await;

        let src = SqliteSource::connect("test".into(), db_path.to_str().unwrap(), AccessMode::ReadOnly)
            .await
            .expect("connect");
        let page = src
            .query(&QuerySpec {
                table: "users".into(),
                search: None,
                filters: vec![],
                sort_by: None,
                sort_dir: None,
                page: 1,
                page_size: 20,
            })
            .await
            .expect("query");

        assert!(page.columns.iter().all(|c| c.name != "password_hash"));
        assert_eq!(page.rows[0]["phone"], Value::String("07 ** ** 12 34".into()));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
