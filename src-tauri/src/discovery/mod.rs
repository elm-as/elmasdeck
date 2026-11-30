pub mod detectors;
pub mod env_parser;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use tokio::process::Command;

use crate::data_source::config_store::{connections_file_path, load_connections_from_path};
use crate::data_source::types::DiscoveredDatabase;
use detectors::{parse_env_file_candidates, scan_workspace_root, DetectedCandidate};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Conserve en RAM Rust les candidats détectés (et leurs secrets) avant validation utilisateur.
#[derive(Default)]
pub struct DiscoveryState {
    candidates: Mutex<HashMap<String, DetectedCandidate>>,
}

impl DiscoveryState {
    pub fn store_candidates(&self, items: Vec<DetectedCandidate>) -> Vec<DiscoveredDatabase> {
        let existing_paths = load_connected_paths();
        let mut guard = self.candidates.lock().unwrap_or_else(|e| e.into_inner());
        let mut out = Vec::with_capacity(items.len());

        for mut item in items {
            item.metadata.already_connected = existing_paths
                .iter()
                .any(|p| p == &item.metadata.project_path && !p.is_empty());
            out.push(item.metadata.clone());
            guard.insert(item.metadata.candidate_id.clone(), item);
        }
        out
    }

    pub fn get_candidate(&self, candidate_id: &str) -> Option<DetectedCandidate> {
        self.candidates
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(candidate_id)
            .cloned()
    }
}

fn load_connected_paths() -> Vec<String> {
    let Ok(path) = connections_file_path() else {
        return Vec::new();
    };
    load_connections_from_path(&path)
        .unwrap_or_default()
        .into_iter()
        .map(|p| p.project_path)
        .collect()
}

/// Scanne les racines de workspaces configurées pour découvrir les BD (sans se connecter).
#[tauri::command]
pub fn scan_workspace_databases(
    roots: Vec<String>,
    state: tauri::State<'_, DiscoveryState>,
) -> Result<Vec<DiscoveredDatabase>, String> {
    let mut found = Vec::new();
    for root in roots {
        let trimmed = root.trim();
        if trimmed.is_empty() {
            continue;
        }
        found.extend(scan_workspace_root(&PathBuf::from(trimmed)));
    }
    Ok(state.store_candidates(found))
}

/// Importe et analyse un fichier `.env*` choisi par l'utilisateur sans exposer les secrets au front.
#[tauri::command]
pub fn import_env_file(
    path: String,
    project_name: Option<String>,
    state: tauri::State<'_, DiscoveryState>,
) -> Result<Vec<DiscoveredDatabase>, String> {
    let file_path = PathBuf::from(path.trim());
    if !file_path.is_file() {
        return Err("Le fichier .env sélectionné est introuvable".into());
    }
    let fallback_name = file_path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("Projet importé")
        .to_string();
    let label = project_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_name);

    let candidates = parse_env_file_candidates(&file_path, &label);
    if candidates.is_empty() {
        return Err("Aucune variable DATABASE_URL / SUPABASE_URL détectée dans ce fichier".into());
    }
    Ok(state.store_candidates(candidates))
}

const ENV_PICKER_SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Application]::EnableVisualStyles()
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = "Importer un fichier .env de projet"
$dlg.Filter = "Fichiers env (.env*)|.env*|Tous les fichiers (*.*)|*.*"
$result = $dlg.ShowDialog()
if ($result -eq [System.Windows.Forms.DialogResult]::OK) { Write-Output $dlg.FileName }
$dlg.Dispose()
"#;

/// Ouvre le sélecteur natif Windows pour choisir un fichier `.env*`.
#[tauri::command]
pub async fn pick_env_file() -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-STA", "-Command", ENV_PICKER_SCRIPT])
            .creation_flags(CREATE_NO_WINDOW);
        let output = cmd
            .output()
            .await
            .map_err(|e| format!("Impossible d'ouvrir le sélecteur .env : {e}"))?;
        if !output.status.success() {
            return Err("Échec ouverture sélecteur de fichier".into());
        }
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Ok(if chosen.is_empty() { None } else { Some(chosen) });
    }
    #[cfg(not(windows))]
    {
        Err("Sélecteur natif supporté uniquement sous Windows".into())
    }
}
