use std::sync::Arc;

use crate::data_source::types::SchemaInfo;
use crate::data_source::DataSource;

use super::profile::ProjectProfileConfig;
use super::profile_builder::{build_profile_filters, find_table};
use super::types::{
    AreaWidgetData, BarWidgetData, DonutWidgetData, FunnelStepData, FunnelWidgetData,
    HeatmapWidgetData,
};

pub(crate) async fn collect_profile_areas(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
    range_days: u32,
) -> Vec<AreaWidgetData> {
    let mut out = Vec::new();
    for (idx, area) in profile.area_charts.iter().enumerate() {
        let mut series = Vec::new();
        for s_cfg in &area.series {
            let Some(tbl) = find_table(schema, &s_cfg.table) else { continue };
            let filters = build_profile_filters(tbl, profile, None);
            if let Ok(mut s) = source.series_where(&s_cfg.table, &s_cfg.date_col, range_days, &filters).await {
                s.name = s_cfg.label.clone();
                series.push(s);
            }
        }
        if !series.is_empty() {
            out.push(AreaWidgetData {
                id: format!("area-{idx}"),
                title: area.title.clone(),
                subtitle: area.subtitle.clone(),
                series,
            });
        }
    }
    out
}

pub(crate) async fn collect_profile_donuts(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
) -> Vec<DonutWidgetData> {
    let mut out = Vec::new();
    for (idx, d) in profile.donuts.iter().enumerate() {
        let Some(tbl) = find_table(schema, &d.table) else { continue };
        let filters = build_profile_filters(tbl, profile, None);
        if let Ok(slices) = source.breakdown_where(&d.table, &d.column, &filters).await {
            out.push(DonutWidgetData {
                id: format!("donut-{idx}"),
                title: d.title.clone(),
                subtitle: d.subtitle.clone(),
                center_label: d.center_label.clone(),
                target_table: d.table.clone(),
                filter_column: d.column.clone(),
                slices,
            });
        }
    }
    out
}

pub(crate) async fn collect_profile_bars(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
) -> Vec<BarWidgetData> {
    let mut out = Vec::new();
    for (idx, b) in profile.bar_charts.iter().enumerate() {
        let Some(tbl) = find_table(schema, &b.table) else { continue };
        let filters = build_profile_filters(tbl, profile, None);
        if let Ok(slices) = source.breakdown_where(&b.table, &b.column, &filters).await {
            out.push(BarWidgetData {
                id: format!("bar-{idx}"),
                title: b.title.clone(),
                subtitle: b.subtitle.clone(),
                unit: b.unit.clone(),
                target_table: b.table.clone(),
                slices,
            });
        }
    }
    out
}

pub(crate) async fn collect_profile_heatmaps(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
    range_days: u32,
) -> Vec<HeatmapWidgetData> {
    let mut out = Vec::new();
    for (idx, hm) in profile.heatmaps.iter().enumerate() {
        if find_table(schema, &hm.table).is_none() { continue; }
        if let Ok(cells) = source.weekday_hour_heatmap(&hm.table, &hm.date_col, range_days).await {
            out.push(HeatmapWidgetData {
                id: format!("heatmap-{idx}"),
                title: hm.title.clone(),
                subtitle: hm.subtitle.clone(),
                cells,
            });
        }
    }
    out
}

pub(crate) async fn collect_profile_funnels(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: &ProjectProfileConfig,
) -> Vec<FunnelWidgetData> {
    let mut out = Vec::new();
    for (idx, f) in profile.funnels.iter().enumerate() {
        let mut steps = Vec::new();
        for step in &f.steps {
            let value = match find_table(schema, &step.table) {
                Some(tbl) => {
                    let filters = build_profile_filters(tbl, profile, None);
                    source.count_where(&step.table, &filters).await.unwrap_or(0)
                }
                None => 0,
            };
            steps.push(FunnelStepData {
                label: step.label.clone(),
                table: step.table.clone(),
                value,
            });
        }
        if !steps.is_empty() {
            out.push(FunnelWidgetData {
                id: format!("funnel-{idx}"),
                title: f.title.clone(),
                subtitle: f.subtitle.clone(),
                steps,
            });
        }
    }
    out
}
