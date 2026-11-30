use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::data_source::config_store::SecretPayload;
use crate::data_source::types::{DataSourceKind, DiscoveredDatabase};

use super::env_parser::{
    build_hint_candidate, classify_connection_url, make_candidate_id, parse_docker_compose_hint,
    parse_dotenv_map, summarize_http_host,
};

/// Candidat interne combinant les métadonnées visibles et le secret conservé en RAM Rust.
#[derive(Debug, Clone)]
pub struct DetectedCandidate {
    pub metadata: DiscoveredDatabase,
    pub secret: SecretPayload,
}

const SKIP_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    "dist",
    "build",
    ".svelte-kit",
    ".next",
    ".venv",
    "venv",
];

/// Scanne un dossier racine de workspace (profondeur bornée) pour détecter les BD de projets.
pub fn scan_workspace_root(root: &Path) -> Vec<DetectedCandidate> {
    if !root.is_dir() {
        return Vec::new();
    }
    let mut results = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return results;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && !is_skipped_dir(&path) {
            let project_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Projet")
                .to_string();
            scan_project_dir(&path, &project_name, 0, &mut results);
        }
    }
    results
}

fn is_skipped_dir(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|name| SKIP_DIRS.contains(&name))
}

fn scan_project_dir(
    dir: &Path,
    project_name: &str,
    depth: u8,
    out: &mut Vec<DetectedCandidate>,
) {
    if depth > 2 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !is_skipped_dir(&path) {
                scan_project_dir(&path, project_name, depth + 1, out);
            }
            continue;
        }
        detect_file_candidate(&path, project_name, out);
    }
}

fn detect_file_candidate(path: &Path, project_name: &str, out: &mut Vec<DetectedCandidate>) {
    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    let lower = file_name.to_ascii_lowercase();
    let project_root = path.parent().unwrap_or(path);

    if lower.starts_with(".env") && !lower.ends_with(".example") && !lower.ends_with(".sample") {
        out.extend(parse_env_file_candidates(path, project_name));
        return;
    }
    if lower.ends_with(".sqlite") || lower.ends_with(".sqlite3") || lower.ends_with(".db") {
        out.push(build_sqlite_candidate(path, project_name));
        return;
    }
    if lower == "config.toml"
        && path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("supabase")
    {
        out.push(build_hint_candidate(
            project_name,
            project_root.parent().unwrap_or(project_root),
            "supabase/config.toml",
            DataSourceKind::Postgres,
            "127.0.0.1:54322 (Supabase local)",
        ));
        return;
    }
    if lower == "schema.prisma"
        || lower.starts_with("drizzle.config")
        || lower.starts_with("knexfile")
        || lower == "alembic.ini"
    {
        out.push(build_hint_candidate(
            project_name,
            project_root,
            file_name,
            DataSourceKind::Postgres,
            "Configuration ORM détectée (valider .env)",
        ));
        return;
    }
    if lower.starts_with("docker-compose") && (lower.ends_with(".yml") || lower.ends_with(".yaml")) {
        if let Some(cand) = parse_docker_compose_hint(path, project_name) {
            out.push(cand);
        }
    }
}

/// Analyse un fichier `.env` explicite sans jamais exposer les valeurs secrètes dans `DiscoveredDatabase`.
pub fn parse_env_file_candidates(path: &Path, project_name: &str) -> Vec<DetectedCandidate> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let vars = parse_dotenv_map(&raw);
    let project_dir = path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let detected_from = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(".env")
        .to_string();

    let mut out = Vec::new();
    collect_sql_env_candidate(&vars, project_name, &project_dir, &detected_from, &mut out);
    collect_supabase_env_candidates(&vars, project_name, &project_dir, &detected_from, &mut out);
    out
}

fn collect_sql_env_candidate(
    vars: &HashMap<String, String>,
    project_name: &str,
    project_dir: &str,
    detected_from: &str,
    out: &mut Vec<DetectedCandidate>,
) {
    const SQL_KEYS: &[&str] = &["DATABASE_URL", "POSTGRES_URL", "DIRECT_URL", "MYSQL_URL"];
    for key in SQL_KEYS {
        let Some(val) = vars.get(*key).filter(|v| !v.trim().is_empty()) else {
            continue;
        };
        let (kind, host_summary) = classify_connection_url(val);
        out.push(DetectedCandidate {
            metadata: DiscoveredDatabase {
                candidate_id: make_candidate_id(project_dir, detected_from, key),
                suggested_name: project_name.to_string(),
                kind,
                project_path: project_dir.to_string(),
                detected_from: detected_from.to_string(),
                env_var_names: vec![(*key).to_string()],
                host_summary,
                has_credentials: true,
                already_connected: false,
            },
            secret: SecretPayload {
                connection_url: Some(val.clone()),
                supabase_url: None,
                supabase_key: None,
            },
        });
        break;
    }
}

fn collect_supabase_env_candidates(
    vars: &HashMap<String, String>,
    project_name: &str,
    project_dir: &str,
    detected_from: &str,
    out: &mut Vec<DetectedCandidate>,
) {
    let pairs: &[(&str, &str, &str)] = &[
        ("SUPABASE_URL", "SUPABASE_SERVICE_ROLE_KEY", ""),
        ("NEXT_PUBLIC_SUPABASE_URL", "SUPABASE_SERVICE_ROLE_KEY", ""),
        ("VITE_SUPABASE_URL", "SUPABASE_SERVICE_ROLE_KEY", ""),
        ("DALOAMARKET_URL", "DALOAMARKET_SERVICE_KEY", "DaloaMarket"),
        ("IVOIRETV_URL", "IVOIRETV_SERVICE_KEY", "IvoireTVweb"),
    ];

    for (url_key, key_name, alias) in pairs {
        let Some(url_val) = vars.get(*url_key).filter(|v| v.starts_with("http")) else {
            continue;
        };
        let api_key = vars
            .get(*key_name)
            .or_else(|| vars.get("SUPABASE_KEY"))
            .or_else(|| vars.get("SUPABASE_ANON_KEY"))
            .cloned();
        let has_credentials = api_key.as_ref().is_some_and(|k| !k.is_empty());
        let label = if alias.is_empty() {
            format!("{project_name} (REST)")
        } else {
            (*alias).to_string()
        };

        out.push(DetectedCandidate {
            metadata: DiscoveredDatabase {
                candidate_id: make_candidate_id(project_dir, detected_from, url_key),
                suggested_name: label,
                kind: DataSourceKind::SupabaseRest,
                project_path: project_dir.to_string(),
                detected_from: detected_from.to_string(),
                env_var_names: vec![(*url_key).to_string(), (*key_name).to_string()],
                host_summary: summarize_http_host(url_val),
                has_credentials,
                already_connected: false,
            },
            secret: SecretPayload {
                connection_url: None,
                supabase_url: Some(url_val.clone()),
                supabase_key: api_key,
            },
        });
        if alias.is_empty() {
            break;
        }
    }
}

fn build_sqlite_candidate(path: &Path, project_name: &str) -> DetectedCandidate {
    let full = path.to_string_lossy().to_string();
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("local.sqlite")
        .to_string();
    DetectedCandidate {
        metadata: DiscoveredDatabase {
            candidate_id: make_candidate_id(&full, "sqlite", &name),
            suggested_name: format!("{project_name} ({name})"),
            kind: DataSourceKind::Sqlite,
            project_path: path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            detected_from: name.clone(),
            env_var_names: Vec::new(),
            host_summary: name,
            has_credentials: true,
            already_connected: false,
        },
        secret: SecretPayload {
            connection_url: Some(full),
            supabase_url: None,
            supabase_key: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_env_extracts_metadata_without_exposing_secrets() {
        let dir = std::env::temp_dir().join(format!("elmas_disc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let env_file = dir.join(".env");
        std::fs::write(
            &env_file,
            "DATABASE_URL=postgres://user:supersecret@db.daloa.local:5432/market\n",
        )
        .expect("write env");

        let candidates = parse_env_file_candidates(&env_file, "DaloaMarket");
        assert_eq!(candidates.len(), 1);
        let meta = &candidates[0].metadata;
        assert_eq!(meta.kind, DataSourceKind::Postgres);
        assert_eq!(meta.host_summary, "db.daloa.local:5432/market");
        assert!(meta.has_credentials);
        assert!(!format!("{meta:?}").contains("supersecret"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
