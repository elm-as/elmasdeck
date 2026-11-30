pub mod auto_builder;
pub mod daloamarket_tabs;
pub mod heuristics;
pub mod profile;
pub mod profile_builder;
pub mod profile_charts;
pub mod tab_analytics;
pub mod types;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

use crate::data_source::config_store::{connections_file_path, load_connections_from_path};
use crate::data_source::DataSourceRegistry;

use auto_builder::build_auto_dashboard;
use profile::resolve_profile_for_source;
use profile_builder::build_profiled_dashboard;
use tab_analytics::build_project_tab_analytics;
use types::{ProjectDashboardSpec, ProjectTabAnalytics};

const DASHBOARD_CACHE_TTL: Duration = Duration::from_secs(60);

struct CachedDashboard {
    fetched_at: Instant,
    spec: ProjectDashboardSpec,
}

struct CachedTabAnalytics {
    fetched_at: Instant,
    data: ProjectTabAnalytics,
}

#[derive(Default)]
pub struct DashboardCache {
    entries: Mutex<HashMap<(String, u32), CachedDashboard>>,
    tab_entries: Mutex<HashMap<(String, String), CachedTabAnalytics>>,
}

#[tauri::command]
pub async fn fetch_project_dashboard(
    connection_id: String,
    range_days: Option<u32>,
    force_refresh: Option<bool>,
    registry: tauri::State<'_, DataSourceRegistry>,
    cache: tauri::State<'_, DashboardCache>,
) -> Result<ProjectDashboardSpec, String> {
    let span = range_days.unwrap_or(30).clamp(7, 90);
    let key = (connection_id.clone(), span);

    if !force_refresh.unwrap_or(false) {
        if let Some(hit) = cache.entries.lock().await.get(&key) {
            if hit.fetched_at.elapsed() < DASHBOARD_CACHE_TTL {
                return Ok(hit.spec.clone());
            }
        }
    }

    let path = connections_file_path()?;
    let profile_conn = load_connections_from_path(&path)?
        .into_iter()
        .find(|p| p.id == connection_id)
        .ok_or("Connexion introuvable")?;

    let source = registry.get_or_connect(&profile_conn).await?;
    let schema = registry.get_cached_schema(&connection_id, &source).await?;

    let spec = match resolve_profile_for_source(&profile_conn, &schema) {
        Some(project_profile) => {
            build_profiled_dashboard(&profile_conn, &source, &schema, &project_profile, span).await
        }
        None => build_auto_dashboard(&profile_conn, &source, &schema, span).await,
    };

    cache.entries.lock().await.insert(
        key,
        CachedDashboard {
            fetched_at: Instant::now(),
            spec: spec.clone(),
        },
    );

    Ok(spec)
}

#[tauri::command]
pub async fn fetch_project_tab_summary(
    connection_id: String,
    tab_id: String,
    force_refresh: Option<bool>,
    registry: tauri::State<'_, DataSourceRegistry>,
    cache: tauri::State<'_, DashboardCache>,
) -> Result<ProjectTabAnalytics, String> {
    let key = (connection_id.clone(), tab_id.clone());
    if !force_refresh.unwrap_or(false) {
        if let Some(hit) = cache.tab_entries.lock().await.get(&key) {
            if hit.fetched_at.elapsed() < DASHBOARD_CACHE_TTL {
                return Ok(hit.data.clone());
            }
        }
    }

    let path = connections_file_path()?;
    let profile_conn = load_connections_from_path(&path)?
        .into_iter()
        .find(|p| p.id == connection_id)
        .ok_or("Connexion introuvable")?;

    let source = registry.get_or_connect(&profile_conn).await?;
    let schema = registry.get_cached_schema(&connection_id, &source).await?;
    let project_profile = resolve_profile_for_source(&profile_conn, &schema);

    let data = build_project_tab_analytics(
        &profile_conn,
        &source,
        &schema,
        project_profile.as_ref(),
        &tab_id,
    )
    .await;

    cache.tab_entries.lock().await.insert(
        key,
        CachedTabAnalytics {
            fetched_at: Instant::now(),
            data: data.clone(),
        },
    );

    Ok(data)
}
