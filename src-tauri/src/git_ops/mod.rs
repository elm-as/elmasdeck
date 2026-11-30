pub mod git_cli;
mod secret_guard;
mod status_parser;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use git_cli::{run_gh, run_git};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitChangedFile {
    pub path: String,
    pub code: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRepoStatus {
    pub is_repo: bool,
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub remote_url: Option<String>,
    pub changed: Vec<GitChangedFile>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitPushRequest {
    pub path: String,
    pub message: Option<String>,
    pub new_branch: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishRepoRequest {
    pub path: String,
    pub repo_name: String,
    pub visibility: String,
}

/// Returns branch, upstream divergence, remote and changed files for a project folder.
#[tauri::command]
pub async fn git_repo_status(path: String) -> Result<GitRepoStatus, String> {
    read_status(&project_dir(&path)?).await
}

/// Optionally switches to a new branch, commits every change (blocked if secrets are detected),
/// then pushes the current branch to `origin`, creating the upstream when needed.
#[tauri::command]
pub async fn git_commit_and_push(request: CommitPushRequest) -> Result<GitRepoStatus, String> {
    let dir = project_dir(&request.path)?;
    if let Some(branch) = non_empty(request.new_branch.as_deref()) {
        create_branch(&dir, branch).await?;
    }

    let status = read_status(&dir).await?;
    if !status.changed.is_empty() {
        commit_all(&dir, request.message.as_deref(), &status.changed).await?;
    }
    push_current_branch(&dir).await?;
    read_status(&dir).await
}

/// Initializes a repository if needed, makes the first commit and publishes it on GitHub via `gh`.
#[tauri::command]
pub async fn git_publish_repo(request: PublishRepoRequest) -> Result<GitRepoStatus, String> {
    let dir = project_dir(&request.path)?;
    validate_repo_name(&request.repo_name)?;
    let visibility_flag = if request.visibility == "public" { "--public" } else { "--private" };

    secret_guard::ensure_gitignore(&dir)?;
    if !dir.join(".git").exists() {
        run_git(&dir, &["init", "-b", "main"]).await?;
    }

    let status = read_status(&dir).await?;
    if status.remote_url.is_some() {
        return Err("Ce projet a déjà un dépôt distant 'origin'.".to_string());
    }
    if !status.changed.is_empty() {
        commit_all(&dir, Some("Initial commit"), &status.changed).await?;
    }

    let args = [
        "repo", "create", request.repo_name.as_str(), visibility_flag,
        "--source", ".", "--remote", "origin", "--push",
    ];
    run_gh(&dir, &args).await?;
    read_status(&dir).await
}

async fn read_status(dir: &Path) -> Result<GitRepoStatus, String> {
    if !dir.join(".git").exists() {
        return Ok(GitRepoStatus::default());
    }
    let raw = run_git(dir, &["status", "--porcelain=v1", "--branch", "-uall"]).await?;
    let mut status = status_parser::parse_porcelain(&raw);
    status.remote_url = run_git(dir, &["remote", "get-url", "origin"]).await.ok();
    Ok(status)
}

async fn commit_all(dir: &Path, message: Option<&str>, changed: &[GitChangedFile]) -> Result<(), String> {
    let message = non_empty(message).ok_or_else(|| "Message de commit requis.".to_string())?;
    let paths: Vec<String> = changed.iter().map(|file| file.path.clone()).collect();
    let sensitive = secret_guard::find_sensitive_paths(&paths);
    if !sensitive.is_empty() {
        return Err(format!(
            "Commit bloqué, fichiers sensibles détectés : {}. Ajoute-les au .gitignore.",
            sensitive.join(", ")
        ));
    }
    run_git(dir, &["add", "-A"]).await?;
    run_git(dir, &["commit", "-m", message]).await?;
    Ok(())
}

async fn create_branch(dir: &Path, branch: &str) -> Result<(), String> {
    run_git(dir, &["check-ref-format", "--branch", branch])
        .await
        .map_err(|_| format!("Nom de branche invalide : {}", branch))?;
    run_git(dir, &["switch", "-c", branch]).await?;
    Ok(())
}

async fn push_current_branch(dir: &Path) -> Result<(), String> {
    let status = read_status(dir).await?;
    let branch = status
        .branch
        .ok_or_else(|| "Branche introuvable (HEAD détaché).".to_string())?;
    if status.remote_url.is_none() {
        return Err("Aucun dépôt distant. Publie d'abord le projet sur GitHub.".to_string());
    }
    if status.upstream.is_some() {
        run_git(dir, &["push"]).await?;
        return Ok(());
    }
    run_git(dir, &["push", "-u", "origin", &branch]).await?;
    Ok(())
}

fn project_dir(path: &str) -> Result<PathBuf, String> {
    let dir = PathBuf::from(path);
    if !dir.is_dir() {
        return Err(format!("Dossier introuvable : {}", path));
    }
    Ok(dir)
}

fn validate_repo_name(name: &str) -> Result<(), String> {
    let is_valid = !name.is_empty()
        && name.len() <= 100
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if is_valid {
        return Ok(());
    }
    Err("Nom de dépôt invalide (lettres, chiffres, - _ . uniquement).".to_string())
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|v| !v.is_empty())
}
