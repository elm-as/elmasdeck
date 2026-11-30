use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAdminWindowRequest {
    pub site_id: String,
    pub site_name: String,
    pub admin_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminProbeResult {
    pub admin_url: String,
    pub reachable: bool,
    pub status_code: Option<u16>,
}

/// Opens a site's `/admin` console in a dedicated native Tauri WebviewWindow.
/// Reuses and focuses the window if it is already open, preserving cookies and auth sessions.
#[tauri::command]
pub async fn open_admin_window(
    app: AppHandle,
    request: OpenAdminWindowRequest,
) -> Result<(), String> {
    let parsed = reqwest::Url::parse(&request.admin_url)
        .map_err(|e| format!("URL admin invalide : {}", e))?;

    let label = build_window_label(&request.site_id);
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        return Ok(());
    }

    let title = format!("Admin — {}", request.site_name);
    WebviewWindowBuilder::new(&app, label, WebviewUrl::External(parsed))
        .title(title)
        .inner_size(1280.0, 840.0)
        .min_inner_size(900.0, 620.0)
        .center()
        .build()
        .map_err(|e| format!("Impossible d'ouvrir la fenêtre admin : {}", e))?;

    Ok(())
}

/// Probes candidate `/admin` URLs concurrently to detect live administration portals.
#[tauri::command]
pub async fn probe_admin_urls(urls: Vec<String>) -> Result<Vec<AdminProbeResult>, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(7))
        .user_agent("ElmasDeck-AdminProbe/0.1")
        .build()
        .map_err(|e| format!("Erreur client HTTP : {}", e))?;

    let mut handles = Vec::with_capacity(urls.len());
    for admin_url in urls {
        let client_ref = client.clone();
        handles.push(tokio::spawn(async move {
            probe_single(&client_ref, admin_url).await
        }));
    }

    let mut results = Vec::new();
    for handle in handles {
        if let Ok(item) = handle.await {
            results.push(item);
        }
    }
    Ok(results)
}

async fn probe_single(client: &Client, admin_url: String) -> AdminProbeResult {
    match client.get(&admin_url).send().await {
        Ok(resp) => {
            let status = resp.status();
            let code = status.as_u16();
            AdminProbeResult {
                admin_url,
                reachable: status.is_success() || status.is_redirection() || code == 401 || code == 403,
                status_code: Some(code),
            }
        }
        Err(_) => AdminProbeResult {
            admin_url,
            reachable: false,
            status_code: None,
        },
    }
}

fn build_window_label(site_id: &str) -> String {
    let slug: String = site_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(36)
        .collect();
    format!("admin-{}", slug)
}
