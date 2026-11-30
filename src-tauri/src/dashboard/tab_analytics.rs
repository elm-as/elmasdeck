use std::sync::Arc;

use chrono::Utc;

use crate::data_source::types::{
    ConnectionProfile, QueryFilter, SchemaInfo, TableSchema,
};
use crate::data_source::DataSource;

use super::daloamarket_tabs::{
    build_feedback_widgets, build_finances_widgets, build_moderation_widgets, build_orders_widgets,
};
use super::profile::ProjectProfileConfig;
use super::profile_builder::{build_profile_filters, find_table, format_metric_value};
use super::types::{
    BarWidgetData, DonutWidgetData, ProjectTabAnalytics, TabKpiItem,
};

/// Construit les KPIs et graphes spécialisés pour un sous-onglet métier donné.
pub(crate) async fn build_project_tab_analytics(
    conn: &ConnectionProfile,
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
    tab_id: &str,
) -> ProjectTabAnalytics {
    let tab_cfg = profile.and_then(|p| p.tabs.iter().find(|t| t.id == tab_id));
    let tab_label = tab_cfg
        .map(|t| t.label.clone())
        .unwrap_or_else(|| tab_id.to_string());
    let tables = resolve_tab_tables(schema, tab_cfg.map(|t| t.tables.as_slice()), tab_id);

    let (kpis, donuts, bar_charts) = match tab_id {
        "finances" => build_finances_widgets(source, schema, profile).await,
        "feedback" => build_feedback_widgets(source, schema, profile).await,
        "orders" => build_orders_widgets(source, schema, profile).await,
        "moderation" => build_moderation_widgets(source, schema, profile).await,
        _ => build_generic_tab_widgets(source, schema, profile, &tables).await,
    };

    ProjectTabAnalytics {
        connection_id: conn.id.clone(),
        tab_id: tab_id.to_string(),
        tab_label,
        kpis,
        donuts,
        bar_charts,
        tables,
        generated_at: Utc::now().to_rfc3339(),
    }
}

fn resolve_tab_tables(
    schema: &SchemaInfo,
    configured: Option<&[String]>,
    tab_id: &str,
) -> Vec<String> {
    if let Some(list) = configured {
        let existing: Vec<String> = list
            .iter()
            .filter(|name| find_table(schema, name).is_some())
            .cloned()
            .collect();
        if !existing.is_empty() {
            return existing;
        }
        return list.to_vec();
    }
    if find_table(schema, tab_id).is_some() {
        return vec![tab_id.to_string()];
    }
    Vec::new()
}

pub(crate) fn tab_filters(
    tbl: &TableSchema,
    profile: Option<&ProjectProfileConfig>,
    extra: Option<QueryFilter>,
) -> Vec<QueryFilter> {
    match profile {
        Some(cfg) => build_profile_filters(tbl, cfg, extra),
        None => extra
            .into_iter()
            .filter(|f| tbl.columns.iter().any(|c| c.name == f.column))
            .collect(),
    }
}

pub(crate) fn find_first_col<'a>(tbl: &'a TableSchema, candidates: &[&'a str]) -> Option<&'a str> {
    candidates
        .iter()
        .find(|cand| tbl.columns.iter().any(|c| c.name == **cand))
        .copied()
}

pub(crate) async fn safe_count(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
    table: &str,
    extra: Option<QueryFilter>,
) -> i64 {
    let Some(tbl) = find_table(schema, table) else { return 0 };
    let filters = tab_filters(tbl, profile, extra);
    source.count_where(table, &filters).await.unwrap_or(0)
}

pub(crate) async fn safe_sum(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
    table: &str,
    col: &str,
) -> f64 {
    let Some(tbl) = find_table(schema, table) else { return 0.0 };
    if !tbl.columns.iter().any(|c| c.name == col) {
        return 0.0;
    }
    let filters = tab_filters(tbl, profile, None);
    source.numeric_stats(table, col, &filters).await.map(|s| s.sum).unwrap_or(0.0)
}

pub(crate) async fn safe_donut(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
    meta: (&str, &str, &str, &str),
) -> Option<DonutWidgetData> {
    let (id, title, table, col) = meta;
    let tbl = find_table(schema, table)?;
    if !tbl.columns.iter().any(|c| c.name == col) {
        return None;
    }
    let filters = tab_filters(tbl, profile, None);
    let slices = source.breakdown_where(table, col, &filters).await.ok()?;
    Some(DonutWidgetData {
        id: id.into(),
        title: title.into(),
        subtitle: format!("Table {table} · colonne {col}"),
        center_label: "Total".into(),
        target_table: table.into(),
        filter_column: col.into(),
        slices,
    })
}

async fn build_generic_tab_widgets(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
    tables: &[String],
) -> (Vec<TabKpiItem>, Vec<DonutWidgetData>, Vec<BarWidgetData>) {
    let mut kpis = Vec::new();
    let mut donuts = Vec::new();
    let mut bars = Vec::new();

    for (idx, tbl_name) in tables.iter().take(4).enumerate() {
        let cnt = safe_count(source, schema, profile, tbl_name, None).await;
        kpis.push(TabKpiItem {
            id: format!("tab-kpi-{idx}"),
            label: tbl_name.clone(),
            formatted_value: format_metric_value(cnt as f64, None),
            raw_value: cnt as f64,
            tone: "accent".into(),
            target_table: tbl_name.clone(),
            filter: None,
        });
    }

    if let Some(primary) = tables.first().and_then(|n| find_table(schema, n)) {
        if let Some(col) = find_first_col(primary, &["status", "role", "verification_status", "category"]) {
            if let Some(d) = safe_donut(source, schema, profile, ("gen-donut", "Répartition principale", &primary.name, col)).await {
                donuts.push(d);
            }
        }
        if let Some(col) = find_first_col(primary, &["district", "category"]) {
            let filters = tab_filters(primary, profile, None);
            if let Ok(slices) = source.breakdown_where(&primary.name, col, &filters).await {
                if !slices.is_empty() {
                    bars.push(BarWidgetData {
                        id: "gen-bar".into(),
                        title: format!("Top {col}"),
                        subtitle: primary.name.clone(),
                        unit: "lignes".into(),
                        target_table: primary.name.clone(),
                        slices,
                    });
                }
            }
        }
    }

    (kpis, donuts, bars)
}
