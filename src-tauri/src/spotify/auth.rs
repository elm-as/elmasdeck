use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::{distributions::Alphanumeric, Rng};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

// Must be registered verbatim in the Spotify developer dashboard (Redirect URIs).
pub const REDIRECT_URI: &str = "http://127.0.0.1:47821/callback";
const CALLBACK_ADDR: &str = "127.0.0.1:47821";
const AUTHORIZE_URL: &str = "https://accounts.spotify.com/authorize";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
const SCOPES: &str = "user-read-playback-state user-modify-playback-state \
user-read-currently-playing playlist-read-private playlist-read-collaborative user-library-read";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(180);

const SUCCESS_PAGE: &str = "<html><body style=\"font-family:sans-serif;background:#191b20;color:#f2f4f8;\
padding:40px\"><h2>Spotify est connecté à ElmasDeck.</h2><p>Tu peux fermer cet onglet.</p></body></html>";
const FAILURE_PAGE: &str = "<html><body style=\"font-family:sans-serif;background:#191b20;color:#ff6961;\
padding:40px\"><h2>Connexion Spotify refusée.</h2><p>Retourne dans ElmasDeck pour réessayer.</p></body></html>";

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SpotifyCredentials {
    pub client_id: Option<String>,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_at: Option<u64>,
}

/// Authorization started but not finished: the local callback listener is already bound.
pub struct PendingAuthorization {
    pub authorize_url: String,
    client_id: String,
    verifier: String,
    state: String,
    listener: TcpListener,
}

pub fn load_credentials() -> SpotifyCredentials {
    let Ok(path) = credentials_path() else {
        return SpotifyCredentials::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return SpotifyCredentials::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

/// Removes tokens but keeps the Client ID so reconnecting is one click.
pub fn clear_tokens() -> Result<(), String> {
    let client_id = load_credentials().client_id;
    save_credentials(&SpotifyCredentials { client_id, ..SpotifyCredentials::default() })
}

/// Binds the loopback callback and builds the PKCE authorization URL to open in the browser.
pub async fn prepare_authorization(client_id: &str) -> Result<PendingAuthorization, String> {
    let listener = TcpListener::bind(CALLBACK_ADDR)
        .await
        .map_err(|e| format!("Port 47821 indisponible pour la connexion Spotify : {}", e))?;
    let verifier = random_token(64);
    let state = random_token(16);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));

    let mut url = reqwest::Url::parse(AUTHORIZE_URL).map_err(|e| e.to_string())?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", REDIRECT_URI)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", &challenge)
        .append_pair("scope", SCOPES)
        .append_pair("state", &state);

    Ok(PendingAuthorization {
        authorize_url: url.to_string(),
        client_id: client_id.to_string(),
        verifier,
        state,
        listener,
    })
}

/// Waits for Spotify to redirect back, then exchanges the code for tokens and stores them.
pub async fn complete_authorization(pending: PendingAuthorization, client: &Client) -> Result<(), String> {
    let code = tokio::time::timeout(LOGIN_TIMEOUT, wait_for_code(&pending.listener, &pending.state))
        .await
        .map_err(|_| "Connexion Spotify expirée (3 min). Réessaie.".to_string())??;

    let form = [
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", REDIRECT_URI),
        ("client_id", pending.client_id.as_str()),
        ("code_verifier", pending.verifier.as_str()),
    ];
    let json = post_token_form(client, &form).await?;
    store_token_response(&pending.client_id, &json, None).map(|_| ())
}

/// Returns a non-expired access token, refreshing it with the stored refresh token if needed.
pub async fn valid_access_token(client: &Client) -> Result<String, String> {
    let creds = load_credentials();
    let client_id = creds.client_id.clone().ok_or_else(|| "Spotify non configuré.".to_string())?;
    if let (Some(token), Some(expires_at)) = (&creds.access_token, creds.expires_at) {
        if expires_at > now_secs() {
            return Ok(token.clone());
        }
    }

    let refresh = creds.refresh_token.ok_or_else(|| "Spotify non connecté.".to_string())?;
    let form = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh.as_str()),
        ("client_id", client_id.as_str()),
    ];
    let json = post_token_form(client, &form)
        .await
        .map_err(|_| "Session Spotify expirée, reconnecte-toi.".to_string())?;
    store_token_response(&client_id, &json, Some(refresh))
}

async fn wait_for_code(listener: &TcpListener, expected_state: &str) -> Result<String, String> {
    loop {
        let (mut socket, _) = listener
            .accept()
            .await
            .map_err(|e| format!("Erreur du serveur de connexion : {}", e))?;
        let mut buffer = vec![0u8; 8192];
        let read = socket.read(&mut buffer).await.unwrap_or(0);
        let request = String::from_utf8_lossy(&buffer[..read]).to_string();

        // Browsers also request /favicon.ico: ignore anything that is not the callback.
        let Some(params) = parse_callback_params(&request) else {
            let _ = respond(&mut socket, "404 Not Found", "").await;
            continue;
        };
        let result = extract_code(&params, expected_state);
        let page = if result.is_ok() { SUCCESS_PAGE } else { FAILURE_PAGE };
        let _ = respond(&mut socket, "200 OK", page).await;
        return result;
    }
}

fn parse_callback_params(request: &str) -> Option<Vec<(String, String)>> {
    let path = request.lines().next()?.split_whitespace().nth(1)?;
    if !path.starts_with("/callback") {
        return None;
    }
    let url = reqwest::Url::parse(&format!("http://127.0.0.1{}", path)).ok()?;
    Some(url.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect())
}

fn extract_code(params: &[(String, String)], expected_state: &str) -> Result<String, String> {
    let get = |key: &str| params.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
    if let Some(error) = get("error") {
        return Err(format!("Spotify a refusé l'accès : {}", error));
    }
    if get("state").as_deref() != Some(expected_state) {
        return Err("Réponse Spotify invalide (state).".to_string());
    }
    get("code").ok_or_else(|| "Code d'autorisation manquant.".to_string())
}

async fn respond(socket: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
        body
    );
    socket.write_all(response.as_bytes()).await
}

async fn post_token_form(client: &Client, form: &[(&str, &str)]) -> Result<Value, String> {
    let resp = client
        .post(TOKEN_URL)
        .form(form)
        .send()
        .await
        .map_err(|e| format!("Erreur réseau Spotify : {}", e))?;
    if !resp.status().is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Échange de jeton Spotify refusé : {}", body));
    }
    resp.json().await.map_err(|e| format!("Jeton Spotify illisible : {}", e))
}

fn store_token_response(client_id: &str, json: &Value, previous_refresh: Option<String>) -> Result<String, String> {
    let access = json
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Jeton d'accès absent de la réponse Spotify.".to_string())?
        .to_string();
    let expires_in = json.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(3600);
    // Spotify may rotate the refresh token; keep the previous one when it does not.
    let refresh = json
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .map(String::from)
        .or(previous_refresh);

    save_credentials(&SpotifyCredentials {
        client_id: Some(client_id.to_string()),
        access_token: Some(access.clone()),
        refresh_token: refresh,
        expires_at: Some(now_secs() + expires_in.saturating_sub(60)),
    })?;
    Ok(access)
}

fn save_credentials(creds: &SpotifyCredentials) -> Result<(), String> {
    let path = credentials_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Dossier config inaccessible : {}", e))?;
    }
    let serialized = serde_json::to_string_pretty(creds).map_err(|e| e.to_string())?;
    fs::write(path, serialized).map_err(|e| format!("Impossible d'enregistrer Spotify : {}", e))
}

fn credentials_path() -> Result<PathBuf, String> {
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("HOME"))
        .map_err(|_| "Dossier de configuration introuvable".to_string())?;
    Ok(PathBuf::from(base).join("ElmasDeck").join("spotify.json"))
}

fn random_token(length: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
