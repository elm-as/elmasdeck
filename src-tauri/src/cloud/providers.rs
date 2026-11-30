use reqwest::Client;
use serde_json::Value;

use super::{CloudServiceItem, ProviderConnection, RENDER_API_BASE};

const RAILWAY_GQL_URL: &str = "https://backboard.railway.com/graphql/v2";
const SUPABASE_API_BASE: &str = "https://api.supabase.com/v1";
const VERCEL_API_BASE: &str = "https://api.vercel.com";

type ProviderResult = (ProviderConnection, Vec<CloudServiceItem>);

pub async fn fetch_render(client: &Client, token: Option<String>) -> ProviderResult {
    let Some(key) = token else {
        return (unconfigured("render"), Vec::new());
    };
    let url = format!("{}/services?limit=50", RENDER_API_BASE);
    let items: Vec<Value> = match get_json(client.get(&url).bearer_auth(&key)).await {
        Ok(json) => serde_json::from_value(json).unwrap_or_default(),
        Err(msg) => return (errored("render", &msg), Vec::new()),
    };
    let mapped: Vec<CloudServiceItem> = items.iter().filter_map(map_render_service).collect();
    (connected("render", mapped.len()), mapped)
}

pub async fn fetch_railway(client: &Client, token: Option<String>) -> ProviderResult {
    let Some(key) = token else {
        return (unconfigured("railway"), Vec::new());
    };
    let query = serde_json::json!({
        "query": "{ projects(first: 25) { edges { node { id name services { edges { node { id } } } } } } }"
    });
    let body = match get_json(client.post(RAILWAY_GQL_URL).bearer_auth(&key).json(&query)).await {
        Ok(json) => json,
        Err(msg) => return (errored("railway", &msg), Vec::new()),
    };
    let edges = body
        .pointer("/data/projects/edges")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mapped: Vec<CloudServiceItem> = edges.iter().filter_map(map_railway_project).collect();
    (connected("railway", mapped.len()), mapped)
}

pub async fn fetch_supabase(client: &Client, token: Option<String>) -> ProviderResult {
    let Some(key) = token else {
        return (unconfigured("supabase"), Vec::new());
    };
    let url = format!("{}/projects", SUPABASE_API_BASE);
    let items: Vec<Value> = match get_json(client.get(&url).bearer_auth(&key)).await {
        Ok(json) => serde_json::from_value(json).unwrap_or_default(),
        Err(msg) => return (errored("supabase", &msg), Vec::new()),
    };
    let mapped: Vec<CloudServiceItem> = items.iter().filter_map(map_supabase_project).collect();
    (connected("supabase", mapped.len()), mapped)
}

pub async fn fetch_vercel(client: &Client, token: Option<String>) -> ProviderResult {
    let Some(key) = token else {
        return (unconfigured("vercel"), Vec::new());
    };
    let url = format!("{}/v9/projects?limit=40", VERCEL_API_BASE);
    let body = match get_json(client.get(&url).bearer_auth(&key)).await {
        Ok(json) => json,
        Err(msg) => return (errored("vercel", &msg), Vec::new()),
    };
    let projects = body.get("projects").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mapped: Vec<CloudServiceItem> = projects.iter().filter_map(map_vercel_project).collect();
    (connected("vercel", mapped.len()), mapped)
}

async fn get_json(request: reqwest::RequestBuilder) -> Result<Value, String> {
    let resp = request.send().await.map_err(|_| "Erreur réseau".to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.json().await.map_err(|_| "Réponse illisible".to_string())
}

fn str_at(value: &Value, pointer: &str) -> Option<String> {
    value.pointer(pointer).and_then(|v| v.as_str()).map(String::from)
}

fn map_render_service(entry: &Value) -> Option<CloudServiceItem> {
    let svc = entry.get("service").unwrap_or(entry);
    let suspended = svc.get("suspended").and_then(|v| v.as_str()) == Some("suspended");
    Some(CloudServiceItem {
        id: str_at(svc, "/id")?,
        provider: "render".to_string(),
        name: str_at(svc, "/name")?,
        kind: str_at(svc, "/type").unwrap_or_else(|| "service".to_string()),
        status: if suspended { "Suspendu" } else { "Actif" }.to_string(),
        ok: !suspended,
        url: str_at(svc, "/serviceDetails/url"),
        region: str_at(svc, "/serviceDetails/region"),
        dashboard_url: str_at(svc, "/dashboardUrl"),
        can_redeploy: true,
    })
}

fn map_railway_project(edge: &Value) -> Option<CloudServiceItem> {
    let node = edge.get("node")?;
    let id = str_at(node, "/id")?;
    let service_count = node
        .pointer("/services/edges")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    Some(CloudServiceItem {
        dashboard_url: Some(format!("https://railway.com/project/{}", id)),
        id,
        provider: "railway".to_string(),
        name: str_at(node, "/name")?,
        kind: format!("{} service(s)", service_count),
        status: "Connecté".to_string(),
        ok: true,
        url: None,
        region: None,
        can_redeploy: false,
    })
}

fn map_supabase_project(project: &Value) -> Option<CloudServiceItem> {
    let id = str_at(project, "/id")?;
    let status = str_at(project, "/status").unwrap_or_else(|| "UNKNOWN".to_string());
    Some(CloudServiceItem {
        url: Some(format!("https://{}.supabase.co", id)),
        dashboard_url: Some(format!("https://supabase.com/dashboard/project/{}", id)),
        id,
        provider: "supabase".to_string(),
        name: str_at(project, "/name")?,
        kind: "PostgreSQL + Auth".to_string(),
        ok: status.contains("HEALTHY") || status.contains("ACTIVE"),
        status,
        region: str_at(project, "/region"),
        can_redeploy: false,
    })
}

fn map_vercel_project(project: &Value) -> Option<CloudServiceItem> {
    let name = str_at(project, "/name")?;
    Some(CloudServiceItem {
        id: str_at(project, "/id")?,
        provider: "vercel".to_string(),
        url: Some(format!("https://{}.vercel.app", name)),
        name,
        kind: str_at(project, "/framework").unwrap_or_else(|| "web".to_string()),
        status: "Actif".to_string(),
        ok: true,
        region: None,
        dashboard_url: Some("https://vercel.com/dashboard".to_string()),
        can_redeploy: false,
    })
}

fn unconfigured(provider: &str) -> ProviderConnection {
    ProviderConnection { provider: provider.to_string(), configured: false, count: 0, error: None }
}

fn connected(provider: &str, count: usize) -> ProviderConnection {
    ProviderConnection { provider: provider.to_string(), configured: true, count, error: None }
}

fn errored(provider: &str, msg: &str) -> ProviderConnection {
    ProviderConnection {
        provider: provider.to_string(),
        configured: true,
        count: 0,
        error: Some(msg.to_string()),
    }
}
