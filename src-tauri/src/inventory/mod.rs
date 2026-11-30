pub mod scanner;
mod stack_detection;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitInfo {
    pub branch: String,
    pub dirty_count: usize,
    pub last_commit_message: String,
    pub last_commit_relative: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub relative_path: String,
    pub stacks: Vec<String>,
    pub netlify_site_id: Option<String>,
    pub has_netlify_toml: bool,
    pub has_admin_route: bool,
    pub admin_path: Option<String>,
    pub dev_command: Option<String>,
    pub scripts: Vec<String>,
    pub git: Option<GitInfo>,
}

/// Scans the configured workspace root directory for software projects and Netlify-linked sites.
/// Requires an explicit valid directory path.
#[tauri::command]
pub async fn scan_workspace_projects(root_path: Option<String>) -> Result<Vec<ProjectEntry>, String> {
    let target_root = scanner::resolve_workspace_root(root_path)?;
    scanner::scan_directory(&target_root).await
}
