use std::path::{Path, PathBuf};

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Executor, SqlitePool};
use tokio::sync::OnceCell;

/// Store SQLite offline-first partagé pour les modules workspace (Tâches Plane, Docs, Agenda).
pub struct WorkspaceDbStore {
    db_path: Option<PathBuf>,
    pool: OnceCell<SqlitePool>,
}

impl Default for WorkspaceDbStore {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceDbStore {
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
            .map_err(|_| "Dossier de configuration introuvable pour workspace.sqlite".to_string())?;
        Ok(PathBuf::from(base).join("ElmasDeck").join("workspace.sqlite"))
    }

    /// Retourne le pool SQLite initialisé avec schéma et contraintes FK activées.
    pub async fn pool(&self) -> Result<&SqlitePool, String> {
        self.pool
            .get_or_try_init(|| async {
                let path = self.resolve_path()?;
                init_workspace_pool(&path).await
            })
            .await
    }
}

async fn init_workspace_pool(path: &Path) -> Result<SqlitePool, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Création dossier workspace.sqlite impossible : {e}"))?;
    }

    let opts = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal);

    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .after_connect(|conn, _meta| {
            Box::pin(async move {
                conn.execute("PRAGMA foreign_keys = ON;").await?;
                Ok(())
            })
        })
        .connect_with(opts)
        .await
        .map_err(|e| format!("Ouverture workspace.sqlite impossible : {e}"))?;

    run_migrations(&pool).await?;
    Ok(pool)
}

async fn run_migrations(pool: &SqlitePool) -> Result<(), String> {
    let schema_sql = "
        CREATE TABLE IF NOT EXISTS issue_cycles (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            goal TEXT NOT NULL DEFAULT '',
            project_key TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'draft',
            start_date TEXT NOT NULL,
            end_date TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS issues (
            id TEXT PRIMARY KEY,
            seq_num INTEGER NOT NULL,
            identifier TEXT NOT NULL UNIQUE,
            project_key TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            state TEXT NOT NULL DEFAULT 'todo',
            priority TEXT NOT NULL DEFAULT 'medium',
            cycle_id TEXT REFERENCES issue_cycles(id) ON DELETE SET NULL,
            labels_json TEXT NOT NULL DEFAULT '[]',
            due_date TEXT,
            position INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_issues_project_state ON issues(project_key, state);
        CREATE INDEX IF NOT EXISTS idx_issues_cycle ON issues(cycle_id);

        CREATE TABLE IF NOT EXISTS doc_pages (
            id TEXT PRIMARY KEY,
            parent_id TEXT REFERENCES doc_pages(id) ON DELETE CASCADE,
            project_key TEXT NOT NULL DEFAULT 'Personnel',
            title TEXT NOT NULL,
            icon TEXT NOT NULL DEFAULT 'file-text',
            is_pinned INTEGER NOT NULL DEFAULT 0,
            position INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS doc_blocks (
            id TEXT PRIMARY KEY,
            page_id TEXT NOT NULL REFERENCES doc_pages(id) ON DELETE CASCADE,
            block_type TEXT NOT NULL DEFAULT 'paragraph',
            content TEXT NOT NULL DEFAULT '',
            checked INTEGER NOT NULL DEFAULT 0,
            position INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_doc_pages_project_parent ON doc_pages(project_key, parent_id, position);
        CREATE INDEX IF NOT EXISTS idx_doc_blocks_page_pos ON doc_blocks(page_id, position);

        CREATE TABLE IF NOT EXISTS calendar_event_types (
            id TEXT PRIMARY KEY,
            slug TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            duration_minutes INTEGER NOT NULL DEFAULT 30,
            location TEXT NOT NULL DEFAULT 'Visio',
            project_key TEXT NOT NULL DEFAULT 'Personnel',
            is_active INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS calendar_bookings (
            id TEXT PRIMARY KEY,
            event_type_id TEXT REFERENCES calendar_event_types(id) ON DELETE SET NULL,
            project_key TEXT NOT NULL DEFAULT 'Personnel',
            title TEXT NOT NULL,
            date_iso TEXT NOT NULL,
            start_time TEXT NOT NULL,
            end_time TEXT NOT NULL,
            duration_minutes INTEGER NOT NULL DEFAULT 30,
            status TEXT NOT NULL DEFAULT 'confirmed',
            attendee_name TEXT NOT NULL DEFAULT '',
            attendee_contact TEXT NOT NULL DEFAULT '',
            location TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS calendar_availability (
            day_of_week INTEGER PRIMARY KEY,
            enabled INTEGER NOT NULL DEFAULT 1,
            start_time TEXT NOT NULL DEFAULT '09:00',
            end_time TEXT NOT NULL DEFAULT '18:00'
        );

        CREATE INDEX IF NOT EXISTS idx_calendar_bookings_date ON calendar_bookings(date_iso, start_time);
        CREATE INDEX IF NOT EXISTS idx_calendar_bookings_project ON calendar_bookings(project_key);

        CREATE TABLE IF NOT EXISTS focus_sessions (
            id TEXT PRIMARY KEY,
            project_key TEXT NOT NULL DEFAULT 'Personnel',
            issue_id TEXT REFERENCES issues(id) ON DELETE SET NULL,
            issue_identifier TEXT NOT NULL DEFAULT '',
            title TEXT NOT NULL,
            preset_minutes INTEGER NOT NULL DEFAULT 25,
            elapsed_seconds INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'completed',
            notes TEXT NOT NULL DEFAULT '',
            started_at TEXT NOT NULL,
            ended_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_focus_sessions_started ON focus_sessions(started_at DESC);
    ";

    sqlx::raw_sql(schema_sql)
        .execute(pool)
        .await
        .map_err(|e| format!("Migration workspace.sqlite échouée : {e}"))?;
    Ok(())
}
