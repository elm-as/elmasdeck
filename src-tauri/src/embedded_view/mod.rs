use std::path::PathBuf;

use serde::Deserialize;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewBuilder, WebviewUrl};

const SESSION_PERSISTENCE_SCRIPT: &str = include_str!("session_persistence.js");

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MountViewRequest {
    pub view_id: String,
    pub url: String,
    pub bounds: ViewBounds,
    pub slot: Option<String>,
    pub zoom: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResizeViewRequest {
    pub view_id: String,
    pub bounds: ViewBounds,
    pub slot: Option<String>,
    pub zoom: Option<f64>,
}

/// Mounts or reveals a native child webview inside a named slot (`main` or `drawer`).
/// Existing views are only moved and shown, never recreated, so page state and logins survive.
#[tauri::command]
pub async fn mount_embedded_view(app: AppHandle, request: MountViewRequest) -> Result<(), String> {
    let parsed_url = reqwest::Url::parse(&request.url)
        .map_err(|e| format!("URL invalide : {}", e))?;

    let slot_name = normalize_slot(request.slot.as_deref());
    let target_label = build_embed_label(&slot_name, &request.view_id);
    hide_slot_views(&app, &slot_name, Some(&target_label));

    if let Some(existing) = app.get_webview(&target_label) {
        apply_geometry(&existing, &request.bounds, request.zoom)?;
        return existing
            .show()
            .map_err(|e| format!("Impossible d'afficher la vue intégrée : {}", e));
    }

    let main_window = app
        .get_window("main")
        .ok_or_else(|| "Fenêtre principale introuvable".to_string())?;

    let builder = WebviewBuilder::new(&target_label, WebviewUrl::External(parsed_url))
        .data_directory(resolve_session_directory(&app)?)
        .initialization_script(SESSION_PERSISTENCE_SCRIPT);

    let created = main_window
        .add_child(builder, logical_position(&request.bounds), logical_size(&request.bounds))
        .map_err(|e| format!("Impossible d'intégrer la vue web : {}", e))?;

    if let Some(zoom) = request.zoom {
        let _ = created.set_zoom(zoom);
    }
    Ok(())
}

/// Moves/resizes an active embedded webview, optionally adjusting its zoom factor.
#[tauri::command]
pub async fn resize_embedded_view(app: AppHandle, request: ResizeViewRequest) -> Result<(), String> {
    let slot_name = normalize_slot(request.slot.as_deref());
    let label = build_embed_label(&slot_name, &request.view_id);
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    apply_geometry(&webview, &request.bounds, request.zoom)
}

/// Navigates an existing embedded view to a new URL.
#[tauri::command]
pub async fn navigate_embedded_view(
    app: AppHandle,
    view_id: String,
    url: String,
    slot: Option<String>,
) -> Result<(), String> {
    let parsed_url = reqwest::Url::parse(&url).map_err(|e| format!("URL invalide : {}", e))?;
    let label = build_embed_label(&normalize_slot(slot.as_deref()), &view_id);
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    webview
        .navigate(parsed_url)
        .map_err(|e| format!("Navigation impossible : {}", e))
}

/// Hides all embedded child webviews in a given slot, or in every slot if omitted.
#[tauri::command]
pub async fn hide_all_embedded_views(app: AppHandle, slot: Option<String>) -> Result<(), String> {
    match slot {
        Some(specific) => hide_slot_views(&app, &normalize_slot(Some(&specific)), None),
        None => {
            hide_slot_views(&app, "main", None);
            hide_slot_views(&app, "drawer", None);
        }
    }
    Ok(())
}

/// Closes and destroys a specific embedded webview to free its memory.
#[tauri::command]
pub async fn close_embedded_view(
    app: AppHandle,
    view_id: String,
    slot: Option<String>,
) -> Result<(), String> {
    let label = build_embed_label(&normalize_slot(slot.as_deref()), &view_id);
    let Some(webview) = app.get_webview(&label) else {
        return Ok(());
    };
    webview
        .close()
        .map_err(|e| format!("Impossible de fermer la vue : {}", e))
}

// A dedicated, stable profile folder keeps cookies and storage of embedded sites across
// restarts, identical in `tauri dev` and in the installed build.
fn resolve_session_directory(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("Dossier de données introuvable : {}", e))?;
    Ok(base.join("embedded-sessions"))
}

fn normalize_slot(slot: Option<&str>) -> String {
    match slot {
        Some("drawer") => "drawer".to_string(),
        _ => "main".to_string(),
    }
}

fn hide_slot_views(app: &AppHandle, slot_name: &str, keep_label: Option<&str>) {
    let prefix = format!("embed-{}-", slot_name);
    for (label, webview) in app.webviews() {
        if label.starts_with(&prefix) && keep_label != Some(label.as_str()) {
            let _ = webview.hide();
        }
    }
}

fn apply_geometry(webview: &tauri::Webview, bounds: &ViewBounds, zoom: Option<f64>) -> Result<(), String> {
    webview
        .set_position(logical_position(bounds))
        .map_err(|e| format!("Erreur positionnement vue : {}", e))?;
    webview
        .set_size(logical_size(bounds))
        .map_err(|e| format!("Erreur redimensionnement vue : {}", e))?;
    if let Some(factor) = zoom {
        let _ = webview.set_zoom(factor);
    }
    Ok(())
}

fn logical_position(bounds: &ViewBounds) -> LogicalPosition<f64> {
    LogicalPosition::new(bounds.x, bounds.y)
}

fn logical_size(bounds: &ViewBounds) -> LogicalSize<f64> {
    LogicalSize::new(bounds.width.max(100.0), bounds.height.max(100.0))
}

fn build_embed_label(slot_name: &str, view_id: &str) -> String {
    let slug: String = view_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(34)
        .collect();
    format!("embed-{}-{}", slot_name, slug)
}
