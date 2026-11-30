use std::time::Duration;

use sqlx::{MySqlPool, Row};

use super::filter_sql::{build_where_clause, prefix_and_clause, SqlDialect};
use super::sensitivity::validate_identifier;
use super::types::{
    BooleanStats, BreakdownSlice, ColumnSchema, HeatmapCell, NumericStats, QueryFilter,
    SeriesPoint, SeriesResult,
};

const TIMEOUT: Duration = Duration::from_secs(8);

pub(crate) async fn mysql_count_where(
    pool: &MySqlPool,
    table: &str,
    filters: &[QueryFilter],
    search: Option<&str>,
    cols: &[ColumnSchema],
) -> Result<i64, String> {
    let valid_table = validate_identifier(table)?;
    let where_sql = build_where_clause(SqlDialect::Mysql, filters, search, cols)?;
    let sql = format!("SELECT COUNT(*) AS cnt FROM `{valid_table}`{}", where_sql.clause);
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout comptage MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur comptage MySQL : {e}"))?;
    Ok(row.try_get::<i64, _>("cnt").unwrap_or(0))
}

pub(crate) async fn mysql_series_where(
    pool: &MySqlPool,
    table: &str,
    date_col: &str,
    days: u32,
    filters: &[QueryFilter],
) -> Result<SeriesResult, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(date_col)?;
    let where_sql = build_where_clause(SqlDialect::Mysql, filters, None, &[])?;
    let full_where = prefix_and_clause(
        &where_sql,
        &format!("`{valid_col}` >= DATE_SUB(NOW(), INTERVAL ? DAY)"),
    );
    let sql = format!(
        "SELECT DATE_FORMAT(`{valid_col}`, '%Y-%m-%d') AS bucket, COUNT(*) AS cnt
         FROM `{valid_table}`{full_where} GROUP BY 1 ORDER BY 1 ASC"
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let span = i32::try_from(days.clamp(7, 180)).unwrap_or(30);
    let rows = tokio::time::timeout(TIMEOUT, query.bind(span).fetch_all(pool))
        .await
        .map_err(|_| "Timeout série MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur série MySQL : {e}"))?;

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

pub(crate) async fn mysql_breakdown_where(
    pool: &MySqlPool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<Vec<BreakdownSlice>, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Mysql, filters, None, &[])?;
    let sql = format!(
        "SELECT COALESCE(NULLIF(TRIM(CAST(`{valid_col}` AS CHAR)), ''), 'Non défini') AS label,
                COUNT(*) AS cnt
         FROM `{valid_table}`{} GROUP BY 1 ORDER BY 2 DESC LIMIT 10",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let rows = tokio::time::timeout(TIMEOUT, query.fetch_all(pool))
        .await
        .map_err(|_| "Timeout breakdown MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur breakdown MySQL : {e}"))?;

    Ok(rows
        .into_iter()
        .map(|r| BreakdownSlice {
            label: r.try_get::<String, _>("label").unwrap_or_else(|_| "—".into()),
            value: r.try_get::<i64, _>("cnt").unwrap_or(0),
        })
        .collect())
}

pub(crate) async fn mysql_numeric_stats(
    pool: &MySqlPool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<NumericStats, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Mysql, filters, None, &[])?;
    let full_where = prefix_and_clause(&where_sql, &format!("`{valid_col}` IS NOT NULL"));
    let sql = format!(
        "SELECT COALESCE(SUM(CAST(`{valid_col}` AS DOUBLE)), 0.0) AS s,
                COALESCE(AVG(CAST(`{valid_col}` AS DOUBLE)), 0.0) AS a,
                COALESCE(MIN(CAST(`{valid_col}` AS DOUBLE)), 0.0) AS mn,
                COALESCE(MAX(CAST(`{valid_col}` AS DOUBLE)), 0.0) AS mx,
                COUNT(*) AS cnt
         FROM `{valid_table}`{full_where}"
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout stats numériques MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur stats numériques MySQL : {e}"))?;

    Ok(NumericStats {
        sum: row.try_get("s").unwrap_or(0.0),
        avg: row.try_get("a").unwrap_or(0.0),
        min: row.try_get("mn").unwrap_or(0.0),
        max: row.try_get("mx").unwrap_or(0.0),
        count: row.try_get("cnt").unwrap_or(0),
    })
}

pub(crate) async fn mysql_boolean_stats(
    pool: &MySqlPool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<BooleanStats, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Mysql, filters, None, &[])?;
    let sql = format!(
        "SELECT COALESCE(SUM(CASE WHEN `{valid_col}` = 1 THEN 1 ELSE 0 END), 0) AS tc,
                COALESCE(SUM(CASE WHEN `{valid_col}` = 0 THEN 1 ELSE 0 END), 0) AS fc
         FROM `{valid_table}`{}",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout stats booléennes MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur stats booléennes MySQL : {e}"))?;
    let true_count = row.try_get::<i64, _>("tc").unwrap_or(0);
    let false_count = row.try_get::<i64, _>("fc").unwrap_or(0);
    Ok(BooleanStats {
        true_count,
        false_count,
        total: true_count + false_count,
    })
}

pub(crate) async fn mysql_heatmap(
    pool: &MySqlPool,
    table: &str,
    date_col: &str,
    days: u32,
) -> Result<Vec<HeatmapCell>, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(date_col)?;
    let span = i32::try_from(days.clamp(7, 180)).unwrap_or(30);
    let sql = format!(
        "SELECT WEEKDAY(`{valid_col}`) AS dow, HOUR(`{valid_col}`) AS hr, COUNT(*) AS cnt
         FROM `{valid_table}`
         WHERE `{valid_col}` >= DATE_SUB(NOW(), INTERVAL ? DAY)
         GROUP BY 1, 2"
    );
    let rows = tokio::time::timeout(TIMEOUT, sqlx::query(&sql).bind(span).fetch_all(pool))
        .await
        .map_err(|_| "Timeout heatmap MySQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur heatmap MySQL : {e}"))?;

    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let day = u8::try_from(r.try_get::<i64, _>("dow").ok()?).ok()?;
            let hour = u8::try_from(r.try_get::<i64, _>("hr").ok()?).ok()?;
            let value = r.try_get::<i64, _>("cnt").unwrap_or(0);
            Some(HeatmapCell { day, hour, value })
        })
        .collect())
}
