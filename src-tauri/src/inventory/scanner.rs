use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::stack_detection::{
    detect_local_admin_route, detect_non_node_stacks, infer_fallback_dev_command,
    inspect_package_json,
};
use super::{GitInfo, ProjectEntry};
use crate::git_ops::git_cli::run_git;

const IGNORED_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    ".netlify",
    "target",
    ".svelte-kit",
    "build",
    "dist",
    ".next",
    ".dart_tool",
    "__pycache__",
    ".venv",
    "venv",
];

/// Validates and resolves the explicit workspace root directory (no hardcoded fallback).
pub fn resolve_workspace_root(root_path: Option<String>) -> Result<PathBuf, String> {
    let Some(raw) = root_path else {
        return Err("Aucun dossier workspace configuré.".to_string());
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Aucun dossier workspace configuré.".to_string());
    }
    let candidate = PathBuf::from(trimmed);
    if !candidate.is_dir() {
        return Err(format!("Dossier introuvable : {}", trimmed));
    }
    Ok(candidate)
}

pub async fn scan_directory(root: &Path) -> Result<Vec<ProjectEntry>, String> {
    let candidate_dirs = collect_project_dirs(root)?;
    let mut handles = Vec::with_capacity(candidate_dirs.len());

    for dir in candidate_dirs {
        let root_owned = root.to_path_buf();
        handles.push(tokio::spawn(async move {
            inspect_project_dir(&root_owned, &dir).await
        }));
    }

    let mut projects = Vec::new();
    for handle in handles {
        if let Ok(Some(entry)) = handle.await {
            projects.push(entry);
        }
    }
    projects.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(projects)
}

fn collect_project_dirs(root: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(root)
        .map_err(|e| format!("Erreur lecture dossier {}: {}", root.display(), e))?;

    let mut dirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() || is_ignored_dir(&path) {
            continue;
        }
        if has_nested_netlify_projects(&path) {
            collect_nested_dirs(&path, &mut dirs);
            continue;
        }
        dirs.push(path);
    }
    Ok(dirs)
}

// Folders like `DM_DD/` group several deployable sites: list their children instead.
fn has_nested_netlify_projects(parent: &Path) -> bool {
    let Ok(sub_entries) = fs::read_dir(parent) else {
        return false;
    };
    sub_entries.flatten().any(|sub| {
        let sub_path = sub.path();
        sub_path.is_dir()
            && !is_ignored_dir(&sub_path)
            && (sub_path.join(".netlify").is_dir() || sub_path.join("netlify.toml").is_file())
    })
}

fn collect_nested_dirs(parent: &Path, out: &mut Vec<PathBuf>) {
    let Ok(sub_entries) = fs::read_dir(parent) else {
        return;
    };
    for sub in sub_entries.flatten() {
        let sub_path = sub.path();
        if sub_path.is_dir() && !is_ignored_dir(&sub_path) {
            out.push(sub_path);
        }
    }
}

fn is_ignored_dir(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return true;
    };
    name.starts_with('.') || IGNORED_DIRS.contains(&name)
}

async fn inspect_project_dir(root: &Path, dir: &Path) -> Option<ProjectEntry> {
    let name = dir.file_name()?.to_string_lossy().to_string();
    let relative_path = dir
        .strip_prefix(root)
        .unwrap_or(dir)
        .to_string_lossy()
        .replace('\\', "/");

    let netlify_site_id = read_netlify_site_id(dir);
    let has_netlify_toml = dir.join("netlify.toml").is_file();
    let has_admin_route = detect_local_admin_route(dir);
    let (pkg_stacks, scripts, pkg_dev_cmd) = inspect_package_json(dir);

    let mut stacks = detect_non_node_stacks(dir);
    stacks.extend(pkg_stacks);
    if netlify_site_id.is_some() || has_netlify_toml {
        stacks.push("Netlify".to_string());
    }
    if stacks.is_empty() {
        stacks.push("Local".to_string());
    }

    let dev_command = pkg_dev_cmd.or_else(|| infer_fallback_dev_command(dir, &stacks));
    let git = if dir.join(".git").exists() {
        Some(read_git_info(dir).await)
    } else {
        None
    };

    Some(ProjectEntry {
        id: relative_path.clone(),
        name,
        path: dir.to_string_lossy().to_string(),
        relative_path,
        stacks,
        netlify_site_id,
        has_netlify_toml,
        has_admin_route,
        admin_path: has_admin_route.then(|| "/admin".to_string()),
        dev_command,
        scripts,
        git,
    })
}

fn read_netlify_site_id(dir: &Path) -> Option<String> {
    let raw = fs::read_to_string(dir.join(".netlify").join("state.json")).ok()?;
    let json: Value = serde_json::from_str(&raw).ok()?;
    json.get("siteId").and_then(|v| v.as_str()).map(String::from)
}

async fn read_git_info(dir: &Path) -> GitInfo {
    let branch = run_git(dir, &["rev-parse", "--abbrev-ref", "HEAD"])
        .await
        .unwrap_or_else(|_| "unknown".to_string());
    let dirty_count = run_git(dir, &["status", "--porcelain"])
        .await
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();

    let log_out = run_git(dir, &["log", "-1", "--format=%s\t%cr"])
        .await
        .unwrap_or_default();
    let mut parts = log_out.splitn(2, '\t');

    GitInfo {
        branch,
        dirty_count,
        last_commit_message: parts.next().unwrap_or("").trim().to_string(),
        last_commit_relative: parts.next().unwrap_or("").trim().to_string(),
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
            "elmasdeck_scanner_test_{}_{}_{}",
            label,
            std::process::id(),
            nanos
        ))
    }

    #[test]
    fn rejects_none_and_whitespace_workspace_roots() {
        assert_eq!(
            resolve_workspace_root(None),
            Err("Aucun dossier workspace configuré.".to_string())
        );
        assert_eq!(
            resolve_workspace_root(Some("   \t ".to_string())),
            Err("Aucun dossier workspace configuré.".to_string())
        );
    }

    #[test]
    fn rejects_missing_directory_and_accepts_existing_temp_dir() {
        let missing = unique_temp_dir("missing");
        let missing_err = resolve_workspace_root(Some(missing.to_string_lossy().to_string()))
            .expect_err("Nonexistent directory must fail");
        assert!(missing_err.contains("Dossier introuvable"));

        let existing = unique_temp_dir("valid");
        fs::create_dir_all(&existing).expect("Create temp workspace dir");
        let resolved = resolve_workspace_root(Some(format!("  {}  ", existing.display())))
            .expect("Existing directory should resolve");
        assert_eq!(resolved, existing);
        let _ = fs::remove_dir_all(&existing);
    }
}
