use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::Utc;

use crate::audit::AuditStore;
use super::types::{
    BreakdownSlice, CommandCenterAlert, CommandCenterSummary, ConnectionProfile,
    ConnectionStatus, SchemaInfo, SeriesPoint, SeriesResult,
};
use super::DataSource;

/// Construit le résumé temps réel du Command Center à partir des sources réellement connectées.
pub async fn build_command_center_summary(
    profiles: &[ConnectionProfile],
    sources: &[(String, Arc<dyn DataSource>)],
    schemas: &[(String, SchemaInfo)],
    audit_store: &AuditStore,
) -> CommandCenterSummary {
    let mut updated_profiles = profiles.to_vec();
    let mut alerts = Vec::new();
    let mut total_tables: u32 = 0;
    let mut total_estimated_rows: i64 = 0;
    let mut healthy_count: u32 = 0;
    let mut error_count: u32 = 0;
    let mut source_breakdown = Vec::new();
    let mut daily_totals: BTreeMap<String, i64> = BTreeMap::new();

    for profile in &mut updated_profiles {
        let Some((_, src)) = sources.iter().find(|(id, _)| id == &profile.id) else {
            if profile.status == ConnectionStatus::Error {
                error_count += 1;
                alerts.push(make_error_alert(profile));
            }
            continue;
        };

        let report = src.health().await;
        profile.last_latency_ms = Some(report.latency_ms);
        if report.ok {
            profile.status = ConnectionStatus::Connected;
            profile.last_error = None;
            healthy_count += 1;
        } else {
            profile.status = ConnectionStatus::Error;
            profile.last_error = report.error.clone();
            error_count += 1;
            alerts.push(make_error_alert(profile));
        }

        if let Some((_, schema)) = schemas.iter().find(|(id, _)| id == &profile.id) {
            total_tables += schema.tables.len() as u32;
            let source_rows: i64 = schema.tables.iter().map(|t| t.estimated_rows).sum();
            total_estimated_rows += source_rows;
            source_breakdown.push(BreakdownSlice {
                label: profile.name.clone(),
                value: source_rows.max(schema.tables.len() as i64),
            });
            aggregate_recent_activity(src.as_ref(), schema, &mut daily_totals).await;
        }
    }

    let activity_series = if daily_totals.is_empty() {
        Vec::new()
    } else {
        vec![SeriesResult {
            name: "Activité quotidienne".into(),
            points: daily_totals
                .into_iter()
                .map(|(bucket, value)| SeriesPoint { bucket, value })
                .collect(),
        }]
    };

    let recent_audit = audit_store.list(12, None).await.unwrap_or_default();

    CommandCenterSummary {
        connections: updated_profiles,
        total_tables,
        total_estimated_rows,
        healthy_count,
        error_count,
        activity_series,
        source_breakdown,
        alerts,
        recent_audit,
        generated_at: Utc::now().to_rfc3339(),
    }
}

async fn aggregate_recent_activity(
    source: &dyn DataSource,
    schema: &SchemaInfo,
    daily_totals: &mut BTreeMap<String, i64>,
) {
    let candidate = schema.tables.iter().find_map(|table| {
        table
            .columns
            .iter()
            .find(|col| col.name == "created_at" || col.data_type.contains("timestamp"))
            .map(|col| (table.name.as_str(), col.name.as_str()))
    });

    let Some((table_name, col_name)) = candidate else {
        return;
    };
    if let Ok(series) = source.series(table_name, col_name, 30).await {
        for pt in series.points {
            *daily_totals.entry(pt.bucket).or_insert(0) += pt.value;
        }
    }
}

fn make_error_alert(profile: &ConnectionProfile) -> CommandCenterAlert {
    CommandCenterAlert {
        id: format!("conn-err-{}", profile.id),
        connection_id: profile.id.clone(),
        connection_name: profile.name.clone(),
        severity: "danger".into(),
        title: format!("Source {} déconnectée", profile.name),
        detail: profile
            .last_error
            .clone()
            .unwrap_or_else(|| "Échec de connexion".into()),
    }
}
