use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Feature flags controlling visibility and activity of toggleable ElmasDeck modules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EnabledModulesDto {
    pub netlify: bool,
    pub cloud: bool,
    pub spotify: bool,
    pub discord: bool,
}

impl Default for EnabledModulesDto {
    fn default() -> Self {
        Self {
            netlify: true,
            cloud: true,
            spotify: true,
            discord: true,
        }
    }
}

/// Configured workspace entry persisted inside application settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEntry {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub default_ide: String,
}

/// Persistent desktop application settings matching the frontend `AppSettingsDto` contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettingsDto {
    pub workspaces: Vec<WorkspaceEntry>,
    pub active_workspace_id: Option<String>,
    pub theme: String,
    pub enabled_modules: EnabledModulesDto,
    pub onboarding_completed: bool,
}

impl Default for AppSettingsDto {
    fn default() -> Self {
        Self {
            workspaces: Vec::new(),
            active_workspace_id: None,
            theme: "dark".to_string(),
            enabled_modules: EnabledModulesDto::default(),
            onboarding_completed: false,
        }
    }
}

const FOLDER_PICKER_SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Application]::EnableVisualStyles()
$owner = New-Object System.Windows.Forms.Form -Property @{ TopMost = $true; ShowInTaskbar = $false; Opacity = 0; StartPosition = 'CenterScreen' }
$dlg = New-Object System.Windows.Forms.FolderBrowserDialog
$dlg.Description = "Sélectionner le dossier racine du workspace"
if ($dlg.PSObject.Properties['UseDescriptionForTitle']) { $dlg.UseDescriptionForTitle = $true }
$dlg.ShowNewFolderButton = $true
$result = $dlg.ShowDialog($owner)
$selected = if ($result -eq [System.Windows.Forms.DialogResult]::OK) { $dlg.SelectedPath } else { "" }
$dlg.Dispose()
$owner.Dispose()
if ($selected) { Write-Output $selected }
"#;

/// Normalizes persisted settings values (validates theme token and trims optional IDs).
pub fn normalize_settings(mut settings: AppSettingsDto) -> AppSettingsDto {
    let is_light = settings.theme.trim().eq_ignore_ascii_case("light");
    settings.theme = if is_light {
        "light".to_string()
    } else {
        "dark".to_string()
    };
    settings.active_workspace_id = settings
        .active_workspace_id
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty());
    settings
}

fn settings_file_path() -> Result<PathBuf, String> {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("HOME"))
        .map_err(|_| "Dossier de configuration introuvable".to_string())?;
    Ok(PathBuf::from(base).join("ElmasDeck").join("settings.json"))
}

/// Loads `AppSettingsDto` from an explicit file path, returning defaults when missing or invalid.
pub fn load_settings_from_path(path: &Path) -> AppSettingsDto {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppSettingsDto::default();
    };
    let parsed = serde_json::from_str::<AppSettingsDto>(&raw).unwrap_or_default();
    normalize_settings(parsed)
}

/// Writes normalized `AppSettingsDto` JSON to an explicit file path.
pub fn save_settings_to_path(path: &Path, settings: &AppSettingsDto) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Erreur création dossier : {}", e))?;
    }
    let normalized = normalize_settings(settings.clone());
    let payload = serde_json::to_string_pretty(&normalized)
        .map_err(|e| format!("Erreur sérialisation paramètres : {}", e))?;
    fs::write(path, payload).map_err(|e| format!("Erreur sauvegarde paramètres : {}", e))
}

/// Loads persisted ElmasDeck settings from `%APPDATA%\ElmasDeck\settings.json`.
#[tauri::command]
pub fn load_app_settings() -> Result<AppSettingsDto, String> {
    let path = settings_file_path()?;
    Ok(load_settings_from_path(&path))
}

/// Saves ElmasDeck settings to `%APPDATA%\ElmasDeck\settings.json`.
#[tauri::command]
pub fn save_app_settings(settings: AppSettingsDto) -> Result<(), String> {
    let path = settings_file_path()?;
    save_settings_to_path(&path, &settings)
}

/// Opens a native Windows folder selection dialog and returns the chosen path, or `None` if cancelled.
#[tauri::command]
pub async fn pick_workspace_folder() -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-STA",
            "-Command",
            FOLDER_PICKER_SCRIPT,
        ])
        .creation_flags(CREATE_NO_WINDOW);

        let output = cmd
            .output()
            .await
            .map_err(|e| format!("Impossible d'ouvrir le sélecteur de dossier : {}", e))?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(if err.is_empty() {
                "Le sélecteur de dossier a échoué".to_string()
            } else {
                err
            });
        }
        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if selected.is_empty() {
            return Ok(None);
        }
        Ok(Some(selected))
    }
    #[cfg(not(windows))]
    {
        Err("Sélecteur de dossier natif supporté uniquement sous Windows".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System time after epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "elmasdeck_settings_test_{}_{}_{}",
            label,
            std::process::id(),
            nanos
        ))
    }

    #[test]
    fn default_app_settings_match_contract() {
        let defaults = AppSettingsDto::default();
        assert!(defaults.workspaces.is_empty());
        assert!(defaults.active_workspace_id.is_none());
        assert_eq!(defaults.theme, "dark");
        assert!(defaults.enabled_modules.netlify);
        assert!(defaults.enabled_modules.cloud);
        assert!(defaults.enabled_modules.spotify);
        assert!(defaults.enabled_modules.discord);
        assert!(!defaults.onboarding_completed);
    }

    #[test]
    fn settings_json_uses_camel_case_and_defaults_missing_fields() {
        let settings = AppSettingsDto {
            workspaces: vec![WorkspaceEntry {
                id: "ws-1".to_string(),
                name: "Client".to_string(),
                root_path: r"D:\Work".to_string(),
                default_ide: "agy".to_string(),
            }],
            active_workspace_id: Some("ws-1".to_string()),
            theme: "light".to_string(),
            enabled_modules: EnabledModulesDto {
                netlify: true,
                cloud: false,
                spotify: true,
                discord: false,
            },
            onboarding_completed: true,
        };

        let json = serde_json::to_string(&settings).expect("Serialize settings");
        assert!(json.contains("\"activeWorkspaceId\":\"ws-1\""));
        assert!(json.contains("\"enabledModules\""));
        assert!(json.contains("\"onboardingCompleted\":true"));
        assert!(json.contains("\"rootPath\""));
        assert!(json.contains("\"defaultIde\":\"agy\""));

        let partial: AppSettingsDto =
            serde_json::from_str(r#"{"theme":"light"}"#).expect("Deserialize partial JSON");
        assert_eq!(partial.theme, "light");
        assert!(partial.enabled_modules.netlify);
        assert!(partial.enabled_modules.discord);
        assert!(!partial.onboarding_completed);
    }

    #[test]
    fn normalize_settings_clamps_invalid_theme_and_blank_workspace_id() {
        let normalized = normalize_settings(AppSettingsDto {
            active_workspace_id: Some("   ".to_string()),
            theme: "purple-neon".to_string(),
            ..AppSettingsDto::default()
        });
        assert_eq!(normalized.theme, "dark");
        assert!(normalized.active_workspace_id.is_none());
    }

    #[test]
    fn save_and_load_round_trip_in_temp_dir() {
        let dir = unique_temp_dir("roundtrip");
        let file = dir.join("ElmasDeck").join("settings.json");

        let expected = AppSettingsDto {
            workspaces: vec![WorkspaceEntry {
                id: "ws-main".to_string(),
                name: "Main".to_string(),
                root_path: r"C:\Dev".to_string(),
                default_ide: "code".to_string(),
            }],
            active_workspace_id: Some("ws-main".to_string()),
            theme: "light".to_string(),
            enabled_modules: EnabledModulesDto {
                netlify: false,
                cloud: true,
                spotify: true,
                discord: false,
            },
            onboarding_completed: true,
        };

        save_settings_to_path(&file, &expected).expect("Save settings");
        let loaded = load_settings_from_path(&file);
        assert_eq!(loaded, expected);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_missing_or_corrupt_file_returns_defaults() {
        let dir = unique_temp_dir("corrupt");
        let missing = dir.join("missing.json");
        assert_eq!(load_settings_from_path(&missing), AppSettingsDto::default());

        fs::create_dir_all(&dir).expect("Create temp dir");
        let corrupt = dir.join("corrupt.json");
        fs::write(&corrupt, "{not valid json").expect("Write corrupt file");
        assert_eq!(load_settings_from_path(&corrupt), AppSettingsDto::default());

        let _ = fs::remove_dir_all(&dir);
    }
}
