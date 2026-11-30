use serde_json::{Map, Value};
use sqlx::postgres::PgRow;
use sqlx::Row;

use super::sensitivity::sanitize_cell_value;
use super::types::{ColumnSchema, QuerySpec};

pub(crate) fn pg_projection_expr(col: &ColumnSchema) -> String {
    let dt = col.data_type.to_ascii_lowercase();
    if matches!(
        dt.as_str(),
        "boolean" | "smallint" | "integer" | "bigint" | "real" | "double precision"
    ) {
        return format!("\"{}\"", col.name);
    }
    format!("\"{}\"::text AS \"{}\"", col.name, col.name)
}

pub(crate) fn build_pg_order(spec: &QuerySpec, cols: &[ColumnSchema]) -> String {
    let Some(sort_col) = spec.sort_by.as_deref() else {
        return String::new();
    };
    if !cols.iter().any(|c| c.name == sort_col) {
        return String::new();
    }
    let dir = if spec.sort_dir.as_deref() == Some("desc") {
        "DESC"
    } else {
        "ASC"
    };
    format!(" ORDER BY \"{sort_col}\" {dir}")
}

pub(crate) fn pg_row_to_json(row: &PgRow, cols: &[ColumnSchema]) -> Value {
    let mut map = Map::with_capacity(cols.len());
    for col in cols {
        let raw = extract_pg_value(row, col);
        map.insert(
            col.name.clone(),
            sanitize_cell_value(col.sensitivity, &col.name, raw),
        );
    }
    Value::Object(map)
}

fn extract_pg_value(row: &PgRow, col: &ColumnSchema) -> Value {
    let dt = col.data_type.to_ascii_lowercase();
    match dt.as_str() {
        "boolean" => row
            .try_get::<Option<bool>, _>(col.name.as_str())
            .ok()
            .flatten()
            .map(Value::Bool)
            .unwrap_or(Value::Null),
        "smallint" => row
            .try_get::<Option<i16>, _>(col.name.as_str())
            .ok()
            .flatten()
            .map(|v| Value::from(i64::from(v)))
            .unwrap_or(Value::Null),
        "integer" => row
            .try_get::<Option<i32>, _>(col.name.as_str())
            .ok()
            .flatten()
            .map(|v| Value::from(i64::from(v)))
            .unwrap_or(Value::Null),
        "bigint" => row
            .try_get::<Option<i64>, _>(col.name.as_str())
            .ok()
            .flatten()
            .map(Value::from)
            .unwrap_or(Value::Null),
        "real" => row
            .try_get::<Option<f32>, _>(col.name.as_str())
            .ok()
            .flatten()
            .and_then(|v| serde_json::Number::from_f64(f64::from(v)))
            .map(Value::Number)
            .unwrap_or(Value::Null),
        "double precision" => row
            .try_get::<Option<f64>, _>(col.name.as_str())
            .ok()
            .flatten()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        _ => row
            .try_get::<Option<String>, _>(col.name.as_str())
            .ok()
            .flatten()
            .map(Value::String)
            .unwrap_or(Value::Null),
    }
}
