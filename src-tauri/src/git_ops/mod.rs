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

/// Pulls and rebases the current branch against `origin/<branch>`, aborting cleanly if conflicts occur.
#[tauri::command]
pub async fn git_pull_rebase(path: String) -> Result<GitRepoStatus, String> {
    let dir = project_dir(&path)?;
    let status = read_status(&dir).await?;
    if !status.is_repo {
        return Err("Ce dossier ne contient pas de dépôt Git.".to_string());
    }
    if status.remote_url.is_none() {
        return Err("Aucun dépôt distant 'origin' configuré.".to_string());
    }
    let branch = status
        .branch
        .ok_or_else(|| "Branche introuvable (HEAD détaché).".to_string())?;
    pull_rebase_branch(&dir, &branch).await?;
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
    let push_args: &[&str] = if status.upstream.is_some() {
        &["push"]
    } else {
        &["push", "-u", "origin", &branch]
    };

    if let Err(push_err) = run_git(dir, push_args).await {
        if !is_non_fast_forward_error(&push_err) {
            return Err(push_err);
        }
        pull_rebase_branch(dir, &branch).await?;
        run_git(dir, push_args).await?;
    }
    Ok(())
}

async fn pull_rebase_branch(dir: &Path, branch: &str) -> Result<(), String> {
    let args = ["pull", "--rebase", "--autostash", "origin", branch];
    if let Err(err) = run_git(dir, &args).await {
        let _ = run_git(dir, &["rebase", "--abort"]).await;
        return Err(format!(
            "Synchronisation automatique (pull --rebase) annulée suite à un conflit ou une erreur : {err}. Résous le conflit manuellement dans ton terminal."
        ));
    }
    Ok(())
}

pub(crate) fn is_non_fast_forward_error(err: &str) -> bool {
    let lower = err.to_lowercase();
    lower.contains("non-fast-forward")
        || lower.contains("fetch first")
        || lower.contains("[rejected]")
        || lower.contains("behind its remote counterpart")
        || lower.contains("failed to push some refs")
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

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    async fn configure_test_repo(dir: &Path) {
        run_git(dir, &["config", "user.name", "Elmas Test"]).await.expect("git user.name");
        run_git(dir, &["config", "user.email", "test@elmascore.local"]).await.expect("git user.email");
    }

    #[test]
    fn detects_github_non_fast_forward_rejection_messages() {
        let github_err = "To https://github.com/elm-as/elmasdeck.git\n ! [rejected] main -> main (non-fast-forward)\nerror: failed to push some refs";
        assert!(is_non_fast_forward_error(github_err));
        assert!(is_non_fast_forward_error("Updates were rejected because the remote contains work (fetch first)"));
        assert!(!is_non_fast_forward_error("Authentication failed for remote"));
    }

    #[tokio::test]
    async fn git_commit_and_push_auto_rebases_on_non_fast_forward() {
        let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let root = std::env::temp_dir().join(format!("elmas_git_{}_{}", std::process::id(), nanos));
        let _ = std::fs::remove_dir_all(&root);
        let bare = root.join("origin.git");
        let clone_a = root.join("clone_a");
        let clone_b = root.join("clone_b");
        std::fs::create_dir_all(&bare).expect("mkdir bare");

        run_git(&bare, &["init", "--bare", "-b", "main"]).await.expect("bare init");
        run_git(&root, &["clone", bare.to_str().unwrap(), "clone_a"]).await.expect("clone a");
        configure_test_repo(&clone_a).await;
        std::fs::write(clone_a.join("README.md"), "init\n").expect("write init");
        run_git(&clone_a, &["checkout", "-b", "main"]).await.ok();
        run_git(&clone_a, &["add", "-A"]).await.expect("add a");
        run_git(&clone_a, &["commit", "-m", "initial"]).await.expect("commit a");
        run_git(&clone_a, &["push", "-u", "origin", "main"]).await.expect("push a init");

        run_git(&root, &["clone", bare.to_str().unwrap(), "clone_b"]).await.expect("clone b");
        configure_test_repo(&clone_b).await;
        std::fs::write(clone_b.join("remote.txt"), "from github\n").expect("write remote");
        run_git(&clone_b, &["add", "-A"]).await.expect("add b");
        run_git(&clone_b, &["commit", "-m", "remote commit"]).await.expect("commit b");
        run_git(&clone_b, &["push", "origin", "main"]).await.expect("push b");

        std::fs::write(clone_a.join("local.txt"), "from deck\n").expect("write local");
        let status = git_commit_and_push(CommitPushRequest {
            path: clone_a.to_string_lossy().into_owned(),
            message: Some("deck commit".into()),
            new_branch: None,
        })
        .await
        .expect("auto-rebase and push succeeds");

        assert!(clone_a.join("remote.txt").exists());
        assert_eq!(status.ahead, 0);
        let _ = std::fs::remove_dir_all(&root);
    }
}
