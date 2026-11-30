use std::time::Duration;

use sqlx::{PgPool, Row};

use super::filter_sql::{build_where_clause, prefix_and_clause, SqlDialect};
use super::postgres_helpers::{build_pg_order, pg_projection_expr, pg_row_to_json};
use super::sensitivity::validate_identifier;
use super::types::{
    BooleanStats, BreakdownSlice, ColumnSchema, HeatmapCell, NumericStats, PageResult, QueryFilter,
    QuerySpec, SeriesPoint, SeriesResult,
};

const TIMEOUT: Duration = Duration::from_secs(8);

pub(crate) async fn run_pg_query(
    pool: &PgPool,
    spec: &QuerySpec,
    visible_cols: &[ColumnSchema],
) -> Result<PageResult, String> {
    let table = validate_identifier(&spec.table)?;
    let where_sql = build_where_clause(
        SqlDialect::Postgres,
        &spec.filters,
        spec.search.as_deref(),
        visible_cols,
    )?;
    let select_list = visible_cols
        .iter()
        .map(pg_projection_expr)
        .collect::<Vec<_>>()
        .join(", ");

    let order_clause = build_pg_order(spec, visible_cols);
    let limit = i64::from(spec.page_size.clamp(1, 100));
    let offset = i64::from(spec.page.saturating_sub(1)) * limit;
    let p_limit = format!("${}", where_sql.binds.len() + 1);
    let p_offset = format!("${}", where_sql.binds.len() + 2);

    let sql = format!(
        "SELECT {select_list} FROM \"public\".\"{table}\"{}{order_clause} LIMIT {p_limit} OFFSET {p_offset}",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let rows = tokio::time::timeout(TIMEOUT, query.bind(limit).bind(offset).fetch_all(pool))
        .await
        .map_err(|_| "Timeout requête PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur requête PostgreSQL : {e}"))?;

    let total_estimate = run_pg_count_where(pool, table, &spec.filters, spec.search.as_deref(), visible_cols)
        .await
        .unwrap_or(rows.len() as i64);

    let mapped = rows.into_iter().map(|r| pg_row_to_json(&r, visible_cols)).collect();
    Ok(PageResult {
        table: table.to_string(),
        columns: visible_cols.to_vec(),
        rows: mapped,
        total_estimate,
        page: spec.page.max(1),
        page_size: limit as u32,
    })
}

async fn run_pg_count_where(
    pool: &PgPool,
    table: &str,
    filters: &[QueryFilter],
    search: Option<&str>,
    cols: &[ColumnSchema],
) -> Result<i64, String> {
    let where_sql = build_where_clause(SqlDialect::Postgres, filters, search, cols)?;
    let sql = format!("SELECT COUNT(*)::bigint AS cnt FROM \"public\".\"{table}\"{}", where_sql.clause);
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout comptage PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur comptage PostgreSQL : {e}"))?;
    Ok(row.try_get::<i64, _>("cnt").unwrap_or(0))
}

pub(crate) async fn pg_count(
    pool: &PgPool,
    table: &str,
    filters: &[QueryFilter],
) -> Result<i64, String> {
    let valid_table = validate_identifier(table)?;
    run_pg_count_where(pool, valid_table, filters, None, &[]).await
}

pub(crate) async fn pg_series_where(
    pool: &PgPool,
    table: &str,
    date_col: &str,
    days: u32,
    filters: &[QueryFilter],
) -> Result<SeriesResult, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(date_col)?;
    let where_sql = build_where_clause(SqlDialect::Postgres, filters, None, &[])?;
    let p_days = format!("${}", where_sql.binds.len() + 1);
    let cond = format!("\"{valid_col}\" >= NOW() - ({p_days} * INTERVAL '1 day')");
    let full_where = prefix_and_clause(&where_sql, &cond);
    let sql = format!(
        "SELECT to_char(date_trunc('day', \"{valid_col}\"), 'YYYY-MM-DD') AS bucket,
                COUNT(*)::bigint AS cnt
         FROM \"public\".\"{valid_table}\"{full_where} GROUP BY 1 ORDER BY 1 ASC"
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let span = i32::try_from(days.clamp(7, 180)).unwrap_or(30);
    let rows = tokio::time::timeout(TIMEOUT, query.bind(span).fetch_all(pool))
        .await
        .map_err(|_| "Timeout série PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur série PostgreSQL : {e}"))?;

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

pub(crate) async fn pg_breakdown_where(
    pool: &PgPool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<Vec<BreakdownSlice>, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Postgres, filters, None, &[])?;
    let sql = format!(
        "SELECT COALESCE(NULLIF(BTRIM(\"{valid_col}\"::text), ''), 'Non défini') AS label,
                COUNT(*)::bigint AS cnt
         FROM \"public\".\"{valid_table}\"{} GROUP BY 1 ORDER BY 2 DESC LIMIT 10",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let rows = tokio::time::timeout(TIMEOUT, query.fetch_all(pool))
        .await
        .map_err(|_| "Timeout breakdown PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur breakdown PostgreSQL : {e}"))?;

    Ok(rows
        .into_iter()
        .map(|r| BreakdownSlice {
            label: r.try_get::<String, _>("label").unwrap_or_else(|_| "—".into()),
            value: r.try_get::<i64, _>("cnt").unwrap_or(0),
        })
        .collect())
}

pub(crate) async fn pg_numeric_stats(
    pool: &PgPool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<NumericStats, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Postgres, filters, None, &[])?;
    let full_where = prefix_and_clause(&where_sql, &format!("\"{valid_col}\" IS NOT NULL"));
    let sql = format!(
        "SELECT COALESCE(SUM(\"{valid_col}\"::double precision), 0.0) AS s,
                COALESCE(AVG(\"{valid_col}\"::double precision), 0.0) AS a,
                COALESCE(MIN(\"{valid_col}\"::double precision), 0.0) AS mn,
                COALESCE(MAX(\"{valid_col}\"::double precision), 0.0) AS mx,
                COUNT(*)::bigint AS cnt
         FROM \"public\".\"{valid_table}\"{full_where}"
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout stats numériques PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur stats numériques PostgreSQL : {e}"))?;

    Ok(NumericStats {
        sum: row.try_get("s").unwrap_or(0.0),
        avg: row.try_get("a").unwrap_or(0.0),
        min: row.try_get("mn").unwrap_or(0.0),
        max: row.try_get("mx").unwrap_or(0.0),
        count: row.try_get("cnt").unwrap_or(0),
    })
}

pub(crate) async fn pg_boolean_stats(
    pool: &PgPool,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<BooleanStats, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(col)?;
    let where_sql = build_where_clause(SqlDialect::Postgres, filters, None, &[])?;
    let sql = format!(
        "SELECT COALESCE(SUM(CASE WHEN \"{valid_col}\" IS TRUE THEN 1 ELSE 0 END)::bigint, 0) AS tc,
                COALESCE(SUM(CASE WHEN \"{valid_col}\" IS FALSE THEN 1 ELSE 0 END)::bigint, 0) AS fc
         FROM \"public\".\"{valid_table}\"{}",
        where_sql.clause
    );
    let mut query = sqlx::query(&sql);
    for b in &where_sql.binds {
        query = query.bind(b);
    }
    let row = tokio::time::timeout(TIMEOUT, query.fetch_one(pool))
        .await
        .map_err(|_| "Timeout stats booléennes PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur stats booléennes PostgreSQL : {e}"))?;
    let true_count = row.try_get::<i64, _>("tc").unwrap_or(0);
    let false_count = row.try_get::<i64, _>("fc").unwrap_or(0);
    Ok(BooleanStats {
        true_count,
        false_count,
        total: true_count + false_count,
    })
}

pub(crate) async fn pg_heatmap(
    pool: &PgPool,
    table: &str,
    date_col: &str,
    days: u32,
) -> Result<Vec<HeatmapCell>, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(date_col)?;
    let span = i32::try_from(days.clamp(7, 180)).unwrap_or(30);
    let sql = format!(
        "SELECT ((EXTRACT(ISODOW FROM \"{valid_col}\")::int - 1))::smallint AS dow,
                EXTRACT(HOUR FROM \"{valid_col}\")::smallint AS hr,
                COUNT(*)::bigint AS cnt
         FROM \"public\".\"{valid_table}\"
         WHERE \"{valid_col}\" >= NOW() - ($1 * INTERVAL '1 day')
         GROUP BY 1, 2"
    );
    let rows = tokio::time::timeout(TIMEOUT, sqlx::query(&sql).bind(span).fetch_all(pool))
        .await
        .map_err(|_| "Timeout heatmap PostgreSQL (8 s)".to_string())?
        .map_err(|e| format!("Erreur heatmap PostgreSQL : {e}"))?;

    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let day = u8::try_from(r.try_get::<i16, _>("dow").ok()?).ok()?;
            let hour = u8::try_from(r.try_get::<i16, _>("hr").ok()?).ok()?;
            let value = r.try_get::<i64, _>("cnt").unwrap_or(0);
            Some(HeatmapCell { day, hour, value })
        })
        .collect())
}
