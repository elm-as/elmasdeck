use chrono::Utc;
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

use super::types::{
    CreateCycleInput, CreateIssueInput, CycleStatus, IssueCycleRecord, IssuePriority, IssueRecord,
    IssueState, IssueWorkspaceSnapshot, UpdateIssueInput,
};

fn build_unique_id(prefix: &str) -> String {
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
    format!("{prefix}-{nanos:x}")
}

fn derive_prefix(project_key: &str) -> String {
    let letters: String = project_key
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .take(3)
        .collect::<String>()
        .to_ascii_uppercase();
    if letters.is_empty() {
        "ELM".to_string()
    } else {
        letters
    }
}

fn map_issue_row(row: &SqliteRow) -> IssueRecord {
    let labels_raw: String = row.try_get("labels_json").unwrap_or_else(|_| "[]".into());
    let labels: Vec<String> = serde_json::from_str(&labels_raw).unwrap_or_default();
    IssueRecord {
        id: row.try_get("id").unwrap_or_default(),
        seq_num: row.try_get("seq_num").unwrap_or(0),
        identifier: row.try_get("identifier").unwrap_or_default(),
        project_key: row.try_get("project_key").unwrap_or_default(),
        title: row.try_get("title").unwrap_or_default(),
        description: row.try_get("description").unwrap_or_default(),
        state: IssueState::parse(&row.try_get::<String, _>("state").unwrap_or_default()),
        priority: IssuePriority::parse(&row.try_get::<String, _>("priority").unwrap_or_default()),
        cycle_id: row.try_get("cycle_id").ok().flatten(),
        labels,
        due_date: row.try_get("due_date").ok().flatten(),
        position: row.try_get("position").unwrap_or(0),
        created_at: row.try_get("created_at").unwrap_or_default(),
        updated_at: row.try_get("updated_at").unwrap_or_default(),
    }
}

fn map_cycle_row(row: &SqliteRow) -> IssueCycleRecord {
    IssueCycleRecord {
        id: row.try_get("id").unwrap_or_default(),
        name: row.try_get("name").unwrap_or_default(),
        goal: row.try_get("goal").unwrap_or_default(),
        project_key: row.try_get("project_key").unwrap_or_default(),
        status: CycleStatus::parse(&row.try_get::<String, _>("status").unwrap_or_default()),
        start_date: row.try_get("start_date").unwrap_or_default(),
        end_date: row.try_get("end_date").unwrap_or_default(),
        total_issues: row.try_get("total_issues").unwrap_or(0),
        completed_issues: row.try_get("completed_issues").unwrap_or(0),
        created_at: row.try_get("created_at").unwrap_or_default(),
    }
}

pub async fn list_snapshot(
    pool: &SqlitePool,
    project_key: Option<&str>,
) -> Result<IssueWorkspaceSnapshot, String> {
    let filter_key = project_key.map(str::trim).filter(|s| !s.is_empty());

    let issue_rows = if let Some(key) = filter_key {
        sqlx::query(
            "SELECT id, seq_num, identifier, project_key, title, description, state, priority,
                    cycle_id, labels_json, due_date, position, created_at, updated_at
             FROM issues
             WHERE project_key = ?1
             ORDER BY position ASC, updated_at DESC",
        )
        .bind(key)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query(
            "SELECT id, seq_num, identifier, project_key, title, description, state, priority,
                    cycle_id, labels_json, due_date, position, created_at, updated_at
             FROM issues
             ORDER BY position ASC, updated_at DESC",
        )
        .fetch_all(pool)
        .await
    }
    .map_err(|e| format!("Lecture issues échouée : {e}"))?;

    let cycle_rows = if let Some(key) = filter_key {
        sqlx::query(
            "SELECT c.id, c.name, c.goal, c.project_key, c.status, c.start_date, c.end_date, c.created_at,
                    COUNT(i.id) AS total_issues,
                    COALESCE(SUM(CASE WHEN i.state = 'done' THEN 1 ELSE 0 END), 0) AS completed_issues
             FROM issue_cycles c
             LEFT JOIN issues i ON i.cycle_id = c.id
             WHERE c.project_key = ?1
             GROUP BY c.id
             ORDER BY c.start_date DESC, c.created_at DESC",
        )
        .bind(key)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query(
            "SELECT c.id, c.name, c.goal, c.project_key, c.status, c.start_date, c.end_date, c.created_at,
                    COUNT(i.id) AS total_issues,
                    COALESCE(SUM(CASE WHEN i.state = 'done' THEN 1 ELSE 0 END), 0) AS completed_issues
             FROM issue_cycles c
             LEFT JOIN issues i ON i.cycle_id = c.id
             GROUP BY c.id
             ORDER BY c.start_date DESC, c.created_at DESC",
        )
        .fetch_all(pool)
        .await
    }
    .map_err(|e| format!("Lecture cycles échouée : {e}"))?;

    Ok(IssueWorkspaceSnapshot {
        issues: issue_rows.iter().map(map_issue_row).collect(),
        cycles: cycle_rows.iter().map(map_cycle_row).collect(),
    })
}

async fn fetch_issue_by_id(pool: &SqlitePool, id: &str) -> Result<IssueRecord, String> {
    let row = sqlx::query(
        "SELECT id, seq_num, identifier, project_key, title, description, state, priority,
                cycle_id, labels_json, due_date, position, created_at, updated_at
         FROM issues WHERE id = ?1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .map_err(|e| format!("Issue introuvable : {e}"))?;
    Ok(map_issue_row(&row))
}

pub async fn create_issue(
    pool: &SqlitePool,
    input: CreateIssueInput,
) -> Result<IssueRecord, String> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Le titre de l'issue est requis".into());
    }
    let project_key = if input.project_key.trim().is_empty() {
        "personal".to_string()
    } else {
        input.project_key.trim().to_string()
    };

    let prefix = derive_prefix(&project_key);
    let max_seq: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq_num), 0) FROM issues WHERE identifier LIKE ?1",
    )
    .bind(format!("{prefix}-%"))
    .fetch_one(pool)
    .await
    .unwrap_or(0);

    let seq_num = max_seq + 1;
    let identifier = format!("{prefix}-{seq_num}");
    let id = build_unique_id("iss");
    let now = Utc::now().to_rfc3339();
    let labels_json = serde_json::to_string(&input.labels.unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    let state = input.state.unwrap_or_default().as_str();
    let priority = input.priority.unwrap_or_default().as_str();
    let desc = input.description.unwrap_or_default();

    sqlx::query(
        "INSERT INTO issues (id, seq_num, identifier, project_key, title, description, state, priority,
                             cycle_id, labels_json, due_date, position, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
    )
    .bind(&id)
    .bind(seq_num)
    .bind(&identifier)
    .bind(&project_key)
    .bind(title)
    .bind(&desc)
    .bind(state)
    .bind(priority)
    .bind(&input.cycle_id)
    .bind(&labels_json)
    .bind(&input.due_date)
    .bind(seq_num * 100)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Création issue impossible : {e}"))?;

    fetch_issue_by_id(pool, &id).await
}

pub async fn update_issue(
    pool: &SqlitePool,
    input: UpdateIssueInput,
) -> Result<IssueRecord, String> {
    let existing = fetch_issue_by_id(pool, &input.id).await?;
    let title = input
        .title
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or(existing.title);
    let description = input.description.unwrap_or(existing.description);
    let state = input.state.unwrap_or(existing.state).as_str();
    let priority = input.priority.unwrap_or(existing.priority).as_str();
    let cycle_id = if input.clear_cycle.unwrap_or(false) {
        None
    } else {
        input.cycle_id.or(existing.cycle_id)
    };
    let due_date = if input.clear_due_date.unwrap_or(false) {
        None
    } else {
        input.due_date.or(existing.due_date)
    };
    let labels_json = serde_json::to_string(&input.labels.unwrap_or(existing.labels))
        .unwrap_or_else(|_| "[]".into());
    let position = input.position.unwrap_or(existing.position);
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE issues
         SET title = ?1, description = ?2, state = ?3, priority = ?4, cycle_id = ?5,
             labels_json = ?6, due_date = ?7, position = ?8, updated_at = ?9
         WHERE id = ?10",
    )
    .bind(&title)
    .bind(&description)
    .bind(state)
    .bind(priority)
    .bind(&cycle_id)
    .bind(&labels_json)
    .bind(&due_date)
    .bind(position)
    .bind(&now)
    .bind(&input.id)
    .execute(pool)
    .await
    .map_err(|e| format!("Mise à jour issue échouée : {e}"))?;

    fetch_issue_by_id(pool, &input.id).await
}

pub async fn delete_issue(pool: &SqlitePool, id: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM issues WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Suppression issue impossible : {e}"))?;
    Ok(())
}

pub async fn create_cycle(
    pool: &SqlitePool,
    input: CreateCycleInput,
) -> Result<IssueCycleRecord, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Le nom du cycle est requis".into());
    }
    let id = build_unique_id("cyc");
    let now = Utc::now().to_rfc3339();
    let goal = input.goal.unwrap_or_default();

    sqlx::query(
        "INSERT INTO issue_cycles (id, name, goal, project_key, status, start_date, end_date, created_at)
         VALUES (?1, ?2, ?3, ?4, 'draft', ?5, ?6, ?7)",
    )
    .bind(&id)
    .bind(name)
    .bind(&goal)
    .bind(input.project_key.trim())
    .bind(input.start_date.trim())
    .bind(input.end_date.trim())
    .bind(&now)
    .execute(pool)
    .await
    .map_err(|e| format!("Création cycle impossible : {e}"))?;

    Ok(IssueCycleRecord {
        id,
        name: name.to_string(),
        goal,
        project_key: input.project_key.trim().to_string(),
        status: CycleStatus::Draft,
        start_date: input.start_date.trim().to_string(),
        end_date: input.end_date.trim().to_string(),
        total_issues: 0,
        completed_issues: 0,
        created_at: now,
    })
}

pub async fn update_cycle_status(
    pool: &SqlitePool,
    id: &str,
    status: CycleStatus,
) -> Result<(), String> {
    sqlx::query("UPDATE issue_cycles SET status = ?1 WHERE id = ?2")
        .bind(status.as_str())
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Mise à jour statut cycle impossible : {e}"))?;
    Ok(())
}

pub async fn delete_cycle(pool: &SqlitePool, id: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM issue_cycles WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| format!("Suppression cycle impossible : {e}"))?;
    Ok(())
}
