use chrono::Utc;
use ts_rs::TS;

use crate::workspace_db::WorkspaceDbStore;

use super::repository::{
    compute_end_time, create_booking, create_event_type, delete_event_type, list_snapshot,
    save_availability, update_booking_status,
};
use super::types::*;

#[test]
fn export_calendar_ts_bindings_to_frontend() {
    let header = "// Généré automatiquement depuis src-tauri/src/calendar via ts-rs. Ne pas éditer à la main.\n\n";
    let decls = [
        BookingStatus::decl(),
        EventTypeRecord::decl(),
        BookingRecord::decl(),
        AvailabilityDayRecord::decl(),
        CalendarSnapshot::decl(),
        CreateEventTypeInput::decl(),
        CreateBookingInput::decl(),
    ];
    let body = decls
        .into_iter()
        .map(|d| if d.starts_with("export ") { d } else { format!("export {d}") })
        .collect::<Vec<_>>()
        .join("\n\n");
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("src")
        .join("domains")
        .join("calendar")
        .join("generated-types.ts");
    std::fs::create_dir_all(target.parent().unwrap()).expect("mkdir calendar");
    std::fs::write(target, format!("{header}{body}\n")).expect("write generated-types.ts");
}

#[tokio::test]
async fn calendar_event_types_bookings_availability_and_fk_null() {
    assert_eq!(compute_end_time("09:30", 45), "10:15");
    assert_eq!(compute_end_time("23:45", 30), "23:59");

    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("elmas_cal_{}_{}", std::process::id(), nanos));
    let _ = std::fs::remove_dir_all(&dir);
    let store = WorkspaceDbStore::with_path(dir.join("workspace.sqlite"));
    let pool = store.pool().await.expect("open workspace sqlite");

    let evt = create_event_type(
        pool,
        CreateEventTypeInput {
            title: "Audit DaloaMarket".into(),
            description: Some("Revue escrow et payouts".into()),
            duration_minutes: 45,
            location: Some("Google Meet".into()),
            project_key: "DaloaMarket".into(),
        },
    )
    .await
    .expect("create event type");
    assert_eq!(evt.slug, "audit-daloamarket");

    let booking = create_booking(
        pool,
        CreateBookingInput {
            event_type_id: Some(evt.id.clone()),
            project_key: "DaloaMarket".into(),
            title: "Point partenaires".into(),
            date_iso: "2026-12-03".into(),
            start_time: "14:30".into(),
            duration_minutes: 45,
            attendee_name: Some("Kouamé".into()),
            attendee_contact: Some("kouame@exemple.ci".into()),
            location: Some("Google Meet".into()),
            notes: Some("Préparer export finances".into()),
        },
    )
    .await
    .expect("create booking");
    assert_eq!(booking.end_time, "15:15");
    assert_eq!(booking.status, BookingStatus::Confirmed);

    let pending = update_booking_status(pool, &booking.id, BookingStatus::Pending)
        .await
        .expect("update status");
    assert_eq!(pending.status, BookingStatus::Pending);

    let avail = save_availability(
        pool,
        vec![AvailabilityDayRecord {
            day_of_week: 6,
            enabled: true,
            start_time: "10:00".into(),
            end_time: "13:00".into(),
        }],
    )
    .await
    .expect("save availability");
    let sat = avail.iter().find(|d| d.day_of_week == 6).expect("saturday");
    assert!(sat.enabled);
    assert_eq!(sat.start_time, "10:00");

    delete_event_type(pool, &evt.id).await.expect("delete event type");
    let snap = list_snapshot(pool, Some("DaloaMarket")).await.expect("snapshot");
    assert!(snap.event_types.is_empty());
    assert_eq!(snap.bookings.len(), 1);
    assert_eq!(snap.bookings[0].event_type_id, None);

    let _ = std::fs::remove_dir_all(&dir);
}
