use crate::audit::{AuditEntryInput, AuditStore};
use crate::discovery::DiscoveryState;

use super::config_store::{
    connections_file_path, delete_secret_from_keyring, load_connections_from_path,
    save_connections_to_path, save_secret_to_keyring,
};
use super::summary::build_command_center_summary;
use super::types::{
    AccessMode, CommandCenterSummary, ConnectionProfile, ConnectionStatus, HealthReport,
    PageResult, QuerySpec, SchemaInfo,
};
use super::{open_source, DataSourceRegistry, RevealCellRequest};

#[tauri::command]
pub async fn list_connections(
    registry: tauri::State<'_, DataSourceRegistry>,
) -> Result<Vec<ConnectionProfile>, String> {
    let path = connections_file_path()?;
    let mut profiles = load_connections_from_path(&path)?;
    let active_ids: Vec<String> = registry.sources.lock().await.keys().cloned().collect();
    for p in &mut profiles {
        if active_ids.contains(&p.id) {
            p.status = ConnectionStatus::Connected;
        }
    }
    Ok(profiles)
}

#[tauri::command]
pub async fn test_connection_candidate(
    candidate_id: String,
    discovery: tauri::State<'_, DiscoveryState>,
) -> Result<HealthReport, String> {
    let cand = discovery
        .get_candidate(&candidate_id)
        .ok_or("Candidat introuvable en mémoire — relancez le scan")?;
    let source = open_source(
        candidate_id,
        cand.metadata.kind,
        AccessMode::ReadOnly,
        &cand.secret,
    )
    .await?;
    Ok(source.health().await)
}

#[tauri::command]
pub async fn connect_data_source(
    candidate_id: String,
    display_name: Option<String>,
    access_mode: Option<AccessMode>,
    discovery: tauri::State<'_, DiscoveryState>,
    registry: tauri::State<'_, DataSourceRegistry>,
    audit: tauri::State<'_, AuditStore>,
) -> Result<ConnectionProfile, String> {
    let cand = discovery
        .get_candidate(&candidate_id)
        .ok_or("Candidat introuvable — relancez le scan ou importez le .env")?;
    let mode = access_mode.unwrap_or(AccessMode::ReadOnly);
    let source = open_source(candidate_id.clone(), cand.metadata.kind, mode, &cand.secret).await?;
    let report = source.health().await;
    if !report.ok {
        return Err(report.error.unwrap_or_else(|| "Connexion refusée".into()));
    }

    save_secret_to_keyring(&candidate_id, &cand.secret)?;
    let path = connections_file_path()?;
    let mut profiles = load_connections_from_path(&path)?;
    profiles.retain(|p| p.id != candidate_id);

    let profile = ConnectionProfile {
        id: candidate_id.clone(),
        name: display_name
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or(cand.metadata.suggested_name),
        kind: cand.metadata.kind,
        access_mode: mode,
        source_hint: cand.metadata.detected_from,
        project_path: cand.metadata.project_path,
        env_var_names: cand.metadata.env_var_names,
        host_summary: cand.metadata.host_summary,
        status: ConnectionStatus::Connected,
        last_error: None,
        last_latency_ms: Some(report.latency_ms),
    };
    profiles.push(profile.clone());
    save_connections_to_path(&path, &profiles)?;

    registry.sources.lock().await.insert(candidate_id.clone(), source);
    let _ = audit
        .record(AuditEntryInput {
            actor: "local-admin".into(),
            action: "connect_data_source".into(),
            project_id: Some(candidate_id),
            target: profile.host_summary.clone(),
            before_json: None,
            after_json: Some(format!("{{\"accessMode\":\"{mode:?}\"}}")),
        })
        .await;

    Ok(profile)
}

#[tauri::command]
pub async fn remove_data_source(
    connection_id: String,
    registry: tauri::State<'_, DataSourceRegistry>,
    audit: tauri::State<'_, AuditStore>,
) -> Result<(), String> {
    registry.sources.lock().await.remove(&connection_id);
    registry.schemas.lock().await.remove(&connection_id);
    delete_secret_from_keyring(&connection_id)?;

    let path = connections_file_path()?;
    let mut profiles = load_connections_from_path(&path)?;
    profiles.retain(|p| p.id != connection_id);
    save_connections_to_path(&path, &profiles)?;

    let _ = audit
        .record(AuditEntryInput {
            actor: "local-admin".into(),
            action: "remove_data_source".into(),
            project_id: Some(connection_id.clone()),
            target: connection_id,
            before_json: None,
            after_json: None,
        })
        .await;
    Ok(())
}

#[tauri::command]
pub async fn fetch_command_center_summary(
    registry: tauri::State<'_, DataSourceRegistry>,
    audit: tauri::State<'_, AuditStore>,
) -> Result<CommandCenterSummary, String> {
    let path = connections_file_path()?;
    let mut profiles = load_connections_from_path(&path)?;
    let mut active_sources = Vec::new();
    let mut schemas = Vec::new();

    for profile in &mut profiles {
        match registry.get_or_connect(profile).await {
            Ok(src) => {
                if let Ok(schema) = registry.get_cached_schema(&profile.id, &src).await {
                    schemas.push((profile.id.clone(), schema));
                }
                active_sources.push((profile.id.clone(), src));
            }
            Err(err) => {
                profile.status = ConnectionStatus::Error;
                profile.last_error = Some(err);
            }
        }
    }

    Ok(build_command_center_summary(&profiles, &active_sources, &schemas, &audit).await)
}

#[tauri::command]
pub async fn introspect_data_source(
    connection_id: String,
    force_refresh: Option<bool>,
    registry: tauri::State<'_, DataSourceRegistry>,
) -> Result<SchemaInfo, String> {
    let path = connections_file_path()?;
    let profile = load_connections_from_path(&path)?
        .into_iter()
        .find(|p| p.id == connection_id)
        .ok_or("Connexion introuvable")?;

    let source = registry.get_or_connect(&profile).await?;
    if force_refresh.unwrap_or(false) {
        registry.schemas.lock().await.remove(&connection_id);
    }
    registry.get_cached_schema(&connection_id, &source).await
}

#[tauri::command]
pub async fn query_data_source(
    connection_id: String,
    spec: QuerySpec,
    registry: tauri::State<'_, DataSourceRegistry>,
) -> Result<PageResult, String> {
    let path = connections_file_path()?;
    let profile = load_connections_from_path(&path)?
        .into_iter()
        .find(|p| p.id == connection_id)
        .ok_or("Connexion introuvable")?;

    let source = registry.get_or_connect(&profile).await?;
    source.query(&spec).await
}

#[tauri::command]
pub async fn reveal_sensitive_cell(
    connection_id: String,
    table: String,
    pk_column: String,
    pk_value: String,
    column: String,
    registry: tauri::State<'_, DataSourceRegistry>,
    audit: tauri::State<'_, AuditStore>,
) -> Result<String, String> {
    let path = connections_file_path()?;
    let profile = load_connections_from_path(&path)?
        .into_iter()
        .find(|p| p.id == connection_id)
        .ok_or("Connexion introuvable")?;
    let source = registry.get_or_connect(&profile).await?;
    let value = source
        .reveal_cell(&RevealCellRequest {
            table: table.clone(),
            pk_column,
            pk_value: pk_value.clone(),
            column: column.clone(),
        })
        .await?;

    audit
        .record(AuditEntryInput {
            actor: "local-admin".into(),
            action: "reveal_sensitive_cell".into(),
            project_id: Some(connection_id),
            target: format!("{table}.{column}#{pk_value}"),
            before_json: Some("{\"masked\":true}".into()),
            after_json: Some("{\"revealed\":true}".into()),
        })
        .await?;

    Ok(value)
}
