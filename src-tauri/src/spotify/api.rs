use reqwest::header::CONTENT_LENGTH;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde_json::{json, Value};

use super::{PlayerAction, SpotifyCollection, SpotifyDevice, SpotifyPlayback, SpotifyTrack};

const API_BASE: &str = "https://api.spotify.com/v1";

pub async fn fetch_playback(client: &Client, token: &str) -> Result<SpotifyPlayback, String> {
    let resp = send(client.get(format!("{API_BASE}/me/player")).bearer_auth(token)).await?;
    // 204 means Spotify is reachable but nothing is playing on any device.
    if resp.status() == StatusCode::NO_CONTENT {
        return Ok(SpotifyPlayback::default());
    }
    let body = read_json(resp).await?;
    Ok(SpotifyPlayback {
        has_device: true,
        is_playing: body.get("is_playing").and_then(Value::as_bool).unwrap_or(false),
        track: body.get("item").and_then(map_track),
        progress_ms: body.get("progress_ms").and_then(Value::as_u64).unwrap_or(0),
        shuffle: body.get("shuffle_state").and_then(Value::as_bool).unwrap_or(false),
        repeat: str_at(&body, "/repeat_state").unwrap_or_else(|| "off".to_string()),
        volume_percent: body.pointer("/device/volume_percent").and_then(Value::as_u64),
        device_name: str_at(&body, "/device/name"),
    })
}

pub async fn run_action(client: &Client, token: &str, action: &PlayerAction) -> Result<(), String> {
    let request = build_action_request(client, action)?.bearer_auth(token);
    let resp = send(request).await?;
    ensure_success(resp).await.map(|_| ())
}

pub async fn fetch_playlists(client: &Client, token: &str) -> Result<Vec<SpotifyCollection>, String> {
    let body = get_json(client, token, &format!("{API_BASE}/me/playlists?limit=50")).await?;
    let items = body.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(items.iter().filter_map(map_playlist).collect())
}

pub async fn fetch_saved_tracks(client: &Client, token: &str) -> Result<Vec<SpotifyTrack>, String> {
    let body = get_json(client, token, &format!("{API_BASE}/me/tracks?limit=30")).await?;
    let items = body.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(items
        .iter()
        .filter_map(|entry| entry.get("track").and_then(map_track))
        .collect())
}

pub async fn search_tracks(client: &Client, token: &str, query: &str) -> Result<Vec<SpotifyTrack>, String> {
    let mut url = reqwest::Url::parse(&format!("{API_BASE}/search")).map_err(|e| e.to_string())?;
    url.query_pairs_mut()
        .append_pair("q", query)
        .append_pair("type", "track")
        .append_pair("limit", "20");
    let body = get_json(client, token, url.as_str()).await?;
    let items = body.pointer("/tracks/items").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(items.iter().filter_map(map_track).collect())
}

pub async fn fetch_queue(client: &Client, token: &str) -> Result<Vec<SpotifyTrack>, String> {
    let body = get_json(client, token, &format!("{API_BASE}/me/player/queue")).await?;
    let items = body.get("queue").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(items.iter().take(20).filter_map(map_track).collect())
}

pub async fn fetch_devices(client: &Client, token: &str) -> Result<Vec<SpotifyDevice>, String> {
    let body = get_json(client, token, &format!("{API_BASE}/me/player/devices")).await?;
    let items = body.get("devices").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(items
        .iter()
        .filter_map(|d| {
            Some(SpotifyDevice {
                id: str_at(d, "/id")?,
                name: str_at(d, "/name")?,
                kind: str_at(d, "/type").unwrap_or_default(),
                is_active: d.get("is_active").and_then(Value::as_bool).unwrap_or(false),
            })
        })
        .collect())
}

fn build_action_request(client: &Client, action: &PlayerAction) -> Result<RequestBuilder, String> {
    let player = format!("{API_BASE}/me/player");
    let request = match action {
        PlayerAction::Play => empty(client.put(format!("{player}/play"))),
        PlayerAction::Pause => empty(client.put(format!("{player}/pause"))),
        PlayerAction::Next => empty(client.post(format!("{player}/next"))),
        PlayerAction::Previous => empty(client.post(format!("{player}/previous"))),
        PlayerAction::Seek { position_ms } => {
            empty(client.put(format!("{player}/seek?position_ms={position_ms}")))
        }
        PlayerAction::Volume { percent } => {
            empty(client.put(format!("{player}/volume?volume_percent={}", percent.min(&100))))
        }
        PlayerAction::Shuffle { enabled } => empty(client.put(format!("{player}/shuffle?state={enabled}"))),
        PlayerAction::Repeat { mode } => {
            if !matches!(mode.as_str(), "off" | "track" | "context") {
                return Err(format!("Mode de répétition inconnu : {mode}"));
            }
            empty(client.put(format!("{player}/repeat?state={mode}")))
        }
        PlayerAction::PlayContext { uri } => {
            client.put(format!("{player}/play")).json(&json!({ "context_uri": uri }))
        }
        PlayerAction::PlayTrack { uri } => client.put(format!("{player}/play")).json(&json!({ "uris": [uri] })),
        PlayerAction::Queue { uri } => {
            let mut url = reqwest::Url::parse(&format!("{player}/queue")).map_err(|e| e.to_string())?;
            url.query_pairs_mut().append_pair("uri", uri);
            empty(client.post(url))
        }
        PlayerAction::Transfer { device_id } => {
            client.put(player).json(&json!({ "device_ids": [device_id], "play": true }))
        }
    };
    Ok(request)
}

// Spotify rejects body-less PUT/POST without an explicit Content-Length (HTTP 411).
fn empty(request: RequestBuilder) -> RequestBuilder {
    request.header(CONTENT_LENGTH, "0")
}

async fn get_json(client: &Client, token: &str, url: &str) -> Result<Value, String> {
    let resp = send(client.get(url).bearer_auth(token)).await?;
    read_json(resp).await
}

async fn send(request: RequestBuilder) -> Result<reqwest::Response, String> {
    request.send().await.map_err(|e| format!("Erreur réseau Spotify : {e}"))
}

async fn read_json(resp: reqwest::Response) -> Result<Value, String> {
    let resp = ensure_success(resp).await?;
    resp.json().await.map_err(|e| format!("Réponse Spotify illisible : {e}"))
}

async fn ensure_success(resp: reqwest::Response) -> Result<reqwest::Response, String> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }
    let body = resp.text().await.unwrap_or_default();
    Err(describe_error(status, &body))
}

fn describe_error(status: StatusCode, body: &str) -> String {
    if body.contains("NO_ACTIVE_DEVICE") || status == StatusCode::NOT_FOUND {
        return "Aucun appareil Spotify actif. Lance Spotify ou choisis un appareil.".to_string();
    }
    if status == StatusCode::FORBIDDEN {
        return "Action refusée par Spotify (compte Premium requis pour contrôler la lecture).".to_string();
    }
    if status == StatusCode::UNAUTHORIZED {
        return "Session Spotify expirée, reconnecte-toi.".to_string();
    }
    format!("Spotify a répondu {status}")
}

fn str_at(value: &Value, pointer: &str) -> Option<String> {
    value.pointer(pointer).and_then(Value::as_str).map(String::from)
}

// Spotify lists images largest first; the second one (~300px) is plenty for the player.
fn pick_image(images: Option<&Value>) -> Option<String> {
    let list = images?.as_array()?;
    let chosen = list.get(1).or_else(|| list.first())?;
    str_at(chosen, "/url")
}

fn map_track(item: &Value) -> Option<SpotifyTrack> {
    let artists = item
        .get("artists")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|a| str_at(a, "/name")).collect::<Vec<_>>().join(", "))
        .filter(|joined| !joined.is_empty())
        .or_else(|| str_at(item, "/show/name"))
        .unwrap_or_default();
    Some(SpotifyTrack {
        id: str_at(item, "/id")?,
        uri: str_at(item, "/uri")?,
        title: str_at(item, "/name")?,
        artists,
        album: str_at(item, "/album/name").unwrap_or_default(),
        cover_url: pick_image(item.pointer("/album/images")).or_else(|| pick_image(item.get("images"))),
        duration_ms: item.get("duration_ms").and_then(Value::as_u64).unwrap_or(0),
    })
}

fn map_playlist(item: &Value) -> Option<SpotifyCollection> {
    // Spotify moved playlist counts from `tracks.total` to `items.total` in recent API versions.
    let total = item
        .pointer("/tracks/total")
        .or_else(|| item.pointer("/items/total"))
        .and_then(Value::as_u64);
    let owner = str_at(item, "/owner/display_name").unwrap_or_default();
    let subtitle = match total {
        Some(n) if n > 0 => format!("{} titres", n),
        _ if !owner.is_empty() => format!("Par {}", owner),
        _ => "Playlist".to_string(),
    };
    Some(SpotifyCollection {
        id: str_at(item, "/id")?,
        uri: str_at(item, "/uri")?,
        name: str_at(item, "/name")?,
        image_url: pick_image(item.get("images")),
        subtitle,
    })
}
