use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::types::{AccessMode, ConnectionProfile, ConnectionStatus, DataSourceKind};

const KEYRING_SERVICE: &str = "elmascore-command-center";

/// Secrets d'une source conservés exclusivement dans le keychain OS (jamais sur disque).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretPayload {
    pub connection_url: Option<String>,
    pub supabase_url: Option<String>,
    pub supabase_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ConnectionsFile {
    #[serde(default)]
    connections: Vec<StoredConnection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct StoredConnection {
    id: String,
    name: String,
    kind: DataSourceKind,
    access_mode: AccessMode,
    source_hint: String,
    project_path: String,
    env_var_names: Vec<String>,
    host_summary: String,
}

impl From<&ConnectionProfile> for StoredConnection {
    fn from(profile: &ConnectionProfile) -> Self {
        Self {
            id: profile.id.clone(),
            name: profile.name.clone(),
            kind: profile.kind,
            access_mode: profile.access_mode,
            source_hint: profile.source_hint.clone(),
            project_path: profile.project_path.clone(),
            env_var_names: profile.env_var_names.clone(),
            host_summary: profile.host_summary.clone(),
        }
    }
}

impl From<StoredConnection> for ConnectionProfile {
    fn from(stored: StoredConnection) -> Self {
        Self {
            id: stored.id,
            name: stored.name,
            kind: stored.kind,
            access_mode: stored.access_mode,
            source_hint: stored.source_hint,
            project_path: stored.project_path,
            env_var_names: stored.env_var_names,
            host_summary: stored.host_summary,
            status: ConnectionStatus::Disconnected,
            last_error: None,
            last_latency_ms: None,
        }
    }
}

pub fn connections_file_path() -> Result<PathBuf, String> {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("HOME"))
        .map_err(|_| "Dossier de configuration introuvable".to_string())?;
    Ok(PathBuf::from(base).join("ElmasDeck").join("connections.toml"))
}

/// Charge les profils de connexion depuis `connections.toml` (sans aucun secret).
pub fn load_connections_from_path(path: &Path) -> Result<Vec<ConnectionProfile>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Lecture connections.toml impossible : {e}"))?;
    let parsed: ConnectionsFile = toml::from_str(&raw)
        .map_err(|e| format!("Analyse connections.toml impossible : {e}"))?;
    Ok(parsed.connections.into_iter().map(Into::into).collect())
}

/// Persiste la liste des profils sans secret dans `connections.toml`.
pub fn save_connections_to_path(
    path: &Path,
    profiles: &[ConnectionProfile],
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Création dossier config impossible : {e}"))?;
    }
    let payload = ConnectionsFile {
        connections: profiles.iter().map(StoredConnection::from).collect(),
    };
    let text = toml::to_string_pretty(&payload)
        .map_err(|e| format!("Sérialisation connections.toml impossible : {e}"))?;
    fs::write(path, text).map_err(|e| format!("Écriture connections.toml impossible : {e}"))
}

/// Enregistre les identifiants dans le keychain natif de l'OS (Windows Credential Manager).
pub fn save_secret_to_keyring(connection_id: &str, secret: &SecretPayload) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, connection_id)
        .map_err(|e| format!("Accès keychain impossible : {e}"))?;
    let serialized = serde_json::to_string(secret)
        .map_err(|e| format!("Sérialisation secret impossible : {e}"))?;
    entry
        .set_password(&serialized)
        .map_err(|e| format!("Écriture keychain impossible : {e}"))
}

/// Lit les identifiants d'une source depuis le keychain OS.
pub fn load_secret_from_keyring(connection_id: &str) -> Result<SecretPayload, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, connection_id)
        .map_err(|e| format!("Accès keychain impossible : {e}"))?;
    let raw = entry
        .get_password()
        .map_err(|e| format!("Secret absent du keychain pour '{connection_id}' : {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("Format secret keychain invalide : {e}"))
}

/// Supprime le secret du keychain OS lors de la suppression d'une source.
pub fn delete_secret_from_keyring(connection_id: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, connection_id)
        .map_err(|e| format!("Accès keychain impossible : {e}"))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(format!("Suppression secret keychain impossible : {err}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connections_toml_roundtrip_stores_no_secrets() {
        let dir = std::env::temp_dir().join(format!("elmas_conn_{}", std::process::id()));
        let file = dir.join("connections.toml");
        let profile = ConnectionProfile {
            id: "daloamarket-pg".into(),
            name: "DaloaMarket".into(),
            kind: DataSourceKind::Postgres,
            access_mode: AccessMode::ReadOnly,
            source_hint: ".env".into(),
            project_path: r"D:\Work\DaloaMarket".into(),
            env_var_names: vec!["DATABASE_URL".into()],
            host_summary: "db.example.supabase.co:5432/postgres".into(),
            status: ConnectionStatus::Connected,
            last_error: None,
            last_latency_ms: Some(42),
        };

        save_connections_to_path(&file, &[profile.clone()]).expect("save toml");
        let raw = fs::read_to_string(&file).expect("read toml");
        assert!(!raw.contains("postgres://"));
        assert!(!raw.contains("password"));

        let loaded = load_connections_from_path(&file).expect("load toml");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, profile.id);
        assert_eq!(loaded[0].access_mode, AccessMode::ReadOnly);

        let _ = fs::remove_dir_all(&dir);
    }
}
