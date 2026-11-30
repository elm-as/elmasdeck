use std::sync::atomic::{AtomicU64, Ordering};

use chrono::Utc;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use super::types::{
    CreateDocPageInput, DocBlockRecord, DocBlockType, DocPageDetail, DocPageSummary,
    SaveDocBlocksInput, UpdateDocPageInput,
};

static DOC_SEQ: AtomicU64 = AtomicU64::new(1);

fn build_unique_id(prefix: &str) -> String {
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let seq = DOC_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{nanos:x}-{seq:x}")
}

fn map_page_row(row: &SqliteRow) -> DocPageSummary {
    DocPageSummary {
        id: row.try_get("id").unwrap_or_default(),
        parent_id: row.try_get("parent_id").ok().flatten(),
        project_key: row.try_get("project_key").unwrap_or_else(|_| "Personnel".into()),
        title: row.try_get("title").unwrap_or_default(),
        icon: row.try_get("icon").unwrap_or_else(|_| "file-text".into()),
        is_pinned: row.try_get::<i64, _>("is_pinned").unwrap_or(0) != 0,
        position: row.try_get("position").unwrap_or(0),
        block_count: row.try_get("block_count").unwrap_or(0),
        created_at: row.try_get("created_at").unwrap_or_default(),
        updated_at: row.try_get("updated_at").unwrap_or_default(),
    }
}

fn map_block_row(row: &SqliteRow) -> DocBlockRecord {
    let raw_type: String = row.try_get("block_type").unwrap_or_else(|_| "paragraph".into());
    DocBlockRecord {
        id: row.try_get("id").unwrap_or_default(),
        page_id: row.try_get("page_id").unwrap_or_default(),
        block_type: DocBlockType::parse(&raw_type),
        content: row.try_get("content").unwrap_or_default(),
        checked: row.try_get::<i64, _>("checked").unwrap_or(0) != 0,
        position: row.try_get("position").unwrap_or(0),
        updated_at: row.try_get("updated_at").unwrap_or_default(),
    }
}

async fn load_page_summary(pool: &SqlitePool, page_id: &str) -> Result<DocPageSummary, String> {
    let row = sqlx::query(
        "SELECT p.id, p.parent_id, p.project_key, p.title, p.icon, p.is_pinned, p.position,
                p.created_at, p.updated_at,
                COALESCE((SELECT COUNT(*) FROM doc_blocks b WHERE b.page_id = p.id), 0) AS block_count
         FROM doc_pages p
         WHERE p.id = ?1",
    )
    .bind(page_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Lecture page doc impossible : {e}"))?
    .ok_or_else(|| format!("Page introuvable : {page_id}"))?;

    Ok(map_page_row(&row))
}

/// Liste toutes les pages documentaires ou filtre par projet.
pub async fn list_pages(
    pool: &SqlitePool,
    project_key: Option<&str>,
) -> Result<Vec<DocPageSummary>, String> {
    let trimmed = project_key.map(str::trim).filter(|s| !s.is_empty());
    let rows = match trimmed {
        Some(project) => {
            sqlx::query(
                "SELECT p.id, p.parent_id, p.project_key, p.title, p.icon, p.is_pinned, p.position,
                        p.created_at, p.updated_at,
                        COALESCE((SELECT COUNT(*) FROM doc_blocks b WHERE b.page_id = p.id), 0) AS block_count
                 FROM doc_pages p
                 WHERE p.project_key = ?1
                 ORDER BY p.is_pinned DESC, p.position ASC, p.updated_at DESC",
            )
            .bind(project)
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Lecture doc_pages impossible : {e}"))?
        }
        None => {
            sqlx::query(
                "SELECT p.id, p.parent_id, p.project_key, p.title, p.icon, p.is_pinned, p.position,
                        p.created_at, p.updated_at,
                        COALESCE((SELECT COUNT(*) FROM doc_blocks b WHERE b.page_id = p.id), 0) AS block_count
                 FROM doc_pages p
                 ORDER BY p.is_pinned DESC, p.position ASC, p.updated_at DESC",
            )
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Lecture doc_pages impossible : {e}"))?
        }
    };

    Ok(rows.iter().map(map_page_row).collect())
}

/// Charge une page et ses blocs triés par position.
pub async fn get_page_detail(pool: &SqlitePool, page_id: &str) -> Result<DocPageDetail, String> {
    let page = load_page_summary(pool, page_id).await?;
    let rows = sqlx::query(
        "SELECT id, page_id, block_type, content, checked, position, updated_at
         FROM doc_blocks
         WHERE page_id = ?1
         ORDER BY position ASC",
    )
    .bind(page_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Lecture blocs impossible : {e}"))?;

    Ok(DocPageDetail {
        page,
        blocks: rows.iter().map(map_block_row).collect(),
    })
}

async fn next_page_position(pool: &SqlitePool, parent_id: Option<&str>) -> Result<i64, String> {
    let max_pos: i64 = match parent_id {
        Some(pid) => sqlx::query_scalar(
            "SELECT COALESCE(MAX(position), -1) FROM doc_pages WHERE parent_id = ?1",
        )
        .bind(pid)
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Calcul position page impossible : {e}"))?,
        None => sqlx::query_scalar(
            "SELECT COALESCE(MAX(position), -1) FROM doc_pages WHERE parent_id IS NULL",
        )
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Calcul position racine impossible : {e}"))?,
    };
    Ok(max_pos + 1)
}

/// Crée une nouvelle page avec un bloc paragraphe initial dans une transaction.
pub async fn create_page(
    pool: &SqlitePool,
    input: CreateDocPageInput,
) -> Result<DocPageDetail, String> {
    let page_id = build_unique_id("page");
    let block_id = build_unique_id("blk");
    let now = Utc::now().to_rfc3339();
    let title = if input.title.trim().is_empty() {
        "Sans titre".to_string()
    } else {
        input.title.trim().to_string()
    };
    let project_key = if input.project_key.trim().is_empty() {
        "Personnel".to_string()
    } else {
        input.project_key.trim().to_string()
    };
    let icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("file-text")
        .to_string();
    let parent_id = input.parent_id.filter(|s| !s.trim().is_empty());
    let position = next_page_position(pool, parent_id.as_deref()).await?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Transaction création page impossible : {e}"))?;

    sqlx::query(
        "INSERT INTO doc_pages (id, parent_id, project_key, title, icon, is_pinned, position, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, ?8)",
    )
    .bind(&page_id)
    .bind(parent_id)
    .bind(&project_key)
    .bind(&title)
    .bind(&icon)
    .bind(position)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Insertion doc_pages impossible : {e}"))?;

    sqlx::query(
        "INSERT INTO doc_blocks (id, page_id, block_type, content, checked, position, updated_at)
         VALUES (?1, ?2, 'paragraph', '', 0, 0, ?3)",
    )
    .bind(&block_id)
    .bind(&page_id)
    .bind(&now)
    .execute(&mut *tx)
    .await
    .map_err(|e| format!("Insertion bloc initial impossible : {e}"))?;

    tx.commit()
        .await
        .map_err(|e| format!("Validation création page impossible : {e}"))?;

    get_page_detail(pool, &page_id).await
}

/// Met à jour les métadonnées d'une page existante.
pub async fn update_page(
    pool: &SqlitePool,
    input: UpdateDocPageInput,
) -> Result<DocPageSummary, String> {
    let existing = load_page_summary(pool, &input.id).await?;
    let next_title = input
        .title
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.title);
    let next_project = input
        .project_key
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.project_key);
    let next_icon = input
        .icon
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.icon);
    let next_pinned = input.is_pinned.unwrap_or(existing.is_pinned);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE doc_pages
         SET title = ?2, project_key = ?3, icon = ?4, is_pinned = ?5, updated_at = ?6
         WHERE id = ?1",
    )
    .bind(&input.id)
    .bind(&next_title)
    .bind(&next_project)
    .bind(&next_icon)
    .bind(if next_pinned { 1_i64 } else { 0_i64 })
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Mise à jour doc_pages impossible : {e}"))?;

    load_page_summary(pool, &input.id).await
}

/// Remplace atomiquement tous les blocs d'une page en conservant leur ordre.
pub async fn save_blocks(
    pool: &SqlitePool,
    input: SaveDocBlocksInput,
) -> Result<DocPageDetail, String> {
    load_page_summary(pool, &input.page_id).await?;
    let now = Utc::now().to_rfc3339();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| format!("Transaction sauvegarde blocs impossible : {e}"))?;

    sqlx::query("DELETE FROM doc_blocks WHERE page_id = ?1")
        .bind(&input.page_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Suppression blocs existants impossible : {e}"))?;

    for (idx, item) in input.blocks.iter().enumerate() {
        let block_id = item
            .id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| build_unique_id("blk"));

        sqlx::query(
            "INSERT INTO doc_blocks (id, page_id, block_type, content, checked, position, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&block_id)
        .bind(&input.page_id)
        .bind(item.block_type.as_str())
        .bind(&item.content)
        .bind(if item.checked { 1_i64 } else { 0_i64 })
        .bind(idx as i64)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Insertion bloc échouée : {e}"))?;
    }

    sqlx::query("UPDATE doc_pages SET updated_at = ?2 WHERE id = ?1")
        .bind(&input.page_id)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .map_err(|e| format!("Mise à jour horodatage page impossible : {e}"))?;

    tx.commit()
        .await
        .map_err(|e| format!("Validation blocs impossible : {e}"))?;

    get_page_detail(pool, &input.page_id).await
}

/// Supprime une page (cascade sur sous-pages et blocs via FK SQLite).
pub async fn delete_page(pool: &SqlitePool, page_id: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM doc_pages WHERE id = ?1")
        .bind(page_id)
        .execute(pool)
        .await
        .map_err(|e| format!("Suppression doc_pages impossible : {e}"))?;
    Ok(())
}
