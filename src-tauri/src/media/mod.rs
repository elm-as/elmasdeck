pub mod audio_spectrum;
mod smtc_selector;

use serde::{Deserialize, Serialize};
use tokio::process::Command;

use smtc_selector::{
    parse_smtc_output, resolve_winrt_media_method, select_spotify_session, to_now_playing_info,
};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlayingInfo {
    pub active: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub status: String,
    pub source: String,
    pub thumbnail: Option<String>,
}

const SMTC_POLL_SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
Function Await($WinRtTask, $ResultType) {
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  $netTask.Wait(-1) | Out-Null
  $netTask.Result
}
[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime] | Out-Null
$mgr = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
$results = @()
foreach ($session in @($mgr.GetSessions())) {
  try {
    $src = [string]$session.SourceAppUserModelId
    $info = Await ($session.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
    $pb = $session.GetPlaybackInfo()
    $thumbB64 = $null
    if ($src -match '(?i)spotify' -and $info.Thumbnail) {
      try {
        $stream = Await ($info.Thumbnail.OpenReadAsync()) ([Windows.Storage.Streams.IRandomAccessStreamWithContentType])
        $netStream = [System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($stream)
        $ms = New-Object System.IO.MemoryStream
        $netStream.CopyTo($ms)
        $bytes = $ms.ToArray()
        if ($bytes.Length -gt 0 -and $bytes.Length -lt 500000) {
          $ct = if ($stream.ContentType) { $stream.ContentType } else { 'image/jpeg' }
          $thumbB64 = "data:$ct;base64," + [Convert]::ToBase64String($bytes)
        }
        $ms.Dispose(); $netStream.Dispose(); $stream.Dispose()
      } catch {}
    }
    $results += [PSCustomObject]@{ Title=$info.Title; Artist=$info.Artist; Album=$info.AlbumTitle; Status=$pb.PlaybackStatus.ToString(); Source=$src; Thumbnail=$thumbB64 }
  } catch {}
}
ConvertTo-Json -InputObject @($results) -Compress
"#;

const SMTC_COMMAND_TEMPLATE: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
Function Await($WinRtTask, $ResultType) {
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  $netTask.Wait(-1) | Out-Null
  $netTask.Result
}
[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime] | Out-Null
$mgr = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
$spotifySessions = @($mgr.GetSessions() | Where-Object { $_.SourceAppUserModelId -match '(?i)spotify' })
$target = $spotifySessions | Where-Object { $_.GetPlaybackInfo().PlaybackStatus.ToString() -eq 'Playing' } | Select-Object -First 1
if (-not $target) { $target = $spotifySessions | Where-Object { $_.GetPlaybackInfo().PlaybackStatus.ToString() -eq 'Paused' } | Select-Object -First 1 }
if (-not $target) { $target = $spotifySessions | Select-Object -First 1 }
if (-not $target) { Write-Output 'NO_SPOTIFY_SESSION'; exit 0 }
$ok = Await ($target.__METHOD__()) ([bool])
if ($ok) { Write-Output 'OK' } else { Write-Output 'FAILED' }
"#;

/// Reads the active Spotify SMTC track (ignoring browser/non-Spotify media sessions).
#[tauri::command]
pub async fn fetch_now_playing() -> Result<NowPlayingInfo, String> {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", SMTC_POLL_SCRIPT])
            .creation_flags(CREATE_NO_WINDOW);

        let Ok(output) = cmd.output().await else {
            return Ok(empty_now_playing());
        };
        let raw = String::from_utf8_lossy(&output.stdout);
        let sessions = parse_smtc_output(&raw);
        let selected = select_spotify_session(&sessions).and_then(to_now_playing_info);
        Ok(selected.unwrap_or_else(empty_now_playing))
    }
    #[cfg(not(windows))]
    {
        Ok(empty_now_playing())
    }
}

fn empty_now_playing() -> NowPlayingInfo {
    NowPlayingInfo {
        active: false,
        title: String::new(),
        artist: String::new(),
        album: String::new(),
        status: "Stopped".to_string(),
        source: String::new(),
        thumbnail: None,
    }
}

/// Executes the WinRT SMTC PowerShell command once and returns its trimmed stdout status.
#[cfg(windows)]
async fn run_smtc_script(method: &str) -> Result<String, String> {
    let script = SMTC_COMMAND_TEMPLATE.replace("__METHOD__", method);
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("Échec exécution commande SMTC : {}", e))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Erreur lors du contrôle de la session Spotify".to_string()
        } else {
            err
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(windows)]
async fn launch_and_retry_play_pause(method: &str) -> Result<String, String> {
    let _ = crate::spotify::launcher::ensure_spotify_desktop_running().await?;
    for _ in 0..8 {
        tokio::time::sleep(std::time::Duration::from_millis(550)).await;
        let result = run_smtc_script(method).await?;
        if result != "NO_SPOTIFY_SESSION" {
            return Ok(result);
        }
    }
    Ok("NO_SPOTIFY_SESSION".to_string())
}

/// Sends a targeted WinRT SMTC media control command (`play_pause`, `next`, `previous`/`prev`) to Spotify.
/// On `play_pause` with no active session, silently launches Spotify Desktop minimized and retries.
#[tauri::command]
pub async fn send_media_command(action: String) -> Result<(), String> {
    let method = resolve_winrt_media_method(&action)?;
    #[cfg(windows)]
    {
        let mut result = run_smtc_script(method).await?;
        if result == "NO_SPOTIFY_SESSION" && method == "TryTogglePlayPauseAsync" {
            result = launch_and_retry_play_pause(method).await?;
        }
        if result == "NO_SPOTIFY_SESSION" {
            return Err("Aucune session Spotify active".to_string());
        }
        if result == "FAILED" {
            return Err("Commande Spotify refusée par Windows SMTC".to_string());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = method;
        Err("Contrôle média système non supporté sur cet OS".to_string())
    }
}
