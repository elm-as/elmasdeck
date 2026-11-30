use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::Utc;
use serde_json::{Map, Value};
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions, MySqlRow};
use sqlx::{Executor, MySqlPool, Row};

use super::filter_sql::{build_where_clause, SqlDialect};
use super::mysql_analytics::{
    mysql_boolean_stats, mysql_breakdown_where, mysql_count_where, mysql_heatmap,
    mysql_numeric_stats, mysql_series_where,
};
use super::sensitivity::{classify_column_sensitivity, sanitize_cell_value, validate_identifier};
use super::types::{
    AccessMode, BooleanStats, BreakdownSlice, ColumnSchema, ColumnSensitivity, HealthReport,
    HeatmapCell, NumericStats, PageResult, QueryFilter, QuerySpec, SchemaInfo, SeriesResult,
    TableSchema,
};
use super::{DataSource, RevealCellRequest};

const QUERY_TIMEOUT: Duration = Duration::from_secs(8);

pub struct MysqlSource {
    connection_id: String,
    pool: MySqlPool,
}

impl MysqlSource {
    pub async fn connect(
        connection_id: String,
        url: &str,
        access_mode: AccessMode,
    ) -> Result<Self, String> {
        let opts: MySqlConnectOptions = url
            .parse()
            .map_err(|e| format!("URL MySQL invalide : {e}"))?;
        let read_only = access_mode == AccessMode::ReadOnly;

        let pool = tokio::time::timeout(
            QUERY_TIMEOUT,
            MySqlPoolOptions::new()
                .max_connections(4)
                .acquire_timeout(QUERY_TIMEOUT)
                .after_connect(move |conn, _meta| {
                    Box::pin(async move {
                        if read_only {
                            conn.execute("SET SESSION TRANSACTION READ ONLY").await?;
                        }
                        Ok(())
                    })
                })
                .connect_with(opts),
        )
        .await
        .map_err(|_| "Timeout connexion MySQL (8 s)".to_string())?
        .map_err(|e| format!("Connexion MySQL impossible : {e}"))?;

        Ok(Self { connection_id, pool })
    }

    async fn read_table_columns(&self, table: &str) -> Result<Vec<ColumnSchema>, String> {
        let valid_table = validate_identifier(table)?;
        let rows = sqlx::query(
            "SELECT COLUMN_NAME, DATA_TYPE, IS_NULLABLE, COLUMN_KEY
             FROM information_schema.columns
             WHERE table_schema = DATABASE() AND table_name = ?
             ORDER BY ORDINAL_POSITION ASC",
        )
        .bind(valid_table)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Erreur colonnes MySQL ({valid_table}) : {e}"))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let name: String = r.try_get("COLUMN_NAME").unwrap_or_default();
                let data_type: String = r.try_get("DATA_TYPE").unwrap_or_else(|_| "varchar".into());
                let nullable: String = r.try_get("IS_NULLABLE").unwrap_or_else(|_| "YES".into());
                let key: String = r.try_get("COLUMN_KEY").unwrap_or_default();
                ColumnSchema {
                    sensitivity: classify_column_sensitivity(valid_table, &name),
                    name,
                    data_type,
                    nullable: nullable == "YES",
                    is_primary_key: key == "PRI",
                    foreign_key: None,
                    enum_values: Vec::new(),
                }
            })
            .collect())
    }
}

#[async_trait]
impl DataSource for MysqlSource {
    async fn health(&self) -> HealthReport {
        let started = Instant::now();
        let res = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query("SELECT VERSION() AS v").fetch_one(&self.pool),
        )
        .await;
        let latency_ms = started.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        match res {
            Ok(Ok(row)) => HealthReport {
                ok: true,
                latency_ms,
                server_version: row.try_get::<String, _>("v").ok().map(|v| format!("MySQL {v}")),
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
                error: Some("Timeout santé MySQL (8 s)".into()),
                checked_at: Utc::now().to_rfc3339(),
            },
        }
    }

    async fn introspect(&self) -> Result<SchemaInfo, String> {
        let rows = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query(
                "SELECT TABLE_NAME, COALESCE(TABLE_ROWS, 0) AS est_rows
                 FROM information_schema.tables
                 WHERE table_schema = DATABASE() AND TABLE_TYPE = 'BASE TABLE'
                 ORDER BY TABLE_NAME ASC",
            )
            .fetch_all(&self.pool),
        )
        .await
        .map_err(|_| "Timeout introspection MySQL (8 s)".to_string())?
        .map_err(|e| format!("Introspection MySQL : {e}"))?;

        let mut tables = Vec::with_capacity(rows.len());
        for row in rows {
            let name: String = row.try_get("TABLE_NAME").unwrap_or_default();
            if validate_identifier(&name).is_err() {
                continue;
            }
            let estimated_rows: i64 = row.try_get::<u64, _>("est_rows").unwrap_or(0) as i64;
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

        let where_sql = build_where_clause(
            SqlDialect::Mysql,
            &spec.filters,
            spec.search.as_deref(),
            &visible_cols,
        )?;
        let select_list = visible_cols
            .iter()
            .map(mysql_projection_expr)
            .collect::<Vec<_>>()
            .join(", ");
        let order_clause = build_mysql_order(spec, &visible_cols);
        let limit = i64::from(spec.page_size.clamp(1, 100));
        let offset = i64::from(spec.page.saturating_sub(1)) * limit;
        let sql = format!("SELECT {select_list} FROM `{table}`{}{order_clause} LIMIT ? OFFSET ?", where_sql.clause);

        let mut query = sqlx::query(&sql);
        for b in &where_sql.binds {
            query = query.bind(b);
        }
        let rows = tokio::time::timeout(
            QUERY_TIMEOUT,
            query.bind(limit).bind(offset).fetch_all(&self.pool),
        )
        .await
        .map_err(|_| "Timeout requête MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur requête MySQL : {e}"))?;

        let total_estimate = mysql_count_where(
            &self.pool,
            table,
            &spec.filters,
            spec.search.as_deref(),
            &visible_cols,
        )
        .await
        .unwrap_or(rows.len() as i64);

        let mapped = rows
            .into_iter()
            .map(|r| mysql_row_to_json(&r, &visible_cols))
            .collect();

        Ok(PageResult {
            table: table.to_string(),
            columns: visible_cols,
            rows: mapped,
            total_estimate,
            page: spec.page.max(1),
            page_size: limit as u32,
        })
    }

    async fn series(&self, table: &str, date_col: &str, days: u32) -> Result<SeriesResult, String> {
        mysql_series_where(&self.pool, table, date_col, days, &[]).await
    }

    async fn breakdown(&self, table: &str, col: &str) -> Result<Vec<BreakdownSlice>, String> {
        mysql_breakdown_where(&self.pool, table, col, &[]).await
    }

    async fn count_where(&self, table: &str, filters: &[QueryFilter]) -> Result<i64, String> {
        mysql_count_where(&self.pool, table, filters, None, &[]).await
    }

    async fn series_where(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
        filters: &[QueryFilter],
    ) -> Result<SeriesResult, String> {
        mysql_series_where(&self.pool, table, date_col, days, filters).await
    }

    async fn breakdown_where(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<Vec<BreakdownSlice>, String> {
        mysql_breakdown_where(&self.pool, table, col, filters).await
    }

    async fn numeric_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<NumericStats, String> {
        mysql_numeric_stats(&self.pool, table, col, filters).await
    }

    async fn boolean_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<BooleanStats, String> {
        mysql_boolean_stats(&self.pool, table, col, filters).await
    }

    async fn weekday_hour_heatmap(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
    ) -> Result<Vec<HeatmapCell>, String> {
        mysql_heatmap(&self.pool, table, date_col, days).await
    }

    async fn reveal_cell(&self, req: &RevealCellRequest) -> Result<String, String> {
        let table = validate_identifier(&req.table)?;
        let pk_col = validate_identifier(&req.pk_column)?;
        let col = validate_identifier(&req.column)?;
        if classify_column_sensitivity(table, col) == ColumnSensitivity::Excluded {
            return Err("Colonne exclue par la politique de sécurité".into());
        }
        let sql = format!(
            "SELECT CAST(`{col}` AS CHAR) AS val FROM `{table}` WHERE CAST(`{pk_col}` AS CHAR) = ? LIMIT 1"
        );
        let row = tokio::time::timeout(
            QUERY_TIMEOUT,
            sqlx::query(&sql).bind(&req.pk_value).fetch_optional(&self.pool),
        )
        .await
        .map_err(|_| "Timeout révélation MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur révélation MySQL : {e}"))?;

        Ok(row
            .and_then(|r| r.try_get::<Option<String>, _>("val").ok().flatten())
            .unwrap_or_default())
    }
}

fn mysql_projection_expr(col: &ColumnSchema) -> String {
    let dt = col.data_type.to_ascii_lowercase();
    if matches!(dt.as_str(), "tinyint" | "smallint" | "int" | "bigint" | "float" | "double") {
        return format!("`{}`", col.name);
    }
    format!("CAST(`{}` AS CHAR) AS `{}`", col.name, col.name)
}

fn build_mysql_order(spec: &QuerySpec, cols: &[ColumnSchema]) -> String {
    let Some(sort_col) = spec.sort_by.as_deref() else {
        return String::new();
    };
    if !cols.iter().any(|c| c.name == sort_col) {
        return String::new();
    }
    let dir = if spec.sort_dir.as_deref() == Some("desc") { "DESC" } else { "ASC" };
    format!(" ORDER BY `{sort_col}` {dir}")
}

fn mysql_row_to_json(row: &MySqlRow, cols: &[ColumnSchema]) -> Value {
    let mut map = Map::with_capacity(cols.len());
    for col in cols {
        let dt = col.data_type.to_ascii_lowercase();
        let raw = match dt.as_str() {
            "tinyint" => row.try_get::<Option<i8>, _>(col.name.as_str()).ok().flatten().map(|v| Value::from(i64::from(v))).unwrap_or(Value::Null),
            "smallint" | "int" | "bigint" => row.try_get::<Option<i64>, _>(col.name.as_str()).ok().flatten().map(Value::from).unwrap_or(Value::Null),
            "float" | "double" => row.try_get::<Option<f64>, _>(col.name.as_str()).ok().flatten().and_then(serde_json::Number::from_f64).map(Value::Number).unwrap_or(Value::Null),
            _ => row.try_get::<Option<String>, _>(col.name.as_str()).ok().flatten().map(Value::String).unwrap_or(Value::Null),
        };
        map.insert(col.name.clone(), sanitize_cell_value(col.sensitivity, &col.name, raw));
    }
    Value::Object(map)
}
