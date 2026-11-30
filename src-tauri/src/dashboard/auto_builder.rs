use std::sync::Arc;

use chrono::Utc;

use crate::data_source::types::{ConnectionProfile, SchemaInfo};
use crate::data_source::DataSource;

use super::heuristics::{analyze_schema_heuristics, compute_series_delta_percent};
use super::profile_builder::format_metric_value;
use super::types::{
    AreaWidgetData, BarWidgetData, BooleanWidgetData, DashboardTabSpec, DonutWidgetData,
    HeatmapWidgetData, KpiWidgetData, NumericWidgetData, ProjectDashboardSpec,
};

/// Génère automatiquement un dashboard complet par introspection pour toute base sans `profile.toml`.
pub(crate) async fn build_auto_dashboard(
    conn: &ConnectionProfile,
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    range_days: u32,
) -> ProjectDashboardSpec {
    let plan = analyze_schema_heuristics(schema, &[]);

    let mut kpis = Vec::new();
    for (idx, dc) in plan.date_cols.iter().take(4).enumerate() {
        let cnt = source.count_where(&dc.table, &[]).await.unwrap_or(dc.estimated_rows);
        let series = source.series_where(&dc.table, &dc.column, range_days, &[]).await.ok();
        let sparkline = series
            .as_ref()
            .map(|s| s.points.iter().map(|p| p.value as f64).collect())
            .unwrap_or_default();
        let delta_percent = series.as_ref().and_then(|s| compute_series_delta_percent(&s.points));

        kpis.push(KpiWidgetData {
            id: format!("auto-kpi-{idx}"),
            label: dc.table.clone(),
            formatted_value: format_metric_value(cnt as f64, None),
            raw_value: cnt as f64,
            unit: None,
            delta_percent,
            period_label: format!("colonne {}", dc.column),
            tone: "accent".into(),
            sparkline,
            target_table: dc.table.clone(),
            filter: None,
        });
    }

    let mut area_series = Vec::new();
    for dc in plan.date_cols.iter().take(2) {
        if let Ok(mut s) = source.series_where(&dc.table, &dc.column, range_days, &[]).await {
            s.name = dc.table.clone();
            if !s.points.is_empty() {
                area_series.push(s);
            }
        }
    }
    let area_charts = if area_series.is_empty() {
        Vec::new()
    } else {
        vec![AreaWidgetData {
            id: "auto-area-0".into(),
            title: "Activité quotidienne détectée".into(),
            subtitle: format!("Colonnes horodatées sur {range_days} jours"),
            series: area_series,
        }]
    };

    let mut donuts = Vec::new();
    let mut bar_charts = Vec::new();
    for (idx, cat) in plan.category_cols.iter().enumerate() {
        let Ok(slices) = source.breakdown_where(&cat.table, &cat.column, &[]).await else {
            continue;
        };
        if slices.is_empty() {
            continue;
        }
        if cat.is_enum_or_status && slices.len() <= 8 && donuts.len() < 2 {
            donuts.push(DonutWidgetData {
                id: format!("auto-donut-{idx}"),
                title: format!("{} · {}", cat.table, cat.column),
                subtitle: "Répartition par valeur détectée".into(),
                center_label: cat.table.clone(),
                target_table: cat.table.clone(),
                filter_column: cat.column.clone(),
                slices,
            });
        } else if bar_charts.len() < 2 {
            bar_charts.push(BarWidgetData {
                id: format!("auto-bar-{idx}"),
                title: format!("Top {} · {}", cat.table, cat.column),
                subtitle: "Valeurs les plus fréquentes".into(),
                unit: "lignes".into(),
                target_table: cat.table.clone(),
                slices,
            });
        }
    }

    let mut heatmaps = Vec::new();
    if let Some(first_date) = plan.date_cols.first() {
        if let Ok(cells) = source
            .weekday_hour_heatmap(&first_date.table, &first_date.column, range_days)
            .await
        {
            if !cells.is_empty() {
                heatmaps.push(HeatmapWidgetData {
                    id: "auto-heatmap-0".into(),
                    title: format!("Activité horaire · {}", first_date.table),
                    subtitle: "Jour de semaine × heure".into(),
                    cells,
                });
            }
        }
    }

    let mut numeric_widgets = Vec::new();
    for (idx, num) in plan.numeric_cols.iter().take(4).enumerate() {
        if let Ok(stats) = source.numeric_stats(&num.table, &num.column, &[]).await {
            numeric_widgets.push(NumericWidgetData {
                id: format!("auto-num-{idx}"),
                title: format!("{} · {}", num.table, num.column),
                table: num.table.clone(),
                column: num.column.clone(),
                unit: None,
                stats,
            });
        }
    }

    let mut boolean_widgets = Vec::new();
    for (idx, b) in plan.bool_cols.iter().take(4).enumerate() {
        if let Ok(stats) = source.boolean_stats(&b.table, &b.column, &[]).await {
            if stats.total > 0 {
                boolean_widgets.push(BooleanWidgetData {
                    id: format!("auto-bool-{idx}"),
                    title: format!("{} · {}", b.table, b.column),
                    table: b.table.clone(),
                    column: b.column.clone(),
                    stats,
                });
            }
        }
    }

    let table_names: Vec<String> = schema.tables.iter().map(|t| t.name.clone()).collect();

    ProjectDashboardSpec {
        connection_id: conn.id.clone(),
        connection_name: conn.name.clone(),
        profile_id: None,
        profile_name: None,
        currency: "EUR".into(),
        range_days,
        tabs: vec![DashboardTabSpec {
            id: "overview".into(),
            label: "Vue d'ensemble".into(),
            tables: Vec::new(),
        }],
        kpis,
        area_charts,
        donuts,
        bar_charts,
        heatmaps,
        funnels: Vec::new(),
        numeric_widgets,
        boolean_widgets,
        attention_items: Vec::new(),
        visible_tables: table_names,
        generated_at: Utc::now().to_rfc3339(),
    }
}
