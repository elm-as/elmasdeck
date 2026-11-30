mod repository;
pub mod types;

#[cfg(test)]
mod tests;

use tauri::State;

use crate::workspace_db::WorkspaceDbStore;

use self::types::{
    CreateDocPageInput, DocPageDetail, DocPageSummary, SaveDocBlocksInput, UpdateDocPageInput,
};

/// Liste les pages documentaires persistées dans `workspace.sqlite`.
#[tauri::command]
pub async fn list_doc_pages(
    store: State<'_, WorkspaceDbStore>,
    project_key: Option<String>,
) -> Result<Vec<DocPageSummary>, String> {
    let pool = store.pool().await?;
    repository::list_pages(pool, project_key.as_deref()).await
}

/// Charge une page documentaire et l'ensemble ordonné de ses blocs.
#[tauri::command]
pub async fn get_doc_page(
    store: State<'_, WorkspaceDbStore>,
    page_id: String,
) -> Result<DocPageDetail, String> {
    let pool = store.pool().await?;
    repository::get_page_detail(pool, &page_id).await
}

/// Crée une page documentaire (racine ou sous-page) avec un premier bloc texte.
#[tauri::command]
pub async fn create_doc_page(
    store: State<'_, WorkspaceDbStore>,
    input: CreateDocPageInput,
) -> Result<DocPageDetail, String> {
    let pool = store.pool().await?;
    repository::create_page(pool, input).await
}

/// Met à jour le titre, projet, icône ou statut épinglé d'une page.
#[tauri::command]
pub async fn update_doc_page(
    store: State<'_, WorkspaceDbStore>,
    input: UpdateDocPageInput,
) -> Result<DocPageSummary, String> {
    let pool = store.pool().await?;
    repository::update_page(pool, input).await
}

/// Enregistre atomiquement l'ordre et le contenu des blocs d'une page.
#[tauri::command]
pub async fn save_doc_blocks(
    store: State<'_, WorkspaceDbStore>,
    input: SaveDocBlocksInput,
) -> Result<DocPageDetail, String> {
    let pool = store.pool().await?;
    repository::save_blocks(pool, input).await
}

/// Supprime une page ainsi que ses sous-pages et blocs associés.
#[tauri::command]
pub async fn delete_doc_page(
    store: State<'_, WorkspaceDbStore>,
    page_id: String,
) -> Result<(), String> {
    let pool = store.pool().await?;
    repository::delete_page(pool, &page_id).await
}
