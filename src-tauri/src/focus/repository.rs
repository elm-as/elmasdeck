use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::{Duration, NaiveDate, Utc};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use super::types::{FocusSessionRecord, FocusSessionStatus, FocusSummary, LogFocusSessionInput};

static FOCUS_SEQ: AtomicU64 = AtomicU64::new(1);

fn build_focus_id() -> String {
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let seq = FOCUS_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("foc-{nanos:x}-{seq:x}")
}

fn map_focus_row(row: &SqliteRow) -> FocusSessionRecord {
    let raw_status: String = row.try_get("status").unwrap_or_else(|_| "completed".into());
    FocusSessionRecord {
        id: row.try_get("id").unwrap_or_default(),
        project_key: row.try_get("project_key").unwrap_or_else(|_| "Personnel".into()),
        issue_id: row.try_get("issue_id").ok().flatten(),
        issue_identifier: row.try_get("issue_identifier").unwrap_or_default(),
        title: row.try_get("title").unwrap_or_default(),
        preset_minutes: row.try_get("preset_minutes").unwrap_or(25),
        elapsed_seconds: row.try_get("elapsed_seconds").unwrap_or(0),
        status: FocusSessionStatus::parse(&raw_status),
        notes: row.try_get("notes").unwrap_or_default(),
        started_at: row.try_get("started_at").unwrap_or_default(),
        ended_at: row.try_get("ended_at").unwrap_or_default(),
    }
}

/// Calcule le nombre de jours consécutifs actifs jusqu'à `today` (ou `today - 1 jour`).
pub(crate) fn compute_streak_days(active_dates: &BTreeSet<NaiveDate>, today: NaiveDate) -> i64 {
    if active_dates.is_empty() {
        return 0;
    }
    let mut cursor = if active_dates.contains(&today) {
        today
    } else if let Some(yesterday) = today.checked_sub_signed(Duration::days(1)) {
        if active_dates.contains(&yesterday) {
            yesterday
        } else {
            return 0;
        }
    } else {
        return 0;
    };

    let mut streak = 0;
    while active_dates.contains(&cursor) {
        streak += 1;
        match cursor.checked_sub_signed(Duration::days(1)) {
            Some(prev) => cursor = prev,
            None => break,
        }
    }
    streak
}

fn seconds_to_rounded_minutes(seconds: i64) -> i64 {
    if seconds <= 0 {
        return 0;
    }
    let rounded = (seconds + 30) / 60;
    if seconds >= 30 && rounded == 0 {
        return 1;
    }
    rounded
}

/// Enregistre une session Deep Work Focus dans `workspace.sqlite`.
pub async fn log_session(
    pool: &SqlitePool,
    input: LogFocusSessionInput,
) -> Result<FocusSessionRecord, String> {
    let clean_title = input.title.trim().to_string();
    if clean_title.is_empty() {
        return Err("Le titre de session Focus ne peut pas être vide.".to_string());
    }
    if input.elapsed_seconds < 0 {
        return Err("La durée écoulée doit être positive.".to_string());
    }

    let now_iso = Utc::now().to_rfc3339();
    let started_at = input
        .started_at
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| now_iso.clone());

    let project_key = {
        let trimmed = input.project_key.trim();
        if trimmed.is_empty() { "Personnel" } else { trimmed }
    }
    .to_string();

    let id = build_focus_id();
    let preset_minutes = input.preset_minutes.max(1);
    let clean_identifier = input.issue_identifier.trim().to_string();
    let clean_notes = input.notes.trim().to_string();
    let status_str = input.status.as_str().to_string();

    sqlx::query(
        "INSERT INTO focus_sessions
            (id, project_key, issue_id, issue_identifier, title, preset_minutes, elapsed_seconds, status, notes, started_at, ended_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&project_key)
    .bind(&input.issue_id)
    .bind(&clean_identifier)
    .bind(&clean_title)
    .bind(preset_minutes)
    .bind(input.elapsed_seconds)
    .bind(&status_str)
    .bind(&clean_notes)
    .bind(&started_at)
    .bind(&now_iso)
    .execute(pool)
    .await
    .map_err(|e| format!("Échec enregistrement session Focus : {e}"))?;

    Ok(FocusSessionRecord {
        id,
        project_key,
        issue_id: input.issue_id,
        issue_identifier: clean_identifier,
        title: clean_title,
        preset_minutes,
        elapsed_seconds: input.elapsed_seconds,
        status: input.status,
        notes: clean_notes,
        started_at,
        ended_at: now_iso,
    })
}

/// Retourne la synthèse quotidienne, le streak et les 15 dernières sessions Focus.
pub async fn fetch_summary(pool: &SqlitePool) -> Result<FocusSummary, String> {
    let rows = sqlx::query(
        "SELECT id, project_key, issue_id, issue_identifier, title, preset_minutes,
                elapsed_seconds, status, notes, started_at, ended_at
         FROM focus_sessions
         ORDER BY started_at DESC
         LIMIT 120",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Lecture sessions Focus échouée : {e}"))?;

    let total_seconds: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(elapsed_seconds), 0) FROM focus_sessions")
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Somme Focus échouée : {e}"))?;

    let today_date = Utc::now().date_naive();
    let today_iso = today_date.format("%Y-%m-%d").to_string();

    let mut today_seconds: i64 = 0;
    let mut today_sessions: i64 = 0;
    let mut active_dates = BTreeSet::new();
    let mut recent_sessions = Vec::new();

    for (idx, row) in rows.iter().enumerate() {
        let rec = map_focus_row(row);
        if rec.started_at.starts_with(&today_iso) {
            today_seconds += rec.elapsed_seconds;
            today_sessions += 1;
        }
        if rec.started_at.len() >= 10 {
            if let Ok(parsed) = NaiveDate::parse_from_str(&rec.started_at[..10], "%Y-%m-%d") {
                active_dates.insert(parsed);
            }
        }
        if idx < 15 {
            recent_sessions.push(rec);
        }
    }

    Ok(FocusSummary {
        today_minutes: seconds_to_rounded_minutes(today_seconds),
        total_minutes: seconds_to_rounded_minutes(total_seconds),
        today_sessions,
        streak_days: compute_streak_days(&active_dates, today_date),
        recent_sessions,
    })
}

/// Supprime définitivement une session Focus de l'historique local.
pub async fn delete_session(pool: &SqlitePool, id: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM focus_sessions WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Suppression session Focus échouée : {e}"))?;
    Ok(())
}
