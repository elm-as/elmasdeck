use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Statut d'un rendez-vous dans l'agenda Cal.diy local.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BookingStatus {
    #[default]
    Confirmed,
    Pending,
    Cancelled,
}

impl BookingStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Pending => "pending",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "pending" => Self::Pending,
            "cancelled" => Self::Cancelled,
            _ => Self::Confirmed,
        }
    }
}

/// Type de créneau réutilisable (ex. « Point DaloaMarket 30 min »).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EventTypeRecord {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    #[ts(type = "number")]
    pub duration_minutes: i64,
    pub location: String,
    pub project_key: String,
    pub is_active: bool,
    pub created_at: String,
}

/// Rendez-vous planifié dans l'agenda local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BookingRecord {
    pub id: String,
    pub event_type_id: Option<String>,
    pub project_key: String,
    pub title: String,
    pub date_iso: String,
    pub start_time: String,
    pub end_time: String,
    #[ts(type = "number")]
    pub duration_minutes: i64,
    pub status: BookingStatus,
    pub attendee_name: String,
    pub attendee_contact: String,
    pub location: String,
    pub notes: String,
    pub created_at: String,
}

/// Plage de disponibilité hebdomadaire (`1 = Lundi` .. `7 = Dimanche`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvailabilityDayRecord {
    #[ts(type = "number")]
    pub day_of_week: i64,
    pub enabled: bool,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CalendarSnapshot {
    pub event_types: Vec<EventTypeRecord>,
    pub bookings: Vec<BookingRecord>,
    pub availability: Vec<AvailabilityDayRecord>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CreateEventTypeInput {
    pub title: String,
    pub description: Option<String>,
    #[ts(type = "number")]
    pub duration_minutes: i64,
    pub location: Option<String>,
    pub project_key: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CreateBookingInput {
    pub event_type_id: Option<String>,
    pub project_key: String,
    pub title: String,
    pub date_iso: String,
    pub start_time: String,
    #[ts(type = "number")]
    pub duration_minutes: i64,
    pub attendee_name: Option<String>,
    pub attendee_contact: Option<String>,
    pub location: Option<String>,
    pub notes: Option<String>,
}
