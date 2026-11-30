mod repository;
mod time_slots;
pub mod types;

#[cfg(test)]
mod tests;

use tauri::State;

use crate::workspace_db::WorkspaceDbStore;

use self::types::{
    AvailabilityDayRecord, BookingRecord, BookingStatus, CalendarSnapshot, CreateBookingInput,
    CreateEventTypeInput, EventTypeRecord,
};

/// Liste l'instantané complet de l'agenda local (`event_types`, `bookings`, `availability`).
#[tauri::command]
pub async fn list_calendar_snapshot(
    store: State<'_, WorkspaceDbStore>,
    project_key: Option<String>,
) -> Result<CalendarSnapshot, String> {
    let pool = store.pool().await?;
    repository::list_snapshot(pool, project_key.as_deref()).await
}

/// Crée un nouveau type de créneau réutilisable.
#[tauri::command]
pub async fn create_calendar_event_type(
    store: State<'_, WorkspaceDbStore>,
    input: CreateEventTypeInput,
) -> Result<EventTypeRecord, String> {
    let pool = store.pool().await?;
    repository::create_event_type(pool, input).await
}

/// Active ou désactive un type de créneau existant.
#[tauri::command]
pub async fn toggle_calendar_event_type(
    store: State<'_, WorkspaceDbStore>,
    id: String,
    is_active: bool,
) -> Result<EventTypeRecord, String> {
    let pool = store.pool().await?;
    repository::toggle_event_type(pool, &id, is_active).await
}

/// Supprime un type de créneau.
#[tauri::command]
pub async fn delete_calendar_event_type(
    store: State<'_, WorkspaceDbStore>,
    id: String,
) -> Result<(), String> {
    let pool = store.pool().await?;
    repository::delete_event_type(pool, &id).await
}

/// Planifie un nouveau rendez-vous dans `workspace.sqlite`.
#[tauri::command]
pub async fn create_calendar_booking(
    store: State<'_, WorkspaceDbStore>,
    input: CreateBookingInput,
) -> Result<BookingRecord, String> {
    let pool = store.pool().await?;
    repository::create_booking(pool, input).await
}

/// Met à jour le statut d'un rendez-vous.
#[tauri::command]
pub async fn update_calendar_booking_status(
    store: State<'_, WorkspaceDbStore>,
    id: String,
    status: BookingStatus,
) -> Result<BookingRecord, String> {
    let pool = store.pool().await?;
    repository::update_booking_status(pool, &id, status).await
}

/// Supprime un rendez-vous de l'agenda local.
#[tauri::command]
pub async fn delete_calendar_booking(
    store: State<'_, WorkspaceDbStore>,
    id: String,
) -> Result<(), String> {
    let pool = store.pool().await?;
    repository::delete_booking(pool, &id).await
}

/// Enregistre la configuration hebdomadaire des disponibilités.
#[tauri::command]
pub async fn save_calendar_availability(
    store: State<'_, WorkspaceDbStore>,
    days: Vec<AvailabilityDayRecord>,
) -> Result<Vec<AvailabilityDayRecord>, String> {
    let pool = store.pool().await?;
    repository::save_availability(pool, days).await
}
