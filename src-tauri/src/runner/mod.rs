mod ide_detector;

pub use ide_detector::DetectedIde;

use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Default)]
pub struct RunnerState {
    processes: Mutex<HashMap<String, RunningProcess>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningProcess {
    pub project_id: String,
    pub pid: u32,
    pub command: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartRunnerRequest {
    pub project_id: String,
    pub project_path: String,
    pub command: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RunnerLogPayload {
    project_id: String,
    stream: String,
    line: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RunnerExitPayload {
    project_id: String,
    code: Option<i32>,
}

/// Starts a local project command (e.g. dev server) and streams stdout/stderr events to the UI.
#[tauri::command]
pub async fn start_project_runner(
    app: AppHandle,
    state: State<'_, RunnerState>,
    request: StartRunnerRequest,
) -> Result<RunningProcess, String> {
    if !Path::new(&request.project_path).is_dir() {
        return Err(format!("Dossier introuvable : {}", request.project_path));
    }

    {
        let guard = state.processes.lock().map_err(|e| e.to_string())?;
        if guard.contains_key(&request.project_id) {
            return Err("Un processus est déjà actif pour ce projet".to_string());
        }
    }

    let child = spawn_shell_command(&request.project_path, &request.command)?;
    let pid = child
        .id()
        .ok_or_else(|| "Impossible de récupérer le PID du processus".to_string())?;

    let entry = RunningProcess {
        project_id: request.project_id.clone(),
        pid,
        command: request.command.clone(),
    };

    {
        let mut guard = state.processes.lock().map_err(|e| e.to_string())?;
        guard.insert(request.project_id.clone(), entry.clone());
    }

    stream_child_output(app, request.project_id, child);
    Ok(entry)
}

#[cfg(windows)]
fn spawn_shell_command(cwd: &str, command: &str) -> Result<tokio::process::Child, String> {
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", command])
        .current_dir(cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map_err(|e| format!("Échec lancement commande : {}", e))
}

#[cfg(not(windows))]
fn spawn_shell_command(cwd: &str, command: &str) -> Result<tokio::process::Child, String> {
    Command::new("sh")
        .args(["-c", command])
        .current_dir(cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Échec lancement commande : {}", e))
}

fn stream_child_output(app: AppHandle, project_id: String, mut child: tokio::process::Child) {
    if let Some(stdout) = child.stdout.take() {
        let app_clone = app.clone();
        let id_clone = project_id.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let _ = app_clone.emit(
                    "runner-log",
                    RunnerLogPayload {
                        project_id: id_clone.clone(),
                        stream: "stdout".to_string(),
                        line,
                    },
                );
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        let app_clone = app.clone();
        let id_clone = project_id.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let _ = app_clone.emit(
                    "runner-log",
                    RunnerLogPayload {
                        project_id: id_clone.clone(),
                        stream: "stderr".to_string(),
                        line,
                    },
                );
            }
        });
    }

    tokio::spawn(async move {
        let status = child.wait().await.ok();
        let code = status.and_then(|s| s.code());
        let _ = app.emit("runner-exit", RunnerExitPayload { project_id, code });
    });
}

/// Stops a running project process tree and removes it from active runners.
#[tauri::command]
pub async fn stop_project_runner(
    state: State<'_, RunnerState>,
    project_id: String,
) -> Result<(), String> {
    let removed = {
        let mut guard = state.processes.lock().map_err(|e| e.to_string())?;
        guard.remove(&project_id)
    };

    let Some(proc_info) = removed else {
        return Ok(());
    };

    kill_process_tree(proc_info.pid).await
}

#[cfg(windows)]
async fn kill_process_tree(pid: u32) -> Result<(), String> {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/PID", &pid.to_string(), "/T", "/F"])
        .creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.output().await;
    Ok(())
}

#[cfg(not(windows))]
async fn kill_process_tree(pid: u32) -> Result<(), String> {
    let _ = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .output()
        .await;
    Ok(())
}

/// Returns the list of currently tracked running project processes.
#[tauri::command]
pub fn list_running_projects(state: State<'_, RunnerState>) -> Result<Vec<RunningProcess>, String> {
    let guard = state.processes.lock().map_err(|e| e.to_string())?;
    Ok(guard.values().cloned().collect())
}

/// Opens a project folder in the OS file explorer.
#[tauri::command]
pub async fn open_project_folder(path: String) -> Result<(), String> {
    if !Path::new(&path).is_dir() {
        return Err(format!("Dossier introuvable : {}", path));
    }
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Impossible d'ouvrir l'explorateur : {}", e))?;
    }
    Ok(())
}

/// Probes installed Windows code editors (`agy`, `code`, `cursor`) on `PATH` and standard paths.
#[tauri::command]
pub fn detect_installed_ides() -> Result<Vec<DetectedIde>, String> {
    Ok(ide_detector::detect_installed_ides())
}

fn build_ide_launch_command(target: &str, path: &str) -> Command {
    let is_direct_exe =
        target.to_ascii_lowercase().ends_with(".exe") && Path::new(target).is_file();

    let mut cmd = if is_direct_exe {
        let mut direct = Command::new(target);
        direct.arg(path);
        direct
    } else {
        // Use `cmd /C call` so cmd.exe preserves quotes when both .cmd path and project path contain spaces.
        let mut shell = Command::new("cmd");
        shell.args(["/C", "call", target, path]);
        shell
    };
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Opens a project folder in the requested code editor (`code`, `cursor`, `agy`).
#[tauri::command]
pub async fn open_project_in_ide(path: String, ide: String) -> Result<(), String> {
    if !Path::new(&path).is_dir() {
        return Err(format!("Dossier introuvable : {}", path));
    }
    let target = ide_detector::resolve_ide_launch_target(&ide);
    let mut cmd = build_ide_launch_command(&target, &path);

    cmd.spawn()
        .map_err(|e| format!("Impossible de lancer {} : {}", target, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System time after epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "elmasdeck_runner_test_{}_{}_{}",
            label,
            std::process::id(),
            nanos
        ))
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn launches_cmd_target_with_spaces_in_both_ide_and_project_paths() {
        let root = unique_temp_dir("cmd_spaces");
        let ide_dir = root.join("Programs With Spaces").join("bin");
        let project_dir = root.join("My Project With Spaces");
        fs::create_dir_all(&ide_dir).expect("Create spaced IDE dir");
        fs::create_dir_all(&project_dir).expect("Create spaced project dir");

        let cmd_path = ide_dir.join("code.cmd");
        let captured_path = ide_dir.join("captured.txt");
        let script = "@echo off\r\n> \"%~dp0captured.txt\" echo %~1\r\n";
        fs::write(&cmd_path, script).expect("Write test code.cmd");

        let target_str = cmd_path.to_string_lossy().to_string();
        let project_str = project_dir.to_string_lossy().to_string();
        let output = build_ide_launch_command(&target_str, &project_str)
            .output()
            .await
            .expect("Execute cmd shim");

        let captured = fs::read_to_string(&captured_path).ok();
        let _ = fs::remove_dir_all(&root);

        assert!(
            output.status.success(),
            "Expected exit 0, got {:?}, stderr={}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        );
        let captured_line = captured
            .expect("Read captured argument")
            .trim_end_matches(['\r', '\n'])
            .to_string();
        assert_eq!(captured_line, project_str);
    }
}
