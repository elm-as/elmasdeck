use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Statut final d'une session Deep Work Focus persistée dans `workspace.sqlite`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum FocusSessionStatus {
    #[default]
    Completed,
    Interrupted,
}

impl FocusSessionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Interrupted => "interrupted",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "interrupted" => Self::Interrupted,
            _ => Self::Completed,
        }
    }
}

/// Session Focus enregistrée dans l'historique personnel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FocusSessionRecord {
    pub id: String,
    pub project_key: String,
    pub issue_id: Option<String>,
    pub issue_identifier: String,
    pub title: String,
    #[ts(type = "number")]
    pub preset_minutes: i64,
    #[ts(type = "number")]
    pub elapsed_seconds: i64,
    pub status: FocusSessionStatus,
    pub notes: String,
    pub started_at: String,
    pub ended_at: String,
}

/// Charge utile pour enregistrer une session Focus terminée ou interrompue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LogFocusSessionInput {
    pub project_key: String,
    pub issue_id: Option<String>,
    pub issue_identifier: String,
    pub title: String,
    #[ts(type = "number")]
    pub preset_minutes: i64,
    #[ts(type = "number")]
    pub elapsed_seconds: i64,
    pub status: FocusSessionStatus,
    pub notes: String,
    pub started_at: Option<String>,
}

/// Synthèse quotidienne et historique récent du module Deep Work Focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FocusSummary {
    #[ts(type = "number")]
    pub today_minutes: i64,
    #[ts(type = "number")]
    pub total_minutes: i64,
    #[ts(type = "number")]
    pub today_sessions: i64,
    #[ts(type = "number")]
    pub streak_days: i64,
    pub recent_sessions: Vec<FocusSessionRecord>,
}
