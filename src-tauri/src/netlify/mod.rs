pub mod client;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetlifyAccountStatus {
    pub authenticated: bool,
    pub user_name: Option<String>,
    pub email: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetlifyDeploySummary {
    pub id: String,
    pub state: String,
    pub branch: Option<String>,
    pub title: Option<String>,
    pub error_message: Option<String>,
    pub created_at: String,
    pub deploy_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetlifySiteSummary {
    pub id: String,
    pub name: String,
    pub url: String,
    pub ssl_url: Option<String>,
    pub admin_url: String,
    pub repo_url: Option<String>,
    pub repo_branch: Option<String>,
    pub updated_at: String,
    pub published_deploy: Option<NetlifyDeploySummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetlifyOverview {
    pub account: NetlifyAccountStatus,
    pub sites: Vec<NetlifySiteSummary>,
}

/// Fetches the authenticated Netlify user status and all sites on their account.
/// Reads the token exclusively from local Netlify CLI config or `NETLIFY_AUTH_TOKEN`.
#[tauri::command]
pub async fn fetch_netlify_overview() -> Result<NetlifyOverview, String> {
    client::load_overview().await
}

/// Fetches the recent deploys (including failed builds and error messages) for a site.
#[tauri::command]
pub async fn fetch_netlify_deploys(site_id: String) -> Result<Vec<NetlifyDeploySummary>, String> {
    client::load_site_deploys(&site_id).await
}

/// Triggers a new production build on Netlify via API or build hook.
#[tauri::command]
pub async fn trigger_netlify_build(site_id: String) -> Result<NetlifyDeploySummary, String> {
    client::create_site_build(&site_id).await
}
