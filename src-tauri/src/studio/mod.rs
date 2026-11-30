use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectTodo {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub due_date: Option<String>,
    pub priority: String,
    #[serde(default)]
    pub stage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectVideo {
    pub id: String,
    pub youtube_id: String,
    pub url: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPhoto {
    pub id: String,
    pub src: String,
    pub caption: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMeta {
    pub summary: String,
    pub status: String,
    pub due_date: Option<String>,
    pub cover_image: Option<String>,
    pub accent_color: Option<String>,
    pub todos: Vec<ProjectTodo>,
    pub videos: Vec<ProjectVideo>,
    pub photos: Vec<ProjectPhoto>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudioData {
    pub projects: HashMap<String, ProjectMeta>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProjectMetaRequest {
    pub project_id: String,
    pub meta: ProjectMeta,
}

fn studio_file_path() -> Result<PathBuf, String> {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("HOME"))
        .map_err(|_| "Dossier de configuration introuvable".to_string())?;
    Ok(PathBuf::from(base).join("ElmasDeck").join("studio.json"))
}

fn read_studio() -> StudioData {
    let Ok(path) = studio_file_path() else {
        return StudioData::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return StudioData::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn write_studio(data: &StudioData) -> Result<(), String> {
    let path = studio_file_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Dossier config inaccessible : {}", e))?;
    }
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| format!("Impossible d'enregistrer studio.json : {}", e))
}

/// Loads all saved project sheets (notes, todos, deadlines, YouTube videos, photos).
#[tauri::command]
pub fn load_studio_data() -> StudioData {
    read_studio()
}

/// Persists updates to a single project's sheet and returns the saved entry.
#[tauri::command]
pub fn save_project_meta(request: SaveProjectMetaRequest) -> Result<ProjectMeta, String> {
    let mut data = read_studio();
    data.projects
        .insert(request.project_id, request.meta.clone());
    write_studio(&data)?;
    Ok(request.meta)
}
