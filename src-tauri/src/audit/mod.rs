use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use tokio::sync::OnceCell;
use ts_rs::TS;

/// Entrée persistée du journal d'audit local (`audit.sqlite`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AuditLogEntry {
    #[ts(type = "number")]
    pub id: i64,
    pub created_at: String,
    pub actor: String,
    pub action: String,
    pub project_id: Option<String>,
    pub target: String,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
}

/// Données nécessaires pour enregistrer une action dans `audit_logs`.
#[derive(Debug, Clone)]
pub struct AuditEntryInput {
    pub actor: String,
    pub action: String,
    pub project_id: Option<String>,
    pub target: String,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
}

/// Store SQLite local garantissant la traçabilité des connexions, révélations et actions.
pub struct AuditStore {
    db_path: Option<PathBuf>,
    pool: OnceCell<SqlitePool>,
}

impl Default for AuditStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AuditStore {
    pub fn new() -> Self {
        Self {
            db_path: None,
            pool: OnceCell::new(),
        }
    }

    #[allow(dead_code)]
    pub fn with_path(path: PathBuf) -> Self {
        Self {
            db_path: Some(path),
            pool: OnceCell::new(),
        }
    }

    fn resolve_path(&self) -> Result<PathBuf, String> {
        if let Some(path) = &self.db_path {
            return Ok(path.clone());
        }
        let base = std::env::var("APPDATA")
            .or_else(|_| std::env::var("HOME"))
            .map_err(|_| "Dossier de configuration introuvable pour audit.sqlite".to_string())?;
        Ok(PathBuf::from(base).join("ElmasDeck").join("audit.sqlite"))
    }

    async fn get_pool(&self) -> Result<&SqlitePool, String> {
        self.pool
            .get_or_try_init(|| async {
                let path = self.resolve_path()?;
                init_audit_pool(&path).await
            })
            .await
    }

    /// Enregistre un événement horodaté UTC dans la table locale `audit_logs`.
    pub async fn record(&self, input: AuditEntryInput) -> Result<AuditLogEntry, String> {
        let pool = self.get_pool().await?;
        let created_at = Utc::now().to_rfc3339();
        let res = sqlx::query(
            "INSERT INTO audit_logs (created_at, actor, action, project_id, target, before_json, after_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&created_at)
        .bind(&input.actor)
        .bind(&input.action)
        .bind(&input.project_id)
        .bind(&input.target)
        .bind(&input.before_json)
        .bind(&input.after_json)
        .execute(pool)
        .await
        .map_err(|e| format!("Échec écriture audit_log : {e}"))?;

        Ok(AuditLogEntry {
            id: res.last_insert_rowid(),
            created_at,
            actor: input.actor,
            action: input.action,
            project_id: input.project_id,
            target: input.target,
            before_json: input.before_json,
            after_json: input.after_json,
        })
    }

    /// Liste les derniers événements d'audit, filtrables par projet.
    pub async fn list(
        &self,
        limit: u32,
        project_id: Option<&str>,
    ) -> Result<Vec<AuditLogEntry>, String> {
        let pool = self.get_pool().await?;
        let bounded = i64::from(limit.clamp(1, 500));

        let rows = if let Some(pid) = project_id.map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(
                "SELECT id, created_at, actor, action, project_id, target, before_json, after_json
                 FROM audit_logs
                 WHERE project_id = ?1
                 ORDER BY id DESC
                 LIMIT ?2",
            )
            .bind(pid)
            .bind(bounded)
            .fetch_all(pool)
            .await
        } else {
            sqlx::query(
                "SELECT id, created_at, actor, action, project_id, target, before_json, after_json
                 FROM audit_logs
                 ORDER BY id DESC
                 LIMIT ?1",
            )
            .bind(bounded)
            .fetch_all(pool)
            .await
        }
        .map_err(|e| format!("Échec lecture audit_logs : {e}"))?;

        Ok(rows.into_iter().map(row_to_entry).collect())
    }
}

async fn init_audit_pool(path: &Path) -> Result<SqlitePool, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Création dossier audit impossible : {e}"))?;
    }
    let opts = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(opts)
        .await
        .map_err(|e| format!("Connexion audit.sqlite impossible : {e}"))?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS audit_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            created_at TEXT NOT NULL,
            actor TEXT NOT NULL,
            action TEXT NOT NULL,
            project_id TEXT,
            target TEXT NOT NULL,
            before_json TEXT,
            after_json TEXT
        )",
    )
    .execute(&pool)
    .await
    .map_err(|e| format!("Initialisation schéma audit_logs impossible : {e}"))?;

    Ok(pool)
}

fn row_to_entry(row: sqlx::sqlite::SqliteRow) -> AuditLogEntry {
    AuditLogEntry {
        id: row.get::<i64, _>("id"),
        created_at: row.get::<String, _>("created_at"),
        actor: row.get::<String, _>("actor"),
        action: row.get::<String, _>("action"),
        project_id: row.get::<Option<String>, _>("project_id"),
        target: row.get::<String, _>("target"),
        before_json: row.get::<Option<String>, _>("before_json"),
        after_json: row.get::<Option<String>, _>("after_json"),
    }
}

/// Retourne l'historique d'audit local stocké dans `%APPDATA%\ElmasDeck\audit.sqlite`.
#[tauri::command]
pub async fn list_audit_logs(
    limit: Option<u32>,
    project_id: Option<String>,
    store: tauri::State<'_, AuditStore>,
) -> Result<Vec<AuditLogEntry>, String> {
    store.list(limit.unwrap_or(100), project_id.as_deref()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn audit_store_records_and_lists_in_reverse_order() {
        let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("elmas_audit_{}_{}", std::process::id(), nanos));
        let _ = std::fs::remove_dir_all(&dir);
        let db = dir.join("audit.sqlite");
        let store = AuditStore::with_path(db);

        let first = store
            .record(AuditEntryInput {
                actor: "local-admin".into(),
                action: "connect_data_source".into(),
                project_id: Some("daloamarket".into()),
                target: "postgres://***".into(),
                before_json: None,
                after_json: Some("{\"mode\":\"readOnly\"}".into()),
            })
            .await
            .expect("record first");
        assert!(first.id >= 1);

        let second = store
            .record(AuditEntryInput {
                actor: "local-admin".into(),
                action: "reveal_sensitive_cell".into(),
                project_id: Some("daloamarket".into()),
                target: "users.phone#42".into(),
                before_json: Some("{\"masked\":true}".into()),
                after_json: Some("{\"revealed\":true}".into()),
            })
            .await
            .expect("record second");
        assert!(second.id > first.id);

        let logs = store.list(10, Some("daloamarket")).await.expect("list logs");
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0].action, "reveal_sensitive_cell");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
