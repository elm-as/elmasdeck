use std::path::Path;

use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Runs `git <args>` inside `dir` without flashing a console window.
/// Returns trimmed stdout on success, or git's stderr message as the error.
pub async fn run_git(dir: &Path, args: &[&str]) -> Result<String, String> {
    run_program("git", dir, args).await
}

/// Runs the GitHub CLI (`gh <args>`) inside `dir`, relying on the user's existing `gh auth login`.
pub async fn run_gh(dir: &Path, args: &[&str]) -> Result<String, String> {
    run_program("gh", dir, args).await
}

async fn run_program(program: &str, dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(program);
    cmd.args(args).current_dir(dir);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("Impossible de lancer {} : {}", program, e))?;

    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_string());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if stderr.is_empty() {
        return Err(String::from_utf8_lossy(&output.stdout).trim().to_string());
    }
    Err(stderr)
}
