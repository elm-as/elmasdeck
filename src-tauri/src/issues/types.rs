use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Colonne d'avancement d'une issue façon Plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IssueState {
    Backlog,
    #[default]
    Todo,
    InProgress,
    InReview,
    Done,
    Cancelled,
}

impl IssueState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Todo => "todo",
            Self::InProgress => "inProgress",
            Self::InReview => "inReview",
            Self::Done => "done",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "backlog" => Self::Backlog,
            "inProgress" => Self::InProgress,
            "inReview" => Self::InReview,
            "done" => Self::Done,
            "cancelled" => Self::Cancelled,
            _ => Self::Todo,
        }
    }
}

/// Priorité d'une issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IssuePriority {
    Urgent,
    High,
    #[default]
    Medium,
    Low,
    None,
}

impl IssuePriority {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::None => "none",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "urgent" => Self::Urgent,
            "high" => Self::High,
            "low" => Self::Low,
            "none" => Self::None,
            _ => Self::Medium,
        }
    }
}

/// Statut d'un cycle / sprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CycleStatus {
    #[default]
    Draft,
    Active,
    Completed,
}

impl CycleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Completed => "completed",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "active" => Self::Active,
            "completed" => Self::Completed,
            _ => Self::Draft,
        }
    }
}

/// Enregistrement complet d'une tâche / issue persistée dans `workspace.sqlite`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IssueRecord {
    pub id: String,
    #[ts(type = "number")]
    pub seq_num: i64,
    pub identifier: String,
    pub project_key: String,
    pub title: String,
    pub description: String,
    pub state: IssueState,
    pub priority: IssuePriority,
    pub cycle_id: Option<String>,
    pub labels: Vec<String>,
    pub due_date: Option<String>,
    #[ts(type = "number")]
    pub position: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Enregistrement d'un cycle avec compteurs agrégés.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IssueCycleRecord {
    pub id: String,
    pub name: String,
    pub goal: String,
    pub project_key: String,
    pub status: CycleStatus,
    pub start_date: String,
    pub end_date: String,
    #[ts(type = "number")]
    pub total_issues: i64,
    #[ts(type = "number")]
    pub completed_issues: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CreateIssueInput {
    pub project_key: String,
    pub title: String,
    pub description: Option<String>,
    pub state: Option<IssueState>,
    pub priority: Option<IssuePriority>,
    pub cycle_id: Option<String>,
    pub labels: Option<Vec<String>>,
    pub due_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UpdateIssueInput {
    pub id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub state: Option<IssueState>,
    pub priority: Option<IssuePriority>,
    pub cycle_id: Option<String>,
    pub clear_cycle: Option<bool>,
    pub labels: Option<Vec<String>>,
    pub due_date: Option<String>,
    pub clear_due_date: Option<bool>,
    #[ts(type = "number | null")]
    pub position: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CreateCycleInput {
    pub name: String,
    pub goal: Option<String>,
    pub project_key: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IssueWorkspaceSnapshot {
    pub issues: Vec<IssueRecord>,
    pub cycles: Vec<IssueCycleRecord>,
}
