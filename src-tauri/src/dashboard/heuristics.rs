use crate::data_source::types::{
    ColumnSchema, ColumnSensitivity, QueryFilter, SchemaInfo, SeriesPoint, TableSchema,
};

#[derive(Debug, Clone)]
pub struct DetectedDateColumn {
    pub table: String,
    pub column: String,
    pub estimated_rows: i64,
}

#[derive(Debug, Clone)]
pub struct DetectedCategoryColumn {
    pub table: String,
    pub column: String,
    pub is_enum_or_status: bool,
}

#[derive(Debug, Clone)]
pub struct DetectedNumericColumn {
    pub table: String,
    pub column: String,
}

#[derive(Debug, Clone)]
pub struct DetectedBoolColumn {
    pub table: String,
    pub column: String,
}

#[derive(Debug, Clone, Default)]
pub struct AutoDashboardPlan {
    pub date_cols: Vec<DetectedDateColumn>,
    pub category_cols: Vec<DetectedCategoryColumn>,
    pub numeric_cols: Vec<DetectedNumericColumn>,
    pub bool_cols: Vec<DetectedBoolColumn>,
}

const MONEY_TOKENS: &[&str] = &[
    "amount", "price", "total", "fee", "commission", "revenue", "cost", "balance", "payout",
];

const STATUS_TOKENS: &[&str] = &[
    "status", "state", "type", "mode", "role", "category", "tier", "stage", "district",
];

const DATE_TOKENS: &[&str] = &["created_at", "updated_at", "ordered_at", "paid_at", "timestamp"];

/// Analyse pure d'un `SchemaInfo` introspecté pour générer les widgets automatiques d'une BD quelconque.
pub fn analyze_schema_heuristics(
    schema: &SchemaInfo,
    hidden_tables: &[String],
) -> AutoDashboardPlan {
    let mut plan = AutoDashboardPlan::default();
    let mut sorted_tables: Vec<&TableSchema> = schema
        .tables
        .iter()
        .filter(|t| !is_hidden_table(&t.name, hidden_tables))
        .collect();
    sorted_tables.sort_by(|a, b| b.estimated_rows.cmp(&a.estimated_rows));

    for table in sorted_tables {
        classify_table_columns(table, &mut plan);
    }

    plan.date_cols.truncate(6);
    plan.category_cols.truncate(4);
    plan.numeric_cols.truncate(6);
    plan.bool_cols.truncate(6);
    plan
}

fn is_hidden_table(table_name: &str, hidden: &[String]) -> bool {
    let lower = table_name.to_ascii_lowercase();
    lower.starts_with("_prisma")
        || lower.starts_with("pg_")
        || hidden.iter().any(|h| h.eq_ignore_ascii_case(table_name))
}

fn classify_table_columns(table: &TableSchema, plan: &mut AutoDashboardPlan) {
    let mut picked_date_for_table = false;
    for col in &table.columns {
        if col.sensitivity != ColumnSensitivity::Public || col.is_primary_key {
            continue;
        }
        if !picked_date_for_table && is_timestamp_column(col) {
            plan.date_cols.push(DetectedDateColumn {
                table: table.name.clone(),
                column: col.name.clone(),
                estimated_rows: table.estimated_rows,
            });
            picked_date_for_table = true;
            continue;
        }
        if is_boolean_column(col) && !is_internal_bool(&col.name) {
            plan.bool_cols.push(DetectedBoolColumn {
                table: table.name.clone(),
                column: col.name.clone(),
            });
            continue;
        }
        if is_financial_numeric_column(col) {
            plan.numeric_cols.push(DetectedNumericColumn {
                table: table.name.clone(),
                column: col.name.clone(),
            });
            continue;
        }
        if is_categorical_column(col) {
            plan.category_cols.push(DetectedCategoryColumn {
                table: table.name.clone(),
                column: col.name.clone(),
                is_enum_or_status: !col.enum_values.is_empty()
                    || col.name.contains("status")
                    || col.name.contains("state")
                    || col.name.contains("mode"),
            });
        }
    }
}

pub fn is_timestamp_column(col: &ColumnSchema) -> bool {
    let dt = col.data_type.to_ascii_lowercase();
    let name = col.name.to_ascii_lowercase();
    dt.contains("timestamp")
        || dt.contains("date")
        || DATE_TOKENS.iter().any(|t| name == *t)
        || name.ends_with("_at")
}

pub fn is_boolean_column(col: &ColumnSchema) -> bool {
    let dt = col.data_type.to_ascii_lowercase();
    let name = col.name.to_ascii_lowercase();
    dt.contains("bool") || name.starts_with("is_") || name.starts_with("has_")
}

fn is_internal_bool(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("test") || lower == "is_deleted"
}

pub fn is_financial_numeric_column(col: &ColumnSchema) -> bool {
    let dt = col.data_type.to_ascii_lowercase();
    let is_num = dt.contains("int")
        || dt.contains("numeric")
        || dt.contains("decimal")
        || dt.contains("real")
        || dt.contains("double")
        || dt.contains("float");
    is_num && has_currency_hint(&col.name)
}

fn has_currency_hint(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !lower.ends_with("_id") && MONEY_TOKENS.iter().any(|t| lower.contains(t))
}

pub fn is_categorical_column(col: &ColumnSchema) -> bool {
    if !col.enum_values.is_empty() {
        return true;
    }
    let dt = col.data_type.to_ascii_lowercase();
    let is_text = dt.contains("char") || dt.contains("text") || dt == "user-defined";
    if !is_text {
        return false;
    }
    let lower = col.name.to_ascii_lowercase();
    STATUS_TOKENS.iter().any(|t| lower.contains(t))
}

/// Construit les filtres d'exclusion par défaut (`is_test_user = false`, `deleted_at IS NULL`) si présents sur la table.
pub fn build_table_exclusions(
    table: &TableSchema,
    test_cols: &[String],
    deleted_col: Option<&str>,
) -> Vec<QueryFilter> {
    let mut filters = Vec::new();
    for tc in test_cols {
        if table.columns.iter().any(|c| c.name == *tc) {
            filters.push(QueryFilter {
                column: tc.clone(),
                op: "eq".into(),
                value: "false".into(),
            });
        }
    }
    if let Some(del) = deleted_col {
        if table.columns.iter().any(|c| c.name == del) {
            filters.push(QueryFilter {
                column: del.into(),
                op: "is_null".into(),
                value: String::new(),
            });
        }
    }
    filters
}

/// Calcule le delta en pourcentage entre la moitié récente et la moitié précédente d'une série quotidienne.
pub fn compute_series_delta_percent(points: &[SeriesPoint]) -> Option<f64> {
    if points.len() < 4 {
        return None;
    }
    let mid = points.len() / 2;
    let prev: i64 = points[..mid].iter().map(|p| p.value).sum();
    let curr: i64 = points[mid..].iter().map(|p| p.value).sum();
    if prev == 0 {
        return if curr > 0 { Some(100.0) } else { Some(0.0) };
    }
    let pct = ((curr - prev) as f64 / prev as f64) * 100.0;
    Some((pct * 10.0).round() / 10.0)
}
