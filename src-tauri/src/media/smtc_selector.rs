use serde::Deserialize;

use super::NowPlayingInfo;

/// Raw session metadata deserialized from the PowerShell Windows SMTC script.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RawSmtcOutput {
    #[serde(rename = "Title")]
    pub title: Option<String>,
    #[serde(rename = "Artist")]
    pub artist: Option<String>,
    #[serde(rename = "Album")]
    pub album: Option<String>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "Source")]
    pub source: Option<String>,
    #[serde(rename = "Thumbnail")]
    pub thumbnail: Option<String>,
}

/// Returns `true` when the Windows SMTC `SourceAppUserModelId` belongs to Spotify.
pub fn is_spotify_source(source: &str) -> bool {
    source.to_ascii_lowercase().contains("spotify")
}

/// Parses JSON output from `GetSessions()` (empty string, single object, or JSON array).
pub fn parse_smtc_output(raw: &str) -> Vec<RawSmtcOutput> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if let Ok(list) = serde_json::from_str::<Vec<RawSmtcOutput>>(trimmed) {
        return list;
    }
    if let Ok(single) = serde_json::from_str::<RawSmtcOutput>(trimmed) {
        return vec![single];
    }
    Vec::new()
}

fn status_priority(status: Option<&str>) -> u8 {
    let normalized = status.unwrap_or_default().trim().to_ascii_lowercase();
    match normalized.as_str() {
        "playing" => 3,
        "paused" => 2,
        "" | "stopped" | "closed" => 0,
        _ => 1,
    }
}

fn has_valid_spotify_track(session: &RawSmtcOutput) -> bool {
    let Some(source) = session.source.as_deref() else {
        return false;
    };
    if !is_spotify_source(source) {
        return false;
    }
    session
        .title
        .as_deref()
        .is_some_and(|title| !title.trim().is_empty())
}

/// Selects the best active Spotify SMTC session, preferring `Playing` over `Paused`.
pub fn select_spotify_session(sessions: &[RawSmtcOutput]) -> Option<&RawSmtcOutput> {
    sessions
        .iter()
        .filter(|session| has_valid_spotify_track(session))
        .rev()
        .max_by_key(|session| status_priority(session.status.as_deref()))
}

/// Converts a selected raw SMTC session into the `NowPlayingInfo` IPC payload.
pub fn to_now_playing_info(raw: &RawSmtcOutput) -> Option<NowPlayingInfo> {
    let title = raw.title.as_deref().unwrap_or_default().trim().to_string();
    if title.is_empty() {
        return None;
    }
    let status = raw
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Paused")
        .to_string();

    Some(NowPlayingInfo {
        active: true,
        title,
        artist: raw.artist.as_deref().unwrap_or_default().trim().to_string(),
        album: raw.album.as_deref().unwrap_or_default().trim().to_string(),
        status,
        source: raw.source.as_deref().unwrap_or_default().trim().to_string(),
        thumbnail: raw
            .thumbnail
            .as_deref()
            .map(str::trim)
            .filter(|t| t.starts_with("data:image/"))
            .map(String::from),
    })
}

/// Maps a frontend media action (`play_pause`, `next`, `previous` / `prev`) to its WinRT method.
pub fn resolve_winrt_media_method(action: &str) -> Result<&'static str, String> {
    match action.trim() {
        "play_pause" => Ok("TryTogglePlayPauseAsync"),
        "next" => Ok("TrySkipNextAsync"),
        "previous" | "prev" => Ok("TrySkipPreviousAsync"),
        _ => Err(format!("Commande média inconnue : {}", action)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(source: Option<&str>, status: Option<&str>, title: Option<&str>) -> RawSmtcOutput {
        RawSmtcOutput {
            title: title.map(String::from),
            artist: Some("Artist".to_string()),
            album: Some("Album".to_string()),
            status: status.map(String::from),
            source: source.map(String::from),
            thumbnail: None,
        }
    }

    #[test]
    fn recognizes_spotify_sources_and_rejects_browsers() {
        assert!(is_spotify_source("Spotify.exe"));
        assert!(is_spotify_source("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"));
        assert!(is_spotify_source("spotify"));
        assert!(!is_spotify_source("chrome.exe"));
        assert!(!is_spotify_source("msedge.exe"));
        assert!(!is_spotify_source("firefox.exe"));
        assert!(!is_spotify_source(""));
    }

    #[test]
    fn ignores_non_spotify_sessions_even_when_playing() {
        let sessions = vec![
            session(Some("chrome.exe"), Some("Playing"), Some("YouTube Video")),
            session(Some("msedge.exe"), Some("Playing"), Some("Stream")),
            session(Some("firefox.exe"), Some("Paused"), Some("Podcast")),
        ];
        assert!(select_spotify_session(&sessions).is_none());
    }

    #[test]
    fn keeps_paused_spotify_when_chrome_youtube_is_playing() {
        let sessions = vec![
            session(Some("chrome.exe"), Some("Playing"), Some("YouTube Video")),
            session(Some("Spotify.exe"), Some("Paused"), Some("Midnight City")),
        ];
        let selected = select_spotify_session(&sessions).expect("Spotify should be selected");
        assert_eq!(selected.title.as_deref(), Some("Midnight City"));
        assert_eq!(selected.source.as_deref(), Some("Spotify.exe"));
    }

    #[test]
    fn prefers_playing_spotify_over_paused_spotify() {
        let sessions = vec![
            session(Some("Spotify.exe"), Some("Paused"), Some("Old Track")),
            session(
                Some("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
                Some("Playing"),
                Some("Active Track"),
            ),
        ];
        let selected = select_spotify_session(&sessions).expect("Playing Spotify should win");
        assert_eq!(selected.title.as_deref(), Some("Active Track"));
    }

    #[test]
    fn ignores_spotify_sessions_with_empty_titles() {
        let sessions = vec![
            session(Some("Spotify.exe"), Some("Playing"), Some("   ")),
            session(Some("Spotify.exe"), Some("Paused"), None),
        ];
        assert!(select_spotify_session(&sessions).is_none());
    }

    #[test]
    fn parses_empty_single_array_and_invalid_json_outputs() {
        assert!(parse_smtc_output("").is_empty());
        assert!(parse_smtc_output("[]").is_empty());
        assert!(parse_smtc_output("{invalid").is_empty());

        let single = parse_smtc_output(r#"{"Title":"Track","Source":"Spotify.exe"}"#);
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].title.as_deref(), Some("Track"));

        let array = parse_smtc_output(
            r#"[{"Title":"YT","Source":"chrome.exe"},{"Title":"Song","Source":"Spotify.exe"}]"#,
        );
        assert_eq!(array.len(), 2);
        assert_eq!(array[1].source.as_deref(), Some("Spotify.exe"));
    }

    #[test]
    fn converts_selected_session_and_filters_invalid_thumbnails() {
        let mut valid = session(Some("Spotify.exe"), None, Some("  Track Name  "));
        valid.thumbnail = Some("data:image/jpeg;base64,AAAA".to_string());
        let info = to_now_playing_info(&valid).expect("Valid session should convert");
        assert!(info.active);
        assert_eq!(info.title, "Track Name");
        assert_eq!(info.status, "Paused");
        assert_eq!(info.thumbnail.as_deref(), Some("data:image/jpeg;base64,AAAA"));

        let mut bad_thumb = session(Some("Spotify.exe"), Some("Playing"), Some("Track"));
        bad_thumb.thumbnail = Some("https://example.com/cover.jpg".to_string());
        let info_no_thumb = to_now_playing_info(&bad_thumb).expect("Should convert without thumb");
        assert!(info_no_thumb.thumbnail.is_none());
    }

    #[test]
    fn resolves_winrt_methods_for_both_prev_aliases() {
        assert_eq!(
            resolve_winrt_media_method("play_pause").unwrap(),
            "TryTogglePlayPauseAsync"
        );
        assert_eq!(
            resolve_winrt_media_method("next").unwrap(),
            "TrySkipNextAsync"
        );
        assert_eq!(
            resolve_winrt_media_method("previous").unwrap(),
            "TrySkipPreviousAsync"
        );
        assert_eq!(
            resolve_winrt_media_method("prev").unwrap(),
            "TrySkipPreviousAsync"
        );
        assert!(resolve_winrt_media_method("stop").is_err());
    }
}
