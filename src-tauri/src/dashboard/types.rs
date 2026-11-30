use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::data_source::types::{
    BooleanStats, BreakdownSlice, HeatmapCell, NumericStats, QueryFilter, SeriesResult,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct KpiWidgetData {
    pub id: String,
    pub label: String,
    pub formatted_value: String,
    pub raw_value: f64,
    pub unit: Option<String>,
    pub delta_percent: Option<f64>,
    pub period_label: String,
    pub tone: String,
    pub sparkline: Vec<f64>,
    pub target_table: String,
    pub filter: Option<QueryFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AreaWidgetData {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub series: Vec<SeriesResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DonutWidgetData {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub center_label: String,
    pub target_table: String,
    pub filter_column: String,
    pub slices: Vec<BreakdownSlice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BarWidgetData {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub unit: String,
    pub target_table: String,
    pub slices: Vec<BreakdownSlice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeatmapWidgetData {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub cells: Vec<HeatmapCell>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FunnelStepData {
    pub label: String,
    pub table: String,
    #[ts(type = "number")]
    pub value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FunnelWidgetData {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub steps: Vec<FunnelStepData>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NumericWidgetData {
    pub id: String,
    pub title: String,
    pub table: String,
    pub column: String,
    pub unit: Option<String>,
    pub stats: NumericStats,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BooleanWidgetData {
    pub id: String,
    pub title: String,
    pub table: String,
    pub column: String,
    pub stats: BooleanStats,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AttentionItem {
    pub id: String,
    pub label: String,
    pub table: String,
    #[ts(type = "number")]
    pub count: i64,
    pub severity: String,
    pub filter: Option<QueryFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DashboardTabSpec {
    pub id: String,
    pub label: String,
    pub tables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProjectDashboardSpec {
    pub connection_id: String,
    pub connection_name: String,
    pub profile_id: Option<String>,
    pub profile_name: Option<String>,
    pub currency: String,
    pub range_days: u32,
    pub tabs: Vec<DashboardTabSpec>,
    pub kpis: Vec<KpiWidgetData>,
    pub area_charts: Vec<AreaWidgetData>,
    pub donuts: Vec<DonutWidgetData>,
    pub bar_charts: Vec<BarWidgetData>,
    pub heatmaps: Vec<HeatmapWidgetData>,
    pub funnels: Vec<FunnelWidgetData>,
    pub numeric_widgets: Vec<NumericWidgetData>,
    pub boolean_widgets: Vec<BooleanWidgetData>,
    pub attention_items: Vec<AttentionItem>,
    pub visible_tables: Vec<String>,
    pub generated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TabKpiItem {
    pub id: String,
    pub label: String,
    pub formatted_value: String,
    pub raw_value: f64,
    pub tone: String,
    pub target_table: String,
    pub filter: Option<QueryFilter>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProjectTabAnalytics {
    pub connection_id: String,
    pub tab_id: String,
    pub tab_label: String,
    pub kpis: Vec<TabKpiItem>,
    pub donuts: Vec<DonutWidgetData>,
    pub bar_charts: Vec<BarWidgetData>,
    pub tables: Vec<String>,
    pub generated_at: String,
}
