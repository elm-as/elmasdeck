mod providers;

use std::fs;
use std::path::PathBuf;

use reqwest::Client;
use serde::{Deserialize, Serialize};

const RENDER_API_BASE: &str = "https://api.render.com/v1";

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct LocalSecrets {
    render_api_key: Option<String>,
    railway_api_key: Option<String>,
    supabase_api_key: Option<String>,
    vercel_api_key: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveCloudKeyRequest {
    pub provider: String,
    pub api_key: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudServiceItem {
    pub id: String,
    pub provider: String,
    pub name: String,
    pub kind: String,
    pub status: String,
    pub ok: bool,
    pub url: Option<String>,
    pub region: Option<String>,
    pub dashboard_url: Option<String>,
    pub can_redeploy: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConnection {
    pub provider: String,
    pub configured: bool,
    pub count: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudOverview {
    pub providers: Vec<ProviderConnection>,
    pub services: Vec<CloudServiceItem>,
}

fn secrets_file_path() -> Result<PathBuf, String> {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("HOME"))
        .map_err(|_| "Impossible de déterminer le dossier de configuration".to_string())?;
    Ok(PathBuf::from(base).join("ElmasDeck").join("secrets.json"))
}

fn load_secrets() -> LocalSecrets {
    let Ok(path) = secrets_file_path() else {
        return LocalSecrets::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return LocalSecrets::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

// Environment variables win over the local secrets file so CI-like setups keep working.
fn resolve_key(secret_val: &Option<String>, env_var: &str) -> Option<String> {
    if let Ok(v) = std::env::var(env_var) {
        let t = v.trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    secret_val
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

fn build_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("ElmasDeck/0.1.0")
        .build()
        .map_err(|e| format!("Erreur client HTTP : {}", e))
}

/// Saves a cloud provider API key locally in `%APPDATA%\ElmasDeck\secrets.json`.
#[tauri::command]
pub async fn save_cloud_api_key(request: SaveCloudKeyRequest) -> Result<(), String> {
    let path = secrets_file_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Impossible de créer le dossier config : {}", e))?;
    }

    let mut secrets = load_secrets();
    let trimmed = request.api_key.trim().to_string();
    let value = (!trimmed.is_empty()).then_some(trimmed);

    match request.provider.as_str() {
        "render" => secrets.render_api_key = value,
        "railway" => secrets.railway_api_key = value,
        "supabase" => secrets.supabase_api_key = value,
        "vercel" => secrets.vercel_api_key = value,
        other => return Err(format!("Fournisseur inconnu : {}", other)),
    }

    let serialized = serde_json::to_string_pretty(&secrets)
        .map_err(|e| format!("Erreur sérialisation : {}", e))?;
    fs::write(path, serialized).map_err(|e| format!("Impossible d'écrire la clé : {}", e))
}

/// Fetches live services from all configured cloud providers (Render, Railway, Supabase, Vercel).
#[tauri::command]
pub async fn fetch_cloud_overview() -> Result<CloudOverview, String> {
    let secrets = load_secrets();
    let client = build_client()?;

    let (render, railway, supabase, vercel) = tokio::join!(
        providers::fetch_render(&client, resolve_key(&secrets.render_api_key, "RENDER_API_KEY")),
        providers::fetch_railway(&client, resolve_key(&secrets.railway_api_key, "RAILWAY_API_TOKEN")),
        providers::fetch_supabase(&client, resolve_key(&secrets.supabase_api_key, "SUPABASE_ACCESS_TOKEN")),
        providers::fetch_vercel(&client, resolve_key(&secrets.vercel_api_key, "VERCEL_TOKEN")),
    );

    let mut overview = CloudOverview {
        providers: Vec::new(),
        services: Vec::new(),
    };
    for (connection, items) in [render, railway, supabase, vercel] {
        overview.providers.push(connection);
        overview.services.extend(items);
    }
    Ok(overview)
}

/// Triggers a new deploy on Render for the given service ID.
#[tauri::command]
pub async fn trigger_render_deploy(service_id: String) -> Result<(), String> {
    let token = resolve_key(&load_secrets().render_api_key, "RENDER_API_KEY")
        .ok_or_else(|| "Clé API Render non configurée".to_string())?;

    let url = format!("{}/services/{}/deploys", RENDER_API_BASE, service_id);
    let resp = build_client()?
        .post(&url)
        .bearer_auth(&token)
        .json(&serde_json::json!({ "clearCache": "do_not_clear" }))
        .send()
        .await
        .map_err(|e| format!("Erreur réseau Render : {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Échec redéploiement Render ({})", resp.status()));
    }
    Ok(())
}
