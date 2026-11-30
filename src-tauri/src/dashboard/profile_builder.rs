use std::sync::Arc;

use chrono::Utc;

use crate::data_source::types::{
    ConnectionProfile, QueryFilter, SchemaInfo, TableSchema,
};
use crate::data_source::DataSource;

use super::heuristics::{build_table_exclusions, compute_series_delta_percent};
use super::profile::{ProfileKpiConfig, ProjectProfileConfig};
use super::profile_charts::{
    collect_profile_areas, collect_profile_bars, collect_profile_donuts,
    collect_profile_funnels, collect_profile_heatmaps,
};
use super::types::{
    AttentionItem, DashboardTabSpec, KpiWidgetData, ProjectDashboardSpec,
};

pub(crate) fn format_metric_value(val: f64, unit: Option<&str>) -> String {
    let rounded = val.round() as i64;
    let abs_digits = rounded.abs().to_string();
    let mut grouped = String::with_capacity(abs_digits.len() + 4);
    for (idx, ch) in abs_digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(' ');
        }
        grouped.push(ch);
    }
    let formatted: String = grouped.chars().rev().collect();
    let signed = if rounded < 0 { format!("-{formatted}") } else { formatted };
    match unit {
        Some("FCFA") => format!("{signed} F"),
        Some(u) if !u.is_empty() => format!("{signed} {u}"),
        _ => signed,
    }
}

pub(crate) fn find_table<'a>(schema: &'a SchemaInfo, name: &str) -> Option<&'a TableSchema> {
    schema.tables.iter().find(|t| t.name == name)
}

pub(crate) fn build_profile_filters(
    table: &TableSchema,
    profile: &ProjectProfileConfig,
    extra: Option<QueryFilter>,
) -> Vec<QueryFilter> {
    let mut filters = build_table_exclusions(
        table,
        &profile.exclude_test_columns,
        profile.exclude_deleted_column.as_deref(),
    );
    if let Some(f) = extra {
        if table.columns.iter().any(|c| c.name == f.column) {
            filters.push(f);
        }
    }
    filters
}

fn make_rule_filter(col: Option<&String>, op: Option<&String>, val: Option<&String>) -> Option<QueryFilter> {
    let column = col?.clone();
    Some(QueryFilter {
        column,
        op: op.cloned().unwrap_or_else(|| "eq".into()),
        value: val.cloned().unwrap_or_default(),
    })
}

async fn collect_attention_items(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
) -> (Vec<AttentionItem>, i64) {
    let mut items = Vec::new();
    let mut total = 0_i64;
    for rule in &profile.attention_rules {
        let Some(tbl) = find_table(schema, &rule.table) else { continue };
        let extra = make_rule_filter(rule.filter_col.as_ref(), rule.filter_op.as_ref(), rule.filter_val.as_ref());
        let query_filters = build_profile_filters(tbl, profile, extra.clone());
        let count = source.count_where(&rule.table, &query_filters).await.unwrap_or(0);
        total += count;
        items.push(AttentionItem {
            id: rule.id.clone(),
            label: rule.label.clone(),
            table: rule.table.clone(),
            count,
            severity: rule.severity.clone(),
            filter: extra,
        });
    }
    items.sort_by(|a, b| b.count.cmp(&a.count));
    (items, total)
}

async fn build_single_kpi(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
    cfg: &ProfileKpiConfig,
    range_days: u32,
    attention_total: i64,
) -> Option<KpiWidgetData> {
    if cfg.metric == "attention_total" {
        return Some(KpiWidgetData {
            id: cfg.id.clone(),
            label: cfg.label.clone(),
            formatted_value: format_metric_value(attention_total as f64, None),
            raw_value: attention_total as f64,
            unit: None,
            delta_percent: None,
            period_label: "modération & finance".into(),
            tone: if attention_total > 0 { "danger".into() } else { "ok".into() },
            sparkline: Vec::new(),
            target_table: cfg.table.clone(),
            filter: None,
        });
    }

    let tbl = find_table(schema, &cfg.table)?;
    let extra = make_rule_filter(cfg.filter_col.as_ref(), cfg.filter_op.as_ref(), cfg.filter_val.as_ref());
    let filters = build_profile_filters(tbl, profile, extra.clone());

    let (raw_value, period_label) = match cfg.metric.as_str() {
        "sum_dual" => {
            let col1 = cfg.column.as_deref().unwrap_or("amount");
            let sum1 = source.numeric_stats(&cfg.table, col1, &filters).await.map(|s| s.sum).unwrap_or(0.0);
            let mut sum2 = 0.0;
            if let (Some(t2), Some(c2)) = (cfg.secondary_table.as_deref(), cfg.secondary_col.as_deref()) {
                if let Some(tbl2) = find_table(schema, t2) {
                    let f2_extra = make_rule_filter(
                        cfg.secondary_filter_col.as_ref(),
                        None,
                        cfg.secondary_filter_val.as_ref(),
                    );
                    let f2 = build_profile_filters(tbl2, profile, f2_extra);
                    sum2 = source.numeric_stats(t2, c2, &f2).await.map(|s| s.sum).unwrap_or(0.0);
                }
            }
            (sum1 + sum2, "commissions + monétisation".into())
        }
        "daily_avg" => {
            let cnt = source.count_where(&cfg.table, &filters).await.unwrap_or(0);
            let avg = (cnt as f64 / f64::from(range_days.max(1)) * 10.0).round() / 10.0;
            (avg, format!("moy. sur {range_days} j"))
        }
        _ => {
            let cnt = source.count_where(&cfg.table, &filters).await.unwrap_or(0);
            (cnt as f64, format!("{range_days} derniers jours"))
        }
    };

    let (sparkline, delta_percent) = match cfg.date_col.as_deref() {
        Some(dc) if tbl.columns.iter().any(|c| c.name == dc) => {
            match source.series_where(&cfg.table, dc, range_days, &filters).await {
                Ok(s) => (
                    s.points.iter().map(|p| p.value as f64).collect(),
                    compute_series_delta_percent(&s.points),
                ),
                Err(_) => (Vec::new(), None),
            }
        }
        _ => (Vec::new(), None),
    };

    Some(KpiWidgetData {
        id: cfg.id.clone(),
        label: cfg.label.clone(),
        formatted_value: format_metric_value(raw_value, cfg.unit.as_deref()),
        raw_value,
        unit: cfg.unit.clone(),
        delta_percent,
        period_label,
        tone: cfg.tone.clone(),
        sparkline,
        target_table: cfg.table.clone(),
        filter: extra,
    })
}

pub(crate) async fn build_profiled_dashboard(
    conn: &ConnectionProfile,
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
    range_days: u32,
) -> ProjectDashboardSpec {
    let (attention_items, attention_total) = collect_attention_items(source, schema, profile).await;

    let mut kpis = Vec::new();
    for k in &profile.kpis {
        if let Some(widget) = build_single_kpi(source, schema, profile, k, range_days, attention_total).await {
            kpis.push(widget);
        }
    }

    let area_charts = collect_profile_areas(source, schema, profile, range_days).await;
    let donuts = collect_profile_donuts(source, schema, profile).await;
    let bar_charts = collect_profile_bars(source, schema, profile).await;
    let heatmaps = collect_profile_heatmaps(source, schema, profile, range_days).await;
    let funnels = collect_profile_funnels(source, schema, profile).await;

    let tabs: Vec<DashboardTabSpec> = profile
        .tabs
        .iter()
        .map(|t| DashboardTabSpec {
            id: t.id.clone(),
            label: t.label.clone(),
            tables: t.tables.clone(),
        })
        .collect();

    let table_names: Vec<String> = schema
        .tables
        .iter()
        .filter(|t| !profile.hidden_tables.iter().any(|h| h.eq_ignore_ascii_case(&t.name)))
        .map(|t| t.name.clone())
        .collect();

    ProjectDashboardSpec {
        connection_id: conn.id.clone(),
        connection_name: conn.name.clone(),
        profile_id: Some(profile.id.clone()),
        profile_name: Some(profile.name.clone()),
        currency: if profile.currency.is_empty() { "EUR".into() } else { profile.currency.clone() },
        range_days,
        tabs,
        kpis,
        area_charts,
        donuts,
        bar_charts,
        heatmaps,
        funnels,
        numeric_widgets: Vec::new(),
        boolean_widgets: Vec::new(),
        attention_items,
        visible_tables: table_names,
        generated_at: Utc::now().to_rfc3339(),
    }
}
