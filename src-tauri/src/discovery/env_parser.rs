use std::collections::HashMap;
use std::path::Path;

use sha2::{Digest, Sha256};
use url::Url;

use crate::data_source::config_store::SecretPayload;
use crate::data_source::types::{DataSourceKind, DiscoveredDatabase};

use super::detectors::DetectedCandidate;

pub(crate) fn parse_dotenv_map(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let clean = trimmed.strip_prefix("export ").unwrap_or(trimmed);
        let Some((key, val)) = clean.split_once('=') else {
            continue;
        };
        let v = val.trim().trim_matches('"').trim_matches('\'').to_string();
        map.insert(key.trim().to_string(), v);
    }
    map
}

pub(crate) fn classify_connection_url(raw: &str) -> (DataSourceKind, String) {
    let low = raw.to_ascii_lowercase();
    let kind = if low.starts_with("mysql://") {
        DataSourceKind::Mysql
    } else if low.starts_with("sqlite") || low.ends_with(".db") || low.ends_with(".sqlite") {
        DataSourceKind::Sqlite
    } else {
        DataSourceKind::Postgres
    };
    let summary = match Url::parse(raw) {
        Ok(u) => {
            let host = u.host_str().unwrap_or("localhost");
            let port = u.port().map(|p| format!(":{p}")).unwrap_or_default();
            let db = u.path().trim_start_matches('/');
            format!("{host}{port}/{db}")
        }
        Err(_) => "URL locale".to_string(),
    };
    (kind, summary)
}

pub(crate) fn summarize_http_host(raw: &str) -> String {
    Url::parse(raw)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| "Supabase REST".into())
}

pub(crate) fn make_candidate_id(path: &str, source: &str, key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{path}|{source}|{key}"));
    let digest = hasher.finalize();
    let hex: String = digest[..6].iter().map(|b| format!("{b:02x}")).collect();
    format!("cand-{hex}")
}

pub(crate) fn build_hint_candidate(
    project_name: &str,
    project_dir: &Path,
    detected_from: &str,
    kind: DataSourceKind,
    host_summary: &str,
) -> DetectedCandidate {
    let dir_str = project_dir.to_string_lossy().to_string();
    DetectedCandidate {
        metadata: DiscoveredDatabase {
            candidate_id: make_candidate_id(&dir_str, detected_from, "hint"),
            suggested_name: project_name.to_string(),
            kind,
            project_path: dir_str,
            detected_from: detected_from.to_string(),
            env_var_names: Vec::new(),
            host_summary: host_summary.to_string(),
            has_credentials: false,
            already_connected: false,
        },
        secret: SecretPayload {
            connection_url: None,
            supabase_url: None,
            supabase_key: None,
        },
    }
}

pub(crate) fn parse_docker_compose_hint(path: &Path, project_name: &str) -> Option<DetectedCandidate> {
    let raw = std::fs::read_to_string(path).ok()?.to_ascii_lowercase();
    let kind = if raw.contains("postgres") {
        DataSourceKind::Postgres
    } else if raw.contains("mysql") || raw.contains("mariadb") {
        DataSourceKind::Mysql
    } else {
        return None;
    };
    let dir = path.parent().unwrap_or(path);
    let file = path.file_name().and_then(|n| n.to_str()).unwrap_or("docker-compose.yml");
    Some(build_hint_candidate(
        project_name,
        dir,
        file,
        kind,
        "Service conteneur Docker détecté",
    ))
}
