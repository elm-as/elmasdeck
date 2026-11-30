pub mod repository;
pub mod types;

#[cfg(test)]
mod tests;

use crate::workspace_db::WorkspaceDbStore;
use types::{
    CreateCycleInput, CreateIssueInput, CycleStatus, IssueCycleRecord, IssueRecord,
    IssueWorkspaceSnapshot, UpdateIssueInput,
};

#[tauri::command]
pub async fn list_issues_snapshot(
    project_key: Option<String>,
    db: tauri::State<'_, WorkspaceDbStore>,
) -> Result<IssueWorkspaceSnapshot, String> {
    let pool = db.pool().await?;
    repository::list_snapshot(pool, project_key.as_deref()).await
}

#[tauri::command]
pub async fn create_issue(
    input: CreateIssueInput,
    db: tauri::State<'_, WorkspaceDbStore>,
) -> Result<IssueRecord, String> {
    let pool = db.pool().await?;
    repository::create_issue(pool, input).await
}

#[tauri::command]
pub async fn update_issue(
    input: UpdateIssueInput,
    db: tauri::State<'_, WorkspaceDbStore>,
) -> Result<IssueRecord, String> {
    let pool = db.pool().await?;
    repository::update_issue(pool, input).await
}

#[tauri::command]
pub async fn delete_issue(
    id: String,
    db: tauri::State<'_, WorkspaceDbStore>,
) -> Result<(), String> {
    let pool = db.pool().await?;
    repository::delete_issue(pool, &id).await
}

#[tauri::command]
pub async fn create_issue_cycle(
    input: CreateCycleInput,
    db: tauri::State<'_, WorkspaceDbStore>,
) -> Result<IssueCycleRecord, String> {
    let pool = db.pool().await?;
    repository::create_cycle(pool, input).await
}

#[tauri::command]
pub async fn update_issue_cycle_status(
    id: String,
    status: CycleStatus,
    db: tauri::State<'_, WorkspaceDbStore>,
) -> Result<(), String> {
    let pool = db.pool().await?;
    repository::update_cycle_status(pool, &id, status).await
}

#[tauri::command]
pub async fn delete_issue_cycle(
    id: String,
    db: tauri::State<'_, WorkspaceDbStore>,
) -> Result<(), String> {
    let pool = db.pool().await?;
    repository::delete_cycle(pool, &id).await
}
