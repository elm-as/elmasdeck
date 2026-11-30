mod api;
mod auth;
pub mod launcher;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Mutex;

/// Shared HTTP client plus a lock so concurrent calls never refresh the token twice
/// (Spotify may rotate refresh tokens, invalidating the older one).
pub struct SpotifyState {
    client: Client,
    token_lock: Mutex<()>,
}

impl SpotifyState {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("ElmasDeck/0.1.0")
                .build()
                .unwrap_or_default(),
            token_lock: Mutex::new(()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyStatus {
    pub client_id_saved: bool,
    pub connected: bool,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyTrack {
    pub id: String,
    pub uri: String,
    pub title: String,
    pub artists: String,
    pub album: String,
    pub cover_url: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyPlayback {
    pub has_device: bool,
    pub is_playing: bool,
    pub track: Option<SpotifyTrack>,
    pub progress_ms: u64,
    pub shuffle: bool,
    pub repeat: String,
    pub volume_percent: Option<u64>,
    pub device_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyCollection {
    pub id: String,
    pub uri: String,
    pub name: String,
    pub image_url: Option<String>,
    pub subtitle: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotifyDevice {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PlayerAction {
    Play,
    Pause,
    Next,
    Previous,
    Seek { position_ms: u64 },
    Volume { percent: u8 },
    Shuffle { enabled: bool },
    Repeat { mode: String },
    PlayContext { uri: String },
    PlayTrack { uri: String },
    Queue { uri: String },
    Transfer { device_id: String },
}

/// Reports whether a Client ID is saved and whether a refresh token is available.
#[tauri::command]
pub fn spotify_status() -> SpotifyStatus {
    let creds = auth::load_credentials();
    SpotifyStatus {
        client_id_saved: creds.client_id.is_some(),
        connected: creds.refresh_token.is_some(),
        redirect_uri: auth::REDIRECT_URI.to_string(),
    }
}

/// Opens the Spotify consent page in the browser and waits (max 3 min) for the redirect.
#[tauri::command]
pub async fn spotify_connect(
    app: AppHandle,
    state: State<'_, SpotifyState>,
    client_id: String,
) -> Result<SpotifyStatus, String> {
    let client_id = client_id.trim().to_string();
    if client_id.is_empty() {
        return Err("Client ID Spotify requis.".to_string());
    }
    let pending = auth::prepare_authorization(&client_id).await?;
    app.opener()
        .open_url(pending.authorize_url.clone(), None::<&str>)
        .map_err(|e| format!("Impossible d'ouvrir le navigateur : {}", e))?;
    auth::complete_authorization(pending, &state.client).await?;
    Ok(spotify_status())
}

/// Forgets Spotify tokens (the Client ID is kept).
#[tauri::command]
pub fn spotify_disconnect() -> Result<SpotifyStatus, String> {
    auth::clear_tokens()?;
    Ok(spotify_status())
}

/// Current track, progress, device and playback modes.
#[tauri::command]
pub async fn spotify_playback(state: State<'_, SpotifyState>) -> Result<SpotifyPlayback, String> {
    let token = access_token(&state).await?;
    api::fetch_playback(&state.client, &token).await
}

/// Silently launches Spotify Desktop minimized if it is not already running.
#[tauri::command]
pub async fn spotify_ensure_desktop() -> Result<bool, String> {
    launcher::ensure_spotify_desktop_running().await
}

/// Executes a playback command (play, seek, volume, play a playlist, queue a track...).
/// If no active Connect device is found for a playback command, silently starts Spotify Desktop.
#[tauri::command]
pub async fn spotify_player_action(state: State<'_, SpotifyState>, action: PlayerAction) -> Result<(), String> {
    let token = access_token(&state).await?;
    let initial = api::run_action(&state.client, &token, &action).await;
    if initial.is_ok() {
        return Ok(());
    }
    let starts_playback = matches!(
        action,
        PlayerAction::Play
            | PlayerAction::PlayContext { .. }
            | PlayerAction::PlayTrack { .. }
            | PlayerAction::Next
            | PlayerAction::Previous
    );
    if !starts_playback {
        return initial;
    }

    let _ = launcher::ensure_spotify_desktop_running().await?;
    if retry_action_after_launch(&state.client, &token, &action).await {
        return Ok(());
    }
    initial
}

async fn try_activate_and_run(client: &Client, token: &str, action: &PlayerAction) -> bool {
    let Ok(devices) = api::fetch_devices(client, token).await else {
        return false;
    };
    let Some(target) = devices.iter().find(|d| d.is_active).or_else(|| devices.first()) else {
        return false;
    };
    if !target.is_active {
        let transfer = PlayerAction::Transfer {
            device_id: target.id.clone(),
        };
        let _ = api::run_action(client, token, &transfer).await;
    }
    api::run_action(client, token, action).await.is_ok()
}

async fn retry_action_after_launch(client: &Client, token: &str, action: &PlayerAction) -> bool {
    for _ in 0..8 {
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        if try_activate_and_run(client, token, action).await {
            return true;
        }
    }
    false
}

#[tauri::command]
pub async fn spotify_playlists(state: State<'_, SpotifyState>) -> Result<Vec<SpotifyCollection>, String> {
    let token = access_token(&state).await?;
    api::fetch_playlists(&state.client, &token).await
}

#[tauri::command]
pub async fn spotify_saved_tracks(state: State<'_, SpotifyState>) -> Result<Vec<SpotifyTrack>, String> {
    let token = access_token(&state).await?;
    api::fetch_saved_tracks(&state.client, &token).await
}

#[tauri::command]
pub async fn spotify_search(state: State<'_, SpotifyState>, query: String) -> Result<Vec<SpotifyTrack>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let token = access_token(&state).await?;
    api::search_tracks(&state.client, &token, trimmed).await
}

#[tauri::command]
pub async fn spotify_queue(state: State<'_, SpotifyState>) -> Result<Vec<SpotifyTrack>, String> {
    let token = access_token(&state).await?;
    api::fetch_queue(&state.client, &token).await
}

#[tauri::command]
pub async fn spotify_devices(state: State<'_, SpotifyState>) -> Result<Vec<SpotifyDevice>, String> {
    let token = access_token(&state).await?;
    api::fetch_devices(&state.client, &token).await
}

async fn access_token(state: &SpotifyState) -> Result<String, String> {
    let _guard = state.token_lock.lock().await;
    auth::valid_access_token(&state.client).await
}
