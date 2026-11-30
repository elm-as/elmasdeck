use std::time::Duration;

use sqlx::{Row, SqlitePool};

use super::filter_sql::{
    bucket_timestamps_to_heatmap, build_where_clause, prefix_and_clause, SqlDialect,
};
use super::sensitivity::validate_identifier;
use super::sqlite_helpers::{build_sqlite_order, sqlite_row_to_json};
use super::types::{
    BooleanStats, BreakdownSlice, ColumnSchema, HeatmapCell, NumericStats, PageResult, QueryFilter,
    QuerySpec, SeriesPoint, SeriesResult,
};

const TIMEOUT: Duration = Duration::from_secs(8);

pub(crate) async fn run_sqlite_query(
    pool: &SqlitePool,
    spec: &QuerySpec,
    visible_cols: &[ColumnSchema],
) -> Result<PageResult, String> {
    let table = validate_identifier(&spec.table)?;
    let where_sql = build_where_clause(
        SqlDialect::Sqlite,
        &spec.filters,
        spec.search.as_deref(),
        visible_cols,
    )?;
    let select_list = visible_cols
        .iter()
        .map(|c| format!("\"{}\"", c.name))
        .collect::<Vec<_>>()
        .join(", ");

    let order_clause = build_sqlite_order(spec, visible_cols);
    let limit = i64::from(spec.page_size.clamp(1, 100));
    let offset = i64::from(spec.page.saturating_sub(1)) * limit;
    let p_limit = format!("?{}", where_sql.binds.len() + 1);
    let p_offset = format!("?{}", where_sql.binds.len() + 2);

    let sql = format!(
        "SELECT {select_list} FROM \"{table}\"{}{order_clause} LIMIT {p_limit} OFFSET {p_offset}",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let rows = tokio::time::timeout(TIMEOUT, query.bind(limit).bind(offset).fetch_all(pool))
        .await
        .map_err(|_| "Timeout requête SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur requête SQLite : {e}"))?;

    let total_estimate = run_sqlite_count_where(pool, table, &spec.filters, spec.search.as_deref(), visible_cols)
        .await
        .unwrap_or(rows.len() as i64);

    let mapped = rows.into_iter().map(|r| sqlite_row_to_json(&r, visible_cols)).collect();
    Ok(PageResult {
        table: table.to_string(),
        columns: visible_cols.to_vec(),
        rows: mapped,
        total_estimate,
        page: spec.page.max(1),
        page_size: limit as u32,
    })
}

async fn run_sqlite_count_where(
    pool: &SqlitePool,
    table: &str,
    filters: &[QueryFilter],
    search: Option<&str>,
    cols: &[ColumnSchema],
) -> Result<i64, String> {
    let where_sql = build_where_clause(SqlDialect::Sqlite, filters, search, cols)?;
    let sql = format!("SELECT COUNT(*) AS cnt FROM \"{table}\"{}", where_sql.clause);
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout comptage SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur comptage SQLite : {e}"))?;
    Ok(row.try_get::<i64, _>("cnt").unwrap_or(0))
}

pub(crate) async fn sqlite_count(
    pool: &SqlitePool,
    table: &str,
    filters: &[QueryFilter],
) -> Result<i64, String> {
    let valid_table = validate_identifier(table)?;
    run_sqlite_count_where(pool, valid_table, filters, None, &[]).await
}

pub(crate) async fn sqlite_series_where(
    pool: &SqlitePool,
    table: &str,
    date_col: &str,
    days: u32,
    filters: &[QueryFilter],
) -> Result<SeriesResult, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(date_col)?;
    let where_sql = build_where_clause(SqlDialect::Sqlite, filters, None, &[])?;
    let p_days = format!("?{}", where_sql.binds.len() + 1);
    let date_cond = format!("\"{valid_col}\" IS NOT NULL AND \"{valid_col}\" >= date('now', {p_days})");
    let full_where = prefix_and_clause(&where_sql, &date_cond);
    let sql = format!(
        "SELECT substr(\"{valid_col}\", 1, 10) AS bucket, COUNT(*) AS cnt
         FROM \"{valid_table}\"{full_where} GROUP BY bucket ORDER BY bucket ASC"
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let span = format!("-{} days", days.clamp(7, 180));
    let rows = tokio::time::timeout(TIMEOUT, query.bind(span).fetch_all(pool))
        .await
        .map_err(|_| "Timeout série SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur série SQLite : {e}"))?;

    let points = rows
        .into_iter()
        .filter_map(|r| {
            Some(SeriesPoint {
                bucket: r.try_get("bucket").ok()?,
                value: r.try_get("cnt").unwrap_or(0),
            })
        })
        .collect();
    Ok(SeriesResult { name: valid_table.to_string(), points })
}

pub(crate) async fn sqlite_breakdown_where(
    pool: &SqlitePool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<Vec<BreakdownSlice>, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Sqlite, filters, None, &[])?;
    let sql = format!(
        "SELECT COALESCE(NULLIF(TRIM(CAST(\"{valid_col}\" AS TEXT)), ''), 'Non défini') AS label, COUNT(*) AS cnt
         FROM \"{valid_table}\"{} GROUP BY label ORDER BY cnt DESC LIMIT 10",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let rows = tokio::time::timeout(TIMEOUT, query.fetch_all(pool))
        .await
        .map_err(|_| "Timeout répartition SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur répartition SQLite : {e}"))?;

    Ok(rows
        .into_iter()
        .map(|r| BreakdownSlice {
            label: r.try_get::<String, _>("label").unwrap_or_else(|_| "—".into()),
            value: r.try_get::<i64, _>("cnt").unwrap_or(0),
        })
        .collect())
}

pub(crate) async fn sqlite_numeric_stats(
    pool: &SqlitePool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<NumericStats, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Sqlite, filters, None, &[])?;
    let full_where = prefix_and_clause(&where_sql, &format!("\"{valid_col}\" IS NOT NULL"));
    let sql = format!(
        "SELECT COALESCE(SUM(CAST(\"{valid_col}\" AS REAL)), 0.0) AS s,
                COALESCE(AVG(CAST(\"{valid_col}\" AS REAL)), 0.0) AS a,
                COALESCE(MIN(CAST(\"{valid_col}\" AS REAL)), 0.0) AS mn,
                COALESCE(MAX(CAST(\"{valid_col}\" AS REAL)), 0.0) AS mx,
                COUNT(*) AS cnt
         FROM \"{valid_table}\"{full_where}"
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout stats numériques SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur stats numériques SQLite : {e}"))?;

    Ok(NumericStats {
        sum: row.try_get("s").unwrap_or(0.0),
        avg: row.try_get("a").unwrap_or(0.0),
        min: row.try_get("mn").unwrap_or(0.0),
        max: row.try_get("mx").unwrap_or(0.0),
        count: row.try_get("cnt").unwrap_or(0),
    })
}

pub(crate) async fn sqlite_boolean_stats(
    pool: &SqlitePool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<BooleanStats, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Sqlite, filters, None, &[])?;
    let sql = format!(
        "SELECT COALESCE(SUM(CASE WHEN \"{valid_col}\" = 1 OR LOWER(CAST(\"{valid_col}\" AS TEXT)) = 'true' THEN 1 ELSE 0 END), 0) AS tc,
                COALESCE(SUM(CASE WHEN \"{valid_col}\" = 0 OR LOWER(CAST(\"{valid_col}\" AS TEXT)) = 'false' THEN 1 ELSE 0 END), 0) AS fc
         FROM \"{valid_table}\"{}",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout stats booléennes SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur stats booléennes SQLite : {e}"))?;
    let true_count = row.try_get::<i64, _>("tc").unwrap_or(0);
    let false_count = row.try_get::<i64, _>("fc").unwrap_or(0);
    Ok(BooleanStats {
        true_count,
        false_count,
        total: true_count + false_count,
    })
}

pub(crate) async fn sqlite_heatmap(
    pool: &SqlitePool,
    table: &str,
    date_col: &str,
    days: u32,
) -> Result<Vec<HeatmapCell>, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(date_col)?;
    let span = format!("-{} days", days.clamp(7, 180));
    let sql = format!(
        "SELECT CAST(\"{valid_col}\" AS TEXT) AS ts FROM \"{valid_table}\"
         WHERE \"{valid_col}\" IS NOT NULL AND \"{valid_col}\" >= date('now', ?1)
         LIMIT 5000"
    );
    let rows = tokio::time::timeout(TIMEOUT, sqlx::query(&sql).bind(span).fetch_all(pool))
        .await
        .map_err(|_| "Timeout heatmap SQLite (8 s)".to_string())?
        .map_err(|e| format!("Erreur heatmap SQLite : {e}"))?;

    let stamps: Vec<String> = rows
        .into_iter()
        .filter_map(|r| r.try_get::<Option<String>, _>("ts").ok().flatten())
        .collect();
    Ok(bucket_timestamps_to_heatmap(stamps.iter().map(String::as_str)))
}
