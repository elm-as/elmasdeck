use std::collections::HashMap;

use serde_json::{Map, Value};

use super::sensitivity::{classify_column_sensitivity, sanitize_cell_value, validate_identifier};
use super::types::{BooleanStats, BreakdownSlice, ColumnSchema, ColumnSensitivity, NumericStats, QueryFilter, SeriesPoint};

pub(crate) fn parse_openapi_columns(table: &str, def: &Value) -> Vec<ColumnSchema> {
    let required: Vec<&str> = def
        .get("required")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();

    let Some(props) = def.get("properties").and_then(Value::as_object) else {
        return Vec::new();
    };

    props
        .iter()
        .filter(|(name, _)| validate_identifier(name).is_ok())
        .map(|(name, prop)| {
            let fmt = prop.get("format").and_then(Value::as_str).unwrap_or("");
            let typ = prop.get("type").and_then(Value::as_str).unwrap_or("text");
            let desc = prop.get("description").and_then(Value::as_str).unwrap_or("");
            let enum_values = prop
                .get("enum")
                .and_then(Value::as_array)
                .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default();

            ColumnSchema {
                sensitivity: classify_column_sensitivity(table, name),
                name: name.clone(),
                data_type: if fmt.is_empty() {
                    typ.to_string()
                } else {
                    fmt.to_string()
                },
                nullable: !required.contains(&name.as_str()),
                is_primary_key: desc.contains("<pk/>") || name == "id",
                foreign_key: None,
                enum_values,
            }
        })
        .collect()
}

pub(crate) fn sanitize_rest_row(row: Value, cols: &[ColumnSchema]) -> Value {
    let Value::Object(src) = row else {
        return Value::Object(Map::new());
    };
    let mut out = Map::with_capacity(cols.len());
    for col in cols {
        let raw = src.get(&col.name).cloned().unwrap_or(Value::Null);
        out.insert(
            col.name.clone(),
            sanitize_cell_value(col.sensitivity, &col.name, raw),
        );
    }
    Value::Object(out)
}

pub(crate) fn encode_rest_filters(filters: &[QueryFilter]) -> Result<String, String> {
    let mut parts = Vec::with_capacity(filters.len());
    for filter in filters {
        let col = validate_identifier(&filter.column)?;
        let encoded_val: String = url::form_urlencoded::byte_serialize(filter.value.as_bytes()).collect();
        let part = match filter.op.as_str() {
            "eq" => format!("{col}=eq.{encoded_val}"),
            "neq" => format!("{col}=neq.{encoded_val}"),
            "is_null" => format!("{col}=is.null"),
            "not_null" => format!("{col}=not.is.null"),
            "ilike" => {
                let pat: String = url::form_urlencoded::byte_serialize(format!("*{}*", filter.value).as_bytes()).collect();
                format!("{col}=ilike.{pat}")
            }
            other => return Err(format!("Opérateur PostgREST non supporté : {other}")),
        };
        parts.push(part);
    }
    Ok(parts.join("&"))
}

pub(crate) fn encode_rest_search(search: Option<&str>, cols: &[ColumnSchema]) -> Option<String> {
    let q = search.map(str::trim).filter(|s| !s.is_empty())?;
    let terms: Vec<String> = cols
        .iter()
        .filter(|c| c.sensitivity == ColumnSensitivity::Public)
        .filter(|c| c.data_type.contains("text") || c.data_type.contains("char") || c.data_type == "string")
        .take(5)
        .map(|c| {
            let pat: String = url::form_urlencoded::byte_serialize(format!("*{q}*").as_bytes()).collect();
            format!("{}.ilike.{pat}", c.name)
        })
        .collect();
    if terms.is_empty() {
        return None;
    }
    Some(format!("or=({})", terms.join(",")))
}

pub(crate) fn compute_rest_numeric_stats(rows: &[Value], col: &str) -> NumericStats {
    let mut sum = 0.0_f64;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut count = 0_i64;
    for row in rows {
        let val = row.get(col).and_then(|v| {
            v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
        });
        let Some(num) = val else { continue };
        sum += num;
        if num < min { min = num; }
        if num > max { max = num; }
        count += 1;
    }
    if count == 0 {
        return NumericStats { sum: 0.0, avg: 0.0, min: 0.0, max: 0.0, count: 0 };
    }
    NumericStats { sum, avg: sum / count as f64, min, max, count }
}

pub(crate) fn compute_rest_boolean_stats(rows: &[Value], col: &str) -> BooleanStats {
    let mut true_count = 0_i64;
    let mut false_count = 0_i64;
    for row in rows {
        let Some(val) = row.get(col) else { continue };
        if let Some(b) = val.as_bool() {
            if b { true_count += 1; } else { false_count += 1; }
        }
    }
    BooleanStats {
        true_count,
        false_count,
        total: true_count + false_count,
    }
}

pub(crate) fn group_rest_series(rows: &[Value], col: &str) -> Vec<SeriesPoint> {
    let mut counts: HashMap<String, i64> = HashMap::new();
    for row in rows {
        let Some(ts) = row.get(col).and_then(Value::as_str) else { continue };
        let bucket = ts.get(..10).unwrap_or(ts).to_string();
        *counts.entry(bucket).or_insert(0) += 1;
    }
    let mut points: Vec<SeriesPoint> = counts
        .into_iter()
        .map(|(bucket, value)| SeriesPoint { bucket, value })
        .collect();
    points.sort_by(|a, b| a.bucket.cmp(&b.bucket));
    points
}

pub(crate) fn group_rest_breakdown(rows: &[Value], col: &str) -> Vec<BreakdownSlice> {
    let mut counts: HashMap<String, i64> = HashMap::new();
    for row in rows {
        let label = row
            .get(col)
            .and_then(|v| v.as_str().map(str::to_string).or_else(|| Some(v.to_string())))
            .unwrap_or_else(|| "Non défini".into());
        *counts.entry(label).or_insert(0) += 1;
    }
    let mut slices: Vec<BreakdownSlice> = counts
        .into_iter()
        .map(|(label, value)| BreakdownSlice { label, value })
        .collect();
    slices.sort_by(|a, b| b.value.cmp(&a.value));
    slices.truncate(10);
    slices
}
