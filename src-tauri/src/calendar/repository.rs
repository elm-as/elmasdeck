use std::sync::atomic::{AtomicU64, Ordering};

use chrono::Utc;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use super::time_slots::{build_slug, load_availability};
pub use super::time_slots::{compute_end_time, save_availability};
use super::types::{
    BookingRecord, BookingStatus, CalendarSnapshot, CreateBookingInput, CreateEventTypeInput,
    EventTypeRecord,
};

static CAL_SEQ: AtomicU64 = AtomicU64::new(1);

const EVENT_TYPE_COLS: &str = "id, slug, title, description, duration_minutes, location, project_key, is_active, created_at";
const BOOKING_COLS: &str = "id, event_type_id, project_key, title, date_iso, start_time, end_time, duration_minutes, status, attendee_name, attendee_contact, location, notes, created_at";

fn build_unique_id(prefix: &str) -> String {
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let seq = CAL_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{nanos:x}-{seq:x}")
}

fn map_event_type(row: &SqliteRow) -> EventTypeRecord {
    EventTypeRecord {
        id: row.try_get("id").unwrap_or_default(),
        slug: row.try_get("slug").unwrap_or_default(),
        title: row.try_get("title").unwrap_or_default(),
        description: row.try_get("description").unwrap_or_default(),
        duration_minutes: row.try_get("duration_minutes").unwrap_or(30),
        location: row.try_get("location").unwrap_or_else(|_| "Visio".into()),
        project_key: row.try_get("project_key").unwrap_or_else(|_| "Personnel".into()),
        is_active: row.try_get::<i64, _>("is_active").unwrap_or(1) != 0,
        created_at: row.try_get("created_at").unwrap_or_default(),
    }
}

fn map_booking(row: &SqliteRow) -> BookingRecord {
    let raw_status: String = row.try_get("status").unwrap_or_else(|_| "confirmed".into());
    BookingRecord {
        id: row.try_get("id").unwrap_or_default(),
        event_type_id: row.try_get("event_type_id").ok().flatten(),
        project_key: row.try_get("project_key").unwrap_or_else(|_| "Personnel".into()),
        title: row.try_get("title").unwrap_or_default(),
        date_iso: row.try_get("date_iso").unwrap_or_default(),
        start_time: row.try_get("start_time").unwrap_or_default(),
        end_time: row.try_get("end_time").unwrap_or_default(),
        duration_minutes: row.try_get("duration_minutes").unwrap_or(30),
        status: BookingStatus::parse(&raw_status),
        attendee_name: row.try_get("attendee_name").unwrap_or_default(),
        attendee_contact: row.try_get("attendee_contact").unwrap_or_default(),
        location: row.try_get("location").unwrap_or_default(),
        notes: row.try_get("notes").unwrap_or_default(),
        created_at: row.try_get("created_at").unwrap_or_default(),
    }
}

/// Charge les créneaux, rendez-vous et disponibilités hebdomadaires.
pub async fn list_snapshot(
    pool: &SqlitePool,
    project_key: Option<&str>,
) -> Result<CalendarSnapshot, String> {
    let trimmed = project_key.map(str::trim).filter(|s| !s.is_empty());

    let event_rows = match trimmed {
        Some(project) => sqlx::query(&format!(
            "SELECT {EVENT_TYPE_COLS} FROM calendar_event_types WHERE project_key = ?1 ORDER BY created_at DESC"
        ))
        .bind(project)
        .fetch_all(pool)
        .await,
        None => sqlx::query(&format!(
            "SELECT {EVENT_TYPE_COLS} FROM calendar_event_types ORDER BY created_at DESC"
        ))
        .fetch_all(pool)
        .await,
    }
    .map_err(|e| format!("Lecture types de créneaux impossible : {e}"))?;

    let booking_rows = match trimmed {
        Some(project) => sqlx::query(&format!(
            "SELECT {BOOKING_COLS} FROM calendar_bookings WHERE project_key = ?1 ORDER BY date_iso ASC, start_time ASC"
        ))
        .bind(project)
        .fetch_all(pool)
        .await,
        None => sqlx::query(&format!(
            "SELECT {BOOKING_COLS} FROM calendar_bookings ORDER BY date_iso ASC, start_time ASC"
        ))
        .fetch_all(pool)
        .await,
    }
    .map_err(|e| format!("Lecture rendez-vous impossible : {e}"))?;

    Ok(CalendarSnapshot {
        event_types: event_rows.iter().map(map_event_type).collect(),
        bookings: booking_rows.iter().map(map_booking).collect(),
        availability: load_availability(pool).await?,
    })
}

async fn allocate_unique_slug(pool: &SqlitePool, title: &str) -> Result<String, String> {
    let base = build_slug(title);
    let exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM calendar_event_types WHERE slug = ?1")
            .bind(&base)
            .fetch_optional(pool)
            .await
            .map_err(|e| format!("Vérification slug impossible : {e}"))?;
    if exists.is_none() {
        return Ok(base);
    }
    let suffix = CAL_SEQ.fetch_add(1, Ordering::Relaxed);
    Ok(format!("{base}-{suffix}"))
}

async fn fetch_event_type_by_id(pool: &SqlitePool, id: &str) -> Result<EventTypeRecord, String> {
    let row = sqlx::query(&format!("SELECT {EVENT_TYPE_COLS} FROM calendar_event_types WHERE id = ?1"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("Relecture type de créneau impossible : {e}"))?
        .ok_or_else(|| format!("Type de créneau introuvable : {id}"))?;
    Ok(map_event_type(&row))
}

async fn fetch_booking_by_id(pool: &SqlitePool, id: &str) -> Result<BookingRecord, String> {
    let row = sqlx::query(&format!("SELECT {BOOKING_COLS} FROM calendar_bookings WHERE id = ?1"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| format!("Relecture rendez-vous impossible : {e}"))?
        .ok_or_else(|| format!("Rendez-vous introuvable : {id}"))?;
    Ok(map_booking(&row))
}

/// Crée un nouveau type de créneau réutilisable.
pub async fn create_event_type(
    pool: &SqlitePool,
    input: CreateEventTypeInput,
) -> Result<EventTypeRecord, String> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Le titre du créneau est obligatoire.".to_string());
    }
    let id = build_unique_id("evt");
    let slug = allocate_unique_slug(pool, title).await?;
    let project_key = if input.project_key.trim().is_empty() {
        "Personnel".to_string()
    } else {
        input.project_key.trim().to_string()
    };
    let description = input.description.unwrap_or_default().trim().to_string();
    let location = input
        .location
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Visio")
        .to_string();
    let duration = input.duration_minutes.clamp(5, 480);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO calendar_event_types
         (id, slug, title, description, duration_minutes, location, project_key, is_active, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8)",
    )
    .bind(&id)
    .bind(&slug)
    .bind(title)
    .bind(&description)
    .bind(duration)
    .bind(&location)
    .bind(&project_key)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Création type de créneau impossible : {e}"))?;

    fetch_event_type_by_id(pool, &id).await
}

/// Active ou désactive un type de créneau.
pub async fn toggle_event_type(
    pool: &SqlitePool,
    id: &str,
    is_active: bool,
) -> Result<EventTypeRecord, String> {
    sqlx::query("UPDATE calendar_event_types SET is_active = ?2 WHERE id = ?1")
        .bind(id)
        .bind(if is_active { 1_i64 } else { 0_i64 })
        .execute(pool)
        .await
        .map_err(|e| format!("Mise à jour créneau impossible : {e}"))?;

    fetch_event_type_by_id(pool, id).await
}

/// Supprime un type de créneau (les rendez-vous existants passent à `event_type_id = NULL`).
pub async fn delete_event_type(pool: &SqlitePool, id: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM calendar_event_types WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Suppression type de créneau impossible : {e}"))?;
    Ok(())
}

/// Crée un rendez-vous avec heure de fin calculée automatiquement.
pub async fn create_booking(
    pool: &SqlitePool,
    input: CreateBookingInput,
) -> Result<BookingRecord, String> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Le titre du rendez-vous est obligatoire.".to_string());
    }
    if input.date_iso.trim().is_empty() || input.start_time.trim().is_empty() {
        return Err("La date et l'heure de début sont obligatoires.".to_string());
    }

    let id = build_unique_id("bk");
    let project_key = if input.project_key.trim().is_empty() {
        "Personnel".to_string()
    } else {
        input.project_key.trim().to_string()
    };
    let duration = input.duration_minutes.clamp(5, 480);
    let start_time = input.start_time.trim().to_string();
    let end_time = compute_end_time(&start_time, duration);
    let event_type_id = input.event_type_id.filter(|s| !s.trim().is_empty());
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO calendar_bookings
         (id, event_type_id, project_key, title, date_iso, start_time, end_time,
          duration_minutes, status, attendee_name, attendee_contact, location, notes, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'confirmed', ?9, ?10, ?11, ?12, ?13)",
    )
    .bind(&id)
    .bind(event_type_id)
    .bind(&project_key)
    .bind(title)
    .bind(input.date_iso.trim())
    .bind(&start_time)
    .bind(&end_time)
    .bind(duration)
    .bind(input.attendee_name.unwrap_or_default().trim())
    .bind(input.attendee_contact.unwrap_or_default().trim())
    .bind(input.location.unwrap_or_default().trim())
    .bind(input.notes.unwrap_or_default().trim())
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Création rendez-vous impossible : {e}"))?;

    fetch_booking_by_id(pool, &id).await
}

/// Met à jour le statut d'un rendez-vous (`confirmed`, `pending`, `cancelled`).
pub async fn update_booking_status(
    pool: &SqlitePool,
    id: &str,
    status: BookingStatus,
) -> Result<BookingRecord, String> {
    sqlx::query("UPDATE calendar_bookings SET status = ?2 WHERE id = ?1")
        .bind(id)
        .bind(status.as_str())
        .execute(pool)
        .await
        .map_err(|e| format!("Mise à jour statut rendez-vous impossible : {e}"))?;

    fetch_booking_by_id(pool, id).await
}

/// Supprime définitivement un rendez-vous.
pub async fn delete_booking(pool: &SqlitePool, id: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM calendar_bookings WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Suppression rendez-vous impossible : {e}"))?;
    Ok(())
}
