use chrono::{Datelike, Timelike};
use std::collections::BTreeMap;

use super::sensitivity::validate_identifier;
use super::types::{ColumnSchema, HeatmapCell, QueryFilter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SqlDialect {
    Sqlite,
    Postgres,
    Mysql,
}

#[derive(Debug, Clone)]
pub(crate) struct PreparedWhere {
    pub clause: String,
    pub binds: Vec<String>,
}

fn quote_col(dialect: SqlDialect, name: &str) -> String {
    match dialect {
        SqlDialect::Mysql => format!("`{name}`"),
        SqlDialect::Sqlite | SqlDialect::Postgres => format!("\"{name}\""),
    }
}

fn text_expr(dialect: SqlDialect, col: &str) -> String {
    let q = quote_col(dialect, col);
    match dialect {
        SqlDialect::Sqlite => format!("CAST({q} AS TEXT)"),
        SqlDialect::Postgres => format!("{q}::text"),
        SqlDialect::Mysql => format!("CAST({q} AS CHAR)"),
    }
}

fn placeholder(dialect: SqlDialect, idx: usize) -> String {
    match dialect {
        SqlDialect::Sqlite => format!("?{idx}"),
        SqlDialect::Postgres => format!("${idx}"),
        SqlDialect::Mysql => "?".to_string(),
    }
}

fn bool_literal_clause(
    dialect: SqlDialect,
    col: &str,
    val_lower: &str,
    negate: bool,
) -> Option<String> {
    if val_lower != "true" && val_lower != "false" {
        return None;
    }
    let q = quote_col(dialect, col);
    let txt = text_expr(dialect, col);
    let is_true = val_lower == "true";
    let num_val = if is_true { "1" } else { "0" };
    let txt_val = if is_true { "true" } else { "false" };
    let cond = format!("({q} = {num_val} OR LOWER({txt}) = '{txt_val}')");
    if negate {
        Some(format!("({q} IS NULL OR NOT {cond})"))
    } else {
        Some(cond)
    }
}

/// Construit une clause `WHERE` paramétrée et sécurisée (aucun SQL libre) pour SQLite/Postgres/MySQL.
pub(crate) fn build_where_clause(
    dialect: SqlDialect,
    filters: &[QueryFilter],
    search: Option<&str>,
    visible_cols: &[ColumnSchema],
) -> Result<PreparedWhere, String> {
    let mut parts: Vec<String> = Vec::new();
    let mut binds: Vec<String> = Vec::new();

    for filter in filters {
        let col = validate_identifier(&filter.column)?;
        let q = quote_col(dialect, col);
        let txt = text_expr(dialect, col);
        match filter.op.as_str() {
            "is_null" => parts.push(format!("{q} IS NULL")),
            "not_null" => parts.push(format!("{q} IS NOT NULL")),
            "eq" => {
                let lower = filter.value.to_ascii_lowercase();
                if let Some(clause) = bool_literal_clause(dialect, col, &lower, false) {
                    parts.push(clause);
                } else {
                    binds.push(filter.value.clone());
                    let ph = placeholder(dialect, binds.len());
                    parts.push(format!("{txt} = {ph}"));
                }
            }
            "neq" => {
                let lower = filter.value.to_ascii_lowercase();
                if let Some(clause) = bool_literal_clause(dialect, col, &lower, true) {
                    parts.push(clause);
                } else {
                    binds.push(filter.value.clone());
                    let ph = placeholder(dialect, binds.len());
                    parts.push(format!("({q} IS NULL OR {txt} <> {ph})"));
                }
            }
            "ilike" => {
                binds.push(format!("%{}%", filter.value));
                let ph = placeholder(dialect, binds.len());
                if dialect == SqlDialect::Postgres {
                    parts.push(format!("{txt} ILIKE {ph}"));
                } else {
                    parts.push(format!("LOWER({txt}) LIKE LOWER({ph})"));
                }
            }
            other => return Err(format!("Opérateur de filtre non autorisé : {other}")),
        }
    }

    if let Some(raw_q) = search.map(str::trim).filter(|s| !s.is_empty()) {
        let searchable: Vec<&ColumnSchema> = visible_cols
            .iter()
            .filter(|c| c.sensitivity == super::types::ColumnSensitivity::Public)
            .take(6)
            .collect();
        if !searchable.is_empty() {
            binds.push(format!("%{raw_q}%"));
            let ph = placeholder(dialect, binds.len());
            let or_terms: Vec<String> = searchable
                .iter()
                .map(|c| {
                    let txt = text_expr(dialect, &c.name);
                    if dialect == SqlDialect::Postgres {
                        format!("{txt} ILIKE {ph}")
                    } else {
                        format!("LOWER({txt}) LIKE LOWER({ph})")
                    }
                })
                .collect();
            parts.push(format!("({})", or_terms.join(" OR ")));
        }
    }

    let clause = if parts.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", parts.join(" AND "))
    };
    Ok(PreparedWhere { clause, binds })
}

pub(crate) fn prefix_and_clause(where_sql: &PreparedWhere, extra: &str) -> String {
    if where_sql.clause.is_empty() {
        format!(" WHERE {extra}")
    } else {
        format!("{} AND {extra}", where_sql.clause)
    }
}

/// Agrège des horodatages ISO/RFC3339 en cellules jour de semaine (0=lundi..6=dimanche) × heure.
pub(crate) fn bucket_timestamps_to_heatmap<'a, I>(timestamps: I) -> Vec<HeatmapCell>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut map: BTreeMap<(u8, u8), i64> = BTreeMap::new();
    for raw in timestamps {
        let Some((day, hour)) = parse_weekday_hour(raw) else {
            continue;
        };
        *map.entry((day, hour)).or_insert(0) += 1;
    }
    map.into_iter()
        .map(|((day, hour), value)| HeatmapCell { day, hour, value })
        .collect()
}

fn parse_weekday_hour(raw: &str) -> Option<(u8, u8)> {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(raw) {
        let day = dt.weekday().num_days_from_monday() as u8;
        let hour = dt.hour() as u8;
        return Some((day, hour));
    }
    let trimmed = raw.trim().replace(' ', "T");
    if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(&trimmed, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(&trimmed, "%Y-%m-%dT%H:%M:%S%.f"))
    {
        let day = naive.weekday().num_days_from_monday() as u8;
        let hour = naive.hour() as u8;
        return Some((day, hour));
    }
    None
}
