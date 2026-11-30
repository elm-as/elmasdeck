use serde_json::{Map, Value};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, TypeInfo, ValueRef};

use super::sensitivity::sanitize_cell_value;
use super::types::{ColumnSchema, QuerySpec};

pub(crate) fn build_sqlite_order(spec: &QuerySpec, cols: &[ColumnSchema]) -> String {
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

pub(crate) fn sqlite_row_to_json(row: &SqliteRow, cols: &[ColumnSchema]) -> Value {
    let mut map = Map::with_capacity(cols.len());
    for (idx, col) in cols.iter().enumerate() {
        let raw = extract_sqlite_value(row, idx);
        map.insert(
            col.name.clone(),
            sanitize_cell_value(col.sensitivity, &col.name, raw),
        );
    }
    Value::Object(map)
}

fn extract_sqlite_value(row: &SqliteRow, idx: usize) -> Value {
    let Ok(val_ref) = row.try_get_raw(idx) else {
        return Value::Null;
    };
    if val_ref.is_null() {
        return Value::Null;
    }
    let type_name = val_ref.type_info().name().to_ascii_uppercase();
    if type_name == "INTEGER" {
        return row
            .try_get::<i64, _>(idx)
            .map(Value::from)
            .unwrap_or(Value::Null);
    }
    if type_name == "REAL" {
        return row
            .try_get::<f64, _>(idx)
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null);
    }
    if let Ok(s) = row.try_get::<String, _>(idx) {
        return Value::String(s);
    }
    if let Ok(i) = row.try_get::<i64, _>(idx) {
        return Value::from(i);
    }
    Value::String("<binaire>".into())
}
