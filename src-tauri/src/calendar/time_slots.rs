use std::collections::HashMap;

use sqlx::{Row, SqlitePool};

use super::types::AvailabilityDayRecord;

/// Construit un slug URL-safe à partir du titre du créneau.
pub fn build_slug(title: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in title.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let clean = slug.trim_matches('-').to_string();
    if clean.is_empty() {
        "creneau".to_string()
    } else {
        clean
    }
}

/// Calcule `HH:MM` de fin à partir de `start_time` (`HH:MM`) et d'une durée positive.
pub fn compute_end_time(start_time: &str, duration_minutes: i64) -> String {
    let mut parts = start_time.trim().split(':');
    let h: i64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(9);
    let m: i64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let start_total = (h.clamp(0, 23) * 60) + m.clamp(0, 59);
    let end_total = (start_total + duration_minutes.max(5)).min(23 * 60 + 59);
    format!("{:02}:{:02}", end_total / 60, end_total % 60)
}

/// Retourne les disponibilités par défaut (Lundi–Vendredi 09:00–18:00, week-end désactivé).
pub fn default_availability() -> Vec<AvailabilityDayRecord> {
    (1..=7)
        .map(|day| AvailabilityDayRecord {
            day_of_week: day,
            enabled: day <= 5,
            start_time: "09:00".to_string(),
            end_time: if day <= 5 { "18:00" } else { "17:00" }.to_string(),
        })
        .collect()
}

/// Lit les disponibilités hebdomadaires fusionnées avec les valeurs par défaut (`1..=7`).
pub async fn load_availability(pool: &SqlitePool) -> Result<Vec<AvailabilityDayRecord>, String> {
    let rows = sqlx::query(
        "SELECT day_of_week, enabled, start_time, end_time FROM calendar_availability ORDER BY day_of_week ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Lecture disponibilités impossible : {e}"))?;

    let mut by_day: HashMap<i64, AvailabilityDayRecord> = HashMap::new();
    for row in &rows {
        let day: i64 = row.try_get("day_of_week").unwrap_or(0);
        if (1..=7).contains(&day) {
            by_day.insert(
                day,
                AvailabilityDayRecord {
                    day_of_week: day,
                    enabled: row.try_get::<i64, _>("enabled").unwrap_or(0) != 0,
                    start_time: row.try_get("start_time").unwrap_or_else(|_| "09:00".into()),
                    end_time: row.try_get("end_time").unwrap_or_else(|_| "18:00".into()),
                },
            );
        }
    }

    Ok(default_availability()
        .into_iter()
        .map(|fallback| by_day.remove(&fallback.day_of_week).unwrap_or(fallback))
        .collect())
}

/// Enregistre atomiquement la grille de disponibilités hebdomadaire (`1..=7`).
pub async fn save_availability(
    pool: &SqlitePool,
    days: Vec<AvailabilityDayRecord>,
) -> Result<Vec<AvailabilityDayRecord>, String> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Transaction disponibilités impossible : {e}"))?;

    for day in days.into_iter().filter(|d| (1..=7).contains(&d.day_of_week)) {
        sqlx::query(
            "INSERT OR REPLACE INTO calendar_availability (day_of_week, enabled, start_time, end_time)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(day.day_of_week)
        .bind(if day.enabled { 1_i64 } else { 0_i64 })
        .bind(day.start_time.trim())
        .bind(day.end_time.trim())
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Sauvegarde disponibilité impossible : {e}"))?;
    }

    tx.commit()
        .await
        .map_err(|e| format!("Validation disponibilités impossible : {e}"))?;

    load_availability(pool).await
}
