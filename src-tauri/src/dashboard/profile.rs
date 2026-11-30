use std::path::PathBuf;

use serde::Deserialize;

use crate::data_source::types::{ConnectionProfile, SchemaInfo};

const BUNDLED_DALOAMARKET_PROFILE: &str = include_str!("../../../profiles/daloamarket.profile.toml");

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct ProjectProfileConfig {
    pub id: String,
    pub name: String,
    pub match_names: Vec<String>,
    pub match_tables: Vec<String>,
    pub currency: String,
    pub hidden_tables: Vec<String>,
    pub exclude_test_columns: Vec<String>,
    pub exclude_deleted_column: Option<String>,
    pub tabs: Vec<ProfileTabConfig>,
    pub kpis: Vec<ProfileKpiConfig>,
    pub area_charts: Vec<ProfileAreaConfig>,
    pub donuts: Vec<ProfileDonutConfig>,
    pub bar_charts: Vec<ProfileBarConfig>,
    pub heatmaps: Vec<ProfileHeatmapConfig>,
    pub funnels: Vec<ProfileFunnelConfig>,
    pub attention_rules: Vec<ProfileAttentionConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileTabConfig {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub tables: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileKpiConfig {
    pub id: String,
    pub label: String,
    pub table: String,
    #[serde(default)]
    pub date_col: Option<String>,
    #[serde(default)]
    pub column: Option<String>,
    #[serde(default = "default_metric")]
    pub metric: String,
    #[serde(default)]
    pub filter_col: Option<String>,
    #[serde(default)]
    pub filter_op: Option<String>,
    #[serde(default)]
    pub filter_val: Option<String>,
    #[serde(default)]
    pub secondary_table: Option<String>,
    #[serde(default)]
    pub secondary_col: Option<String>,
    #[serde(default)]
    pub secondary_filter_col: Option<String>,
    #[serde(default)]
    pub secondary_filter_val: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default = "default_accent")]
    pub tone: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileAreaSeriesConfig {
    pub label: String,
    pub table: String,
    pub date_col: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileAreaConfig {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub series: Vec<ProfileAreaSeriesConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileDonutConfig {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    pub table: String,
    pub column: String,
    #[serde(default = "default_total")]
    pub center_label: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileBarConfig {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    pub table: String,
    pub column: String,
    #[serde(default)]
    pub unit: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileHeatmapConfig {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    pub table: String,
    pub date_col: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileFunnelStepConfig {
    pub label: String,
    pub table: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileFunnelConfig {
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub steps: Vec<ProfileFunnelStepConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileAttentionConfig {
    pub id: String,
    pub label: String,
    pub table: String,
    #[serde(default)]
    pub filter_col: Option<String>,
    #[serde(default)]
    pub filter_op: Option<String>,
    #[serde(default)]
    pub filter_val: Option<String>,
    #[serde(default = "default_warn")]
    pub severity: String,
}

fn default_metric() -> String { "count".into() }
fn default_accent() -> String { "accent".into() }
fn default_total() -> String { "Total".into() }
fn default_warn() -> String { "warn".into() }

/// Résout un profil optionnel (`elmasdeck.profile.toml`, `%APPDATA%/ElmasDeck/profiles`, ou profil embarqué).
pub fn resolve_profile_for_source(
    conn: &ConnectionProfile,
    schema: &SchemaInfo,
) -> Option<ProjectProfileConfig> {
    if !conn.project_path.is_empty() {
        let local_path = PathBuf::from(&conn.project_path).join("elmasdeck.profile.toml");
        if let Some(cfg) = read_profile_path(&local_path) {
            return Some(cfg);
        }
    }

    if let Some(cfg) = load_appdata_profile(&conn.name) {
        return Some(cfg);
    }

    if let Ok(daloa) = toml::from_str::<ProjectProfileConfig>(BUNDLED_DALOAMARKET_PROFILE) {
        if profile_matches_source(&daloa, conn, schema) {
            return Some(daloa);
        }
    }
    None
}

fn load_appdata_profile(conn_name: &str) -> Option<ProjectProfileConfig> {
    let base = std::env::var("APPDATA").or_else(|_| std::env::var("HOME")).ok()?;
    let slug: String = conn_name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let candidate = PathBuf::from(base)
        .join("ElmasDeck")
        .join("profiles")
        .join(format!("{slug}.profile.toml"));
    read_profile_path(&candidate)
}

fn read_profile_path(path: &PathBuf) -> Option<ProjectProfileConfig> {
    let raw = std::fs::read_to_string(path).ok()?;
    toml::from_str::<ProjectProfileConfig>(&raw).ok()
}

pub fn profile_matches_source(
    profile: &ProjectProfileConfig,
    conn: &ConnectionProfile,
    schema: &SchemaInfo,
) -> bool {
    let name_lower = conn.name.to_ascii_lowercase();
    let path_lower = conn.project_path.to_ascii_lowercase();
    if profile
        .match_names
        .iter()
        .any(|m| name_lower.contains(&m.to_ascii_lowercase()) || path_lower.contains(&m.to_ascii_lowercase()))
    {
        return true;
    }
    if profile.match_tables.is_empty() {
        return false;
    }
    profile
        .match_tables
        .iter()
        .all(|req| schema.tables.iter().any(|t| t.name == *req))
}
