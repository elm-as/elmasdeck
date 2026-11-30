use std::path::PathBuf;
use tokio::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Checks whether Spotify Desktop (`Spotify.exe`) is already running on Windows.
async fn is_spotify_running() -> bool {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("tasklist");
        cmd.args(["/FI", "IMAGENAME eq Spotify.exe", "/NH"])
            .creation_flags(CREATE_NO_WINDOW);
        if let Ok(out) = cmd.output().await {
            let stdout = String::from_utf8_lossy(&out.stdout);
            return stdout.to_ascii_lowercase().contains("spotify.exe");
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
fn find_spotify_executable() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        candidates.push(PathBuf::from(appdata).join("Spotify").join("Spotify.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(local)
                .join("Microsoft")
                .join("WindowsApps")
                .join("Spotify.exe"),
        );
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Silently launches Spotify Desktop minimized if it is not already running.
/// Returns `Ok(true)` if a new process was started, `Ok(false)` if already running.
pub async fn ensure_spotify_desktop_running() -> Result<bool, String> {
    if is_spotify_running().await {
        return Ok(false);
    }

    #[cfg(windows)]
    {
        if let Some(exe) = find_spotify_executable() {
            let mut cmd = Command::new(exe);
            cmd.arg("--minimized").creation_flags(CREATE_NO_WINDOW);
            cmd.spawn()
                .map_err(|e| format!("Impossible de lancer Spotify en arrière-plan : {e}"))?;
            return Ok(true);
        }

        let mut fallback = Command::new("cmd");
        fallback
            .args(["/C", "start", "", "/MIN", "spotify:"])
            .creation_flags(CREATE_NO_WINDOW);
        fallback
            .spawn()
            .map_err(|e| format!("Spotify introuvable sur ce poste : {e}"))?;
        Ok(true)
    }

    #[cfg(not(windows))]
    {
        Err("Auto-lancement Spotify uniquement supporté sur Windows.".to_string())
    }
}
