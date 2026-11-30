use chrono::Utc;
use ts_rs::TS;

use crate::workspace_db::WorkspaceDbStore;

use super::repository::{
    create_page, delete_page, get_page_detail, list_pages, save_blocks, update_page,
};
use super::types::*;

#[test]
fn export_doc_ts_bindings_to_frontend() {
    let header = "// Généré automatiquement depuis src-tauri/src/docs via ts-rs. Ne pas éditer à la main.\n\n";
    let decls = [
        DocBlockType::decl(),
        DocPageSummary::decl(),
        DocBlockRecord::decl(),
        DocPageDetail::decl(),
        CreateDocPageInput::decl(),
        UpdateDocPageInput::decl(),
        SaveDocBlockItem::decl(),
        SaveDocBlocksInput::decl(),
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
        .join("docs")
        .join("generated-types.ts");
    std::fs::create_dir_all(target.parent().unwrap()).expect("mkdir docs");
    std::fs::write(target, format!("{header}{body}\n")).expect("write generated-types.ts");
}

#[tokio::test]
async fn doc_pages_hierarchy_blocks_save_and_cascade_delete() {
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("elmas_docs_{}_{}", std::process::id(), nanos));
    let _ = std::fs::remove_dir_all(&dir);
    let store = WorkspaceDbStore::with_path(dir.join("workspace.sqlite"));
    let pool = store.pool().await.expect("open workspace sqlite");

    let root = create_page(
        pool,
        CreateDocPageInput {
            parent_id: None,
            project_key: "DaloaMarket".into(),
            title: "Architecture API".into(),
            icon: None,
        },
    )
    .await
    .expect("create root");
    assert_eq!(root.blocks.len(), 1);

    let child = create_page(
        pool,
        CreateDocPageInput {
            parent_id: Some(root.page.id.clone()),
            project_key: "DaloaMarket".into(),
            title: "Endpoints Escrow".into(),
            icon: None,
        },
    )
    .await
    .expect("create child");
    assert_eq!(child.page.parent_id.as_deref(), Some(root.page.id.as_str()));

    let updated = update_page(
        pool,
        UpdateDocPageInput {
            id: root.page.id.clone(),
            title: Some("Architecture Backend".into()),
            project_key: None,
            icon: None,
            is_pinned: Some(true),
        },
    )
    .await
    .expect("update page");
    assert!(updated.is_pinned);
    assert_eq!(updated.title, "Architecture Backend");

    let saved = save_blocks(
        pool,
        SaveDocBlocksInput {
            page_id: root.page.id.clone(),
            blocks: vec![
                SaveDocBlockItem {
                    id: None,
                    block_type: DocBlockType::Heading1,
                    content: "Vue d'ensemble".into(),
                    checked: false,
                },
                SaveDocBlockItem {
                    id: None,
                    block_type: DocBlockType::Todo,
                    content: "Activer deck_readonly".into(),
                    checked: true,
                },
                SaveDocBlockItem {
                    id: None,
                    block_type: DocBlockType::Callout,
                    content: "Toujours passer par l'audit SQLite.".into(),
                    checked: false,
                },
                SaveDocBlockItem {
                    id: None,
                    block_type: DocBlockType::Code,
                    content: "SELECT id FROM listings LIMIT 10;".into(),
                    checked: false,
                },
            ],
        },
    )
    .await
    .expect("save blocks");
    assert_eq!(saved.page.block_count, 4);
    assert_eq!(saved.blocks.len(), 4);
    assert_eq!(saved.blocks[1].block_type, DocBlockType::Todo);
    assert!(saved.blocks[1].checked);

    let pages = list_pages(pool, Some("DaloaMarket")).await.expect("list pages");
    assert_eq!(pages.len(), 2);

    delete_page(pool, &root.page.id).await.expect("delete root");
    let remaining = list_pages(pool, None).await.expect("list after delete");
    assert!(remaining.is_empty());
    assert!(get_page_detail(pool, &child.page.id).await.is_err());

    let _ = std::fs::remove_dir_all(&dir);
}
