use std::fs;
use std::path::PathBuf;

use reqwest::Client;
use serde_json::Value;

use super::{NetlifyAccountStatus, NetlifyDeploySummary, NetlifyOverview, NetlifySiteSummary};

const NETLIFY_API_BASE: &str = "https://api.netlify.com/api/v1";

struct TokenInfo {
    token: String,
    source: String,
}

fn resolve_netlify_token() -> Option<TokenInfo> {
    if let Ok(env_token) = std::env::var("NETLIFY_AUTH_TOKEN") {
        let trimmed = env_token.trim().to_string();
        if !trimmed.is_empty() {
            return Some(TokenInfo {
                token: trimmed,
                source: "NETLIFY_AUTH_TOKEN".to_string(),
            });
        }
    }

    let config_path = find_cli_config_path()?;
    let raw = fs::read_to_string(&config_path).ok()?;
    let json: Value = serde_json::from_str(&raw).ok()?;
    let user_id = json.get("userId")?.as_str()?;
    let token = json
        .get("users")?
        .get(user_id)?
        .get("auth")?
        .get("token")?
        .as_str()?
        .to_string();

    Some(TokenInfo {
        token,
        source: "Netlify CLI".to_string(),
    })
}

fn find_cli_config_path() -> Option<PathBuf> {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let win_path = PathBuf::from(appdata).join("netlify").join("Config").join("config.json");
        if win_path.is_file() {
            return Some(win_path);
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let unix_path = PathBuf::from(home).join(".config").join("netlify").join("config.json");
        if unix_path.is_file() {
            return Some(unix_path);
        }
    }
    None
}

fn build_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("ElmasDeck/0.1.0")
        .build()
        .map_err(|e| format!("Erreur client HTTP : {}", e))
}

pub async fn load_overview() -> Result<NetlifyOverview, String> {
    let Some(token_info) = resolve_netlify_token() else {
        return Ok(NetlifyOverview {
            account: NetlifyAccountStatus {
                authenticated: false,
                user_name: None,
                email: None,
                source: "Aucun token détecté".to_string(),
            },
            sites: Vec::new(),
        });
    };

    let client = build_client()?;
    let account = fetch_account(&client, &token_info).await;
    let sites = fetch_sites(&client, &token_info.token).await?;

    Ok(NetlifyOverview { account, sites })
}

async fn fetch_account(client: &Client, token_info: &TokenInfo) -> NetlifyAccountStatus {
    let url = format!("{}/user", NETLIFY_API_BASE);
    let Ok(resp) = client.get(&url).bearer_auth(&token_info.token).send().await else {
        return NetlifyAccountStatus {
            authenticated: false,
            user_name: None,
            email: None,
            source: token_info.source.clone(),
        };
    };

    if !resp.status().is_success() {
        return NetlifyAccountStatus {
            authenticated: false,
            user_name: None,
            email: None,
            source: token_info.source.clone(),
        };
    }

    let json: Value = resp.json().await.unwrap_or(Value::Null);
    NetlifyAccountStatus {
        authenticated: true,
        user_name: json.get("full_name").and_then(|v| v.as_str()).map(String::from),
        email: json.get("email").and_then(|v| v.as_str()).map(String::from),
        source: token_info.source.clone(),
    }
}

async fn fetch_sites(client: &Client, token: &str) -> Result<Vec<NetlifySiteSummary>, String> {
    let url = format!("{}/sites?per_page=100", NETLIFY_API_BASE);
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("Erreur réseau Netlify : {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("API Netlify a répondu avec le statut {}", resp.status()));
    }

    let items: Vec<Value> = resp
        .json()
        .await
        .map_err(|e| format!("Réponse Netlify invalide : {}", e))?;

    Ok(items.iter().filter_map(map_site).collect())
}

pub async fn load_site_deploys(site_id: &str) -> Result<Vec<NetlifyDeploySummary>, String> {
    let token_info = resolve_netlify_token()
        .ok_or_else(|| "Authentification Netlify introuvable".to_string())?;
    let client = build_client()?;
    let url = format!("{}/sites/{}/deploys?per_page=12", NETLIFY_API_BASE, site_id);

    let resp = client
        .get(&url)
        .bearer_auth(&token_info.token)
        .send()
        .await
        .map_err(|e| format!("Erreur réseau Netlify : {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Impossible de charger les déploiements ({})", resp.status()));
    }

    let items: Vec<Value> = resp
        .json()
        .await
        .map_err(|e| format!("Déploiements illisibles : {}", e))?;

    Ok(items.iter().filter_map(map_deploy).collect())
}

pub async fn create_site_build(site_id: &str) -> Result<NetlifyDeploySummary, String> {
    let token_info = resolve_netlify_token()
        .ok_or_else(|| "Authentification Netlify introuvable".to_string())?;
    let client = build_client()?;
    let url = format!("{}/sites/{}/builds", NETLIFY_API_BASE, site_id);

    let resp = client
        .post(&url)
        .bearer_auth(&token_info.token)
        .json(&serde_json::json!({ "clear_cache": false }))
        .send()
        .await
        .map_err(|e| format!("Erreur réseau Netlify : {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Échec déclenchement build ({})", resp.status()));
    }

    let item: Value = resp
        .json()
        .await
        .map_err(|e| format!("Réponse build illisible : {}", e))?;

    map_deploy(&item).ok_or_else(|| "Build créé mais réponse inattendue".to_string())
}

fn map_site(v: &Value) -> Option<NetlifySiteSummary> {
    let id = v.get("id")?.as_str()?.to_string();
    let name = v.get("name")?.as_str()?.to_string();
    let url = v.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let ssl_url = v.get("ssl_url").and_then(|x| x.as_str()).map(String::from);
    let admin_url = v.get("admin_url").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let updated_at = v.get("updated_at").and_then(|x| x.as_str()).unwrap_or("").to_string();

    let build_settings = v.get("build_settings");
    let repo_url = build_settings
        .and_then(|b| b.get("repo_url"))
        .and_then(|x| x.as_str())
        .map(String::from);
    let repo_branch = build_settings
        .and_then(|b| b.get("repo_branch"))
        .and_then(|x| x.as_str())
        .map(String::from);

    let published_deploy = v.get("published_deploy").and_then(map_deploy);

    Some(NetlifySiteSummary {
        id,
        name,
        url,
        ssl_url,
        admin_url,
        repo_url,
        repo_branch,
        updated_at,
        published_deploy,
    })
}

fn map_deploy(v: &Value) -> Option<NetlifyDeploySummary> {
    let id = v.get("id")?.as_str()?.to_string();
    let state = v.get("state").and_then(|x| x.as_str()).unwrap_or("unknown").to_string();
    let branch = v.get("branch").and_then(|x| x.as_str()).map(String::from);
    let title = v.get("title").and_then(|x| x.as_str()).map(String::from);
    let error_message = v.get("error_message").and_then(|x| x.as_str()).map(String::from);
    let created_at = v.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let deploy_url = v.get("deploy_ssl_url").or_else(|| v.get("deploy_url")).and_then(|x| x.as_str()).map(String::from);

    Some(NetlifyDeploySummary {
        id,
        state,
        branch,
        title,
        error_message,
        created_at,
        deploy_url,
    })
}
