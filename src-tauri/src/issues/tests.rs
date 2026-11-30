use chrono::Utc;
use ts_rs::TS;

use crate::workspace_db::WorkspaceDbStore;

use super::repository::{
    create_cycle, create_issue, delete_cycle, delete_issue, list_snapshot, update_cycle_status,
    update_issue,
};
use super::types::*;

#[test]
fn export_issue_ts_bindings_to_frontend() {
    let header = "// Généré automatiquement depuis src-tauri/src/issues via ts-rs. Ne pas éditer à la main.\n\n";
    let decls = [
        IssueState::decl(),
        IssuePriority::decl(),
        CycleStatus::decl(),
        IssueRecord::decl(),
        IssueCycleRecord::decl(),
        CreateIssueInput::decl(),
        UpdateIssueInput::decl(),
        CreateCycleInput::decl(),
        IssueWorkspaceSnapshot::decl(),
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
        .join("issues")
        .join("generated-types.ts");
    std::fs::create_dir_all(target.parent().unwrap()).expect("mkdir issues");
    std::fs::write(target, format!("{header}{body}\n")).expect("write generated-types.ts");
}

#[tokio::test]
async fn issue_and_cycle_crud_maintains_sequential_ids_and_fk_null_on_cycle_delete() {
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("elmas_issues_{}_{}", std::process::id(), nanos));
    let _ = std::fs::remove_dir_all(&dir);
    let store = WorkspaceDbStore::with_path(dir.join("workspace.sqlite"));
    let pool = store.pool().await.expect("open workspace sqlite");

    let cycle = create_cycle(
        pool,
        CreateCycleInput {
            name: "Sprint 1".into(),
            goal: Some("Finaliser auth".into()),
            project_key: "DaloaMarket".into(),
            start_date: "2026-11-01".into(),
            end_date: "2026-11-15".into(),
        },
    )
    .await
    .expect("create cycle");
    update_cycle_status(pool, &cycle.id, CycleStatus::Active)
        .await
        .expect("activate cycle");

    let first = create_issue(
        pool,
        CreateIssueInput {
            project_key: "DaloaMarket".into(),
            title: "Vérifier RLS payouts".into(),
            description: Some("Contrôle lecture seule".into()),
            state: Some(IssueState::Todo),
            priority: Some(IssuePriority::High),
            cycle_id: Some(cycle.id.clone()),
            labels: Some(vec!["sécurité".into(), "backend".into()]),
            due_date: Some("2026-11-10".into()),
        },
    )
    .await
    .expect("create first");
    assert_eq!(first.identifier, "DAL-1");

    let second = create_issue(
        pool,
        CreateIssueInput {
            project_key: "DaloaMarket".into(),
            title: "Corriger pagination annonces".into(),
            description: None,
            state: Some(IssueState::Done),
            priority: Some(IssuePriority::Medium),
            cycle_id: Some(cycle.id.clone()),
            labels: None,
            due_date: None,
        },
    )
    .await
    .expect("create second");
    assert_eq!(second.identifier, "DAL-2");

    let updated = update_issue(
        pool,
        UpdateIssueInput {
            id: first.id.clone(),
            title: None,
            description: None,
            state: Some(IssueState::InProgress),
            priority: None,
            cycle_id: None,
            clear_cycle: None,
            labels: None,
            due_date: None,
            clear_due_date: None,
            position: None,
        },
    )
    .await
    .expect("update state");
    assert_eq!(updated.state, IssueState::InProgress);

    let snap = list_snapshot(pool, Some("DaloaMarket")).await.expect("snapshot");
    assert_eq!(snap.issues.len(), 2);
    assert_eq!(snap.cycles[0].total_issues, 2);
    assert_eq!(snap.cycles[0].completed_issues, 1);

    delete_cycle(pool, &cycle.id).await.expect("delete cycle");
    let snap_after = list_snapshot(pool, Some("DaloaMarket")).await.expect("snapshot after");
    assert!(snap_after.cycles.is_empty());
    assert!(snap_after.issues.iter().all(|i| i.cycle_id.is_none()));

    delete_issue(pool, &second.id).await.expect("delete issue");
    let _ = std::fs::remove_dir_all(&dir);
}
