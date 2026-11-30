use std::collections::BTreeSet;

use chrono::{Duration, NaiveDate, Utc};
use ts_rs::TS;

use crate::workspace_db::WorkspaceDbStore;

use super::repository::{compute_streak_days, delete_session, fetch_summary, log_session};
use super::types::*;

#[test]
fn export_focus_ts_bindings_to_frontend() {
    let header = "// Généré automatiquement depuis src-tauri/src/focus via ts-rs. Ne pas éditer à la main.\n\n";
    let decls = [
        FocusSessionStatus::decl(),
        FocusSessionRecord::decl(),
        LogFocusSessionInput::decl(),
        FocusSummary::decl(),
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
        .join("focus")
        .join("generated-types.ts");
    std::fs::create_dir_all(target.parent().unwrap()).expect("mkdir focus");
    std::fs::write(target, format!("{header}{body}\n")).expect("write generated-types.ts");
}

#[tokio::test]
async fn focus_sessions_log_aggregate_streak_and_delete() {
    let today = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
    let yesterday = today - Duration::days(1);
    let two_days_ago = today - Duration::days(2);
    let mut dates = BTreeSet::new();
    dates.insert(yesterday);
    dates.insert(two_days_ago);
    assert_eq!(compute_streak_days(&dates, today), 2);
    dates.insert(today);
    assert_eq!(compute_streak_days(&dates, today), 3);

    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("elmas_focus_{}_{}", std::process::id(), nanos));
    let _ = std::fs::remove_dir_all(&dir);
    let store = WorkspaceDbStore::with_path(dir.join("workspace.sqlite"));
    let pool = store.pool().await.expect("open workspace sqlite");

    let created = log_session(
        pool,
        LogFocusSessionInput {
            project_key: "DaloaDelivery".into(),
            issue_id: None,
            issue_identifier: "DAL-1".into(),
            title: "Implémenter Focus Cockpit".into(),
            preset_minutes: 25,
            elapsed_seconds: 1500,
            status: FocusSessionStatus::Completed,
            notes: "Boucle timer vérifiée".into(),
            started_at: None,
        },
    )
    .await
    .expect("log focus session");

    assert_eq!(created.preset_minutes, 25);
    assert_eq!(created.status, FocusSessionStatus::Completed);

    let sum = fetch_summary(pool).await.expect("fetch summary");
    assert_eq!(sum.today_sessions, 1);
    assert_eq!(sum.today_minutes, 25);
    assert_eq!(sum.total_minutes, 25);
    assert_eq!(sum.streak_days, 1);
    assert_eq!(sum.recent_sessions.len(), 1);

    delete_session(pool, &created.id).await.expect("delete session");
    let after = fetch_summary(pool).await.expect("fetch after delete");
    assert_eq!(after.today_sessions, 0);
    assert_eq!(after.total_minutes, 0);

    let _ = std::fs::remove_dir_all(&dir);
}
