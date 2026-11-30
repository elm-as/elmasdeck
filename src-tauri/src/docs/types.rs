use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Types de blocs supportés par l'éditeur style AppFlowy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DocBlockType {
    #[default]
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    Todo,
    Bullet,
    Callout,
    Code,
    Divider,
}

impl DocBlockType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::Heading1 => "heading1",
            Self::Heading2 => "heading2",
            Self::Heading3 => "heading3",
            Self::Todo => "todo",
            Self::Bullet => "bullet",
            Self::Callout => "callout",
            Self::Code => "code",
            Self::Divider => "divider",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "heading1" => Self::Heading1,
            "heading2" => Self::Heading2,
            "heading3" => Self::Heading3,
            "todo" => Self::Todo,
            "bullet" => Self::Bullet,
            "callout" => Self::Callout,
            "code" => Self::Code,
            "divider" => Self::Divider,
            _ => Self::Paragraph,
        }
    }
}

/// Résumé d'une page documentaire dans l'arborescence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DocPageSummary {
    pub id: String,
    pub parent_id: Option<String>,
    pub project_key: String,
    pub title: String,
    pub icon: String,
    pub is_pinned: bool,
    #[ts(type = "number")]
    pub position: i64,
    #[ts(type = "number")]
    pub block_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Bloc éditorial individuel attaché à une page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DocBlockRecord {
    pub id: String,
    pub page_id: String,
    pub block_type: DocBlockType,
    pub content: String,
    pub checked: bool,
    #[ts(type = "number")]
    pub position: i64,
    pub updated_at: String,
}

/// Vue complète d'une page avec sa liste ordonnée de blocs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DocPageDetail {
    pub page: DocPageSummary,
    pub blocks: Vec<DocBlockRecord>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CreateDocPageInput {
    pub parent_id: Option<String>,
    pub project_key: String,
    pub title: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UpdateDocPageInput {
    pub id: String,
    pub title: Option<String>,
    pub project_key: Option<String>,
    pub icon: Option<String>,
    pub is_pinned: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SaveDocBlockItem {
    pub id: Option<String>,
    pub block_type: DocBlockType,
    pub content: String,
    pub checked: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SaveDocBlocksInput {
    pub page_id: String,
    pub blocks: Vec<SaveDocBlockItem>,
}
