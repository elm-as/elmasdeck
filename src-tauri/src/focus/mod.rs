mod repository;
pub mod types;

#[cfg(test)]
mod tests;

use tauri::State;

use crate::workspace_db::WorkspaceDbStore;

use self::types::{FocusSessionRecord, FocusSummary, LogFocusSessionInput};

/// Retourne la synthèse Focus du jour, la série active et les dernières sessions.
#[tauri::command]
pub async fn fetch_focus_summary(store: State<'_, WorkspaceDbStore>) -> Result<FocusSummary, String> {
    let pool = store.pool().await?;
    repository::fetch_summary(pool).await
}

/// Persiste une session Focus terminée ou interrompue dans `workspace.sqlite`.
#[tauri::command]
pub async fn log_focus_session(
    store: State<'_, WorkspaceDbStore>,
    input: LogFocusSessionInput,
) -> Result<FocusSessionRecord, String> {
    let pool = store.pool().await?;
    repository::log_session(pool, input).await
}

/// Supprime une session Focus de l'historique local.
#[tauri::command]
pub async fn delete_focus_session(
    store: State<'_, WorkspaceDbStore>,
    id: String,
) -> Result<(), String> {
    let pool = store.pool().await?;
    repository::delete_session(pool, &id).await
}
