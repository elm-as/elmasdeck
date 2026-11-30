use std::sync::Arc;

use crate::data_source::types::{BreakdownSlice, QueryFilter, SchemaInfo};
use crate::data_source::DataSource;

use super::heuristics::is_boolean_column;
use super::profile::ProjectProfileConfig;
use super::profile_builder::{find_table, format_metric_value};
use super::tab_analytics::{
    find_first_col, safe_count, safe_donut, safe_sum, tab_filters,
};
use super::types::{BarWidgetData, DonutWidgetData, TabKpiItem};

pub(crate) async fn build_finances_widgets(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
) -> (Vec<TabKpiItem>, Vec<DonutWidgetData>, Vec<BarWidgetData>) {
    let escrow_sum = safe_sum(source, schema, profile, "escrow_transactions", "amount").await;
    let payout_sum = safe_sum(source, schema, profile, "payouts", "amount").await;
    let monet_sum = safe_sum(source, schema, profile, "monetization_transactions", "amount").await;
    let audit_cnt = safe_count(source, schema, profile, "admin_financial_audit_logs", None).await;

    let kpis = vec![
        TabKpiItem {
            id: "fin-escrow".into(),
            label: "Volume Escrow".into(),
            formatted_value: format_metric_value(escrow_sum, Some("FCFA")),
            raw_value: escrow_sum,
            tone: "accent".into(),
            target_table: "escrow_transactions".into(),
            filter: None,
        },
        TabKpiItem {
            id: "fin-payouts".into(),
            label: "Volume Payouts".into(),
            formatted_value: format_metric_value(payout_sum, Some("FCFA")),
            raw_value: payout_sum,
            tone: "ok".into(),
            target_table: "payouts".into(),
            filter: None,
        },
        TabKpiItem {
            id: "fin-monetization".into(),
            label: "Monétisation".into(),
            formatted_value: format_metric_value(monet_sum, Some("FCFA")),
            raw_value: monet_sum,
            tone: "ok".into(),
            target_table: "monetization_transactions".into(),
            filter: None,
        },
        TabKpiItem {
            id: "fin-audit".into(),
            label: "Audit financier".into(),
            formatted_value: format_metric_value(audit_cnt as f64, None),
            raw_value: audit_cnt as f64,
            tone: "accent".into(),
            target_table: "admin_financial_audit_logs".into(),
            filter: None,
        },
    ];

    let mut donuts = Vec::new();
    if let Some(d) = safe_donut(source, schema, profile, ("fin-d-escrow", "Escrow par statut", "escrow_transactions", "status")).await {
        donuts.push(d);
    }
    if let Some(d) = safe_donut(source, schema, profile, ("fin-d-payout", "Payouts par statut", "payouts", "status")).await {
        donuts.push(d);
    }

    let mut bars = Vec::new();
    if let Some(tbl) = find_table(schema, "monetization_transactions") {
        if let Some(col) = find_first_col(tbl, &["type", "kind", "pack_type", "category", "status"]) {
            let filters = tab_filters(tbl, profile, None);
            if let Ok(slices) = source.breakdown_where("monetization_transactions", col, &filters).await {
                bars.push(BarWidgetData {
                    id: "fin-bar-monet".into(),
                    title: "Monétisation par type".into(),
                    subtitle: format!("Colonne {col}"),
                    unit: "trans.".into(),
                    target_table: "monetization_transactions".into(),
                    slices,
                });
            }
        }
    }

    (kpis, donuts, bars)
}

pub(crate) async fn build_feedback_widgets(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
) -> (Vec<TabKpiItem>, Vec<DonutWidgetData>, Vec<BarWidgetData>) {
    let fb_cnt = safe_count(source, schema, profile, "user_feedbacks", None).await;
    let sug_cnt = safe_count(source, schema, profile, "feature_suggestions", None).await;

    let kpis = vec![
        TabKpiItem {
            id: "fb-count".into(),
            label: "Retours utilisateurs".into(),
            formatted_value: format_metric_value(fb_cnt as f64, None),
            raw_value: fb_cnt as f64,
            tone: "accent".into(),
            target_table: "user_feedbacks".into(),
            filter: None,
        },
        TabKpiItem {
            id: "sug-count".into(),
            label: "Suggestions".into(),
            formatted_value: format_metric_value(sug_cnt as f64, None),
            raw_value: sug_cnt as f64,
            tone: "ok".into(),
            target_table: "feature_suggestions".into(),
            filter: None,
        },
    ];

    let mut bars = Vec::new();
    if let Some(tbl) = find_table(schema, "user_feedbacks") {
        let filters = tab_filters(tbl, profile, None);
        let mut slices = Vec::new();
        for col in &tbl.columns {
            if !is_boolean_column(col) || col.name.contains("test") {
                continue;
            }
            if let Ok(stats) = source.boolean_stats("user_feedbacks", &col.name, &filters).await {
                if stats.true_count > 0 {
                    slices.push(BreakdownSlice {
                        label: col.name.clone(),
                        value: stats.true_count,
                    });
                }
            }
        }
        slices.sort_by(|a, b| b.value.cmp(&a.value));
        if !slices.is_empty() {
            bars.push(BarWidgetData {
                id: "fb-issues".into(),
                title: "Problèmes signalés (cases cochées)".into(),
                subtitle: "Comptage réel des retours positifs par critère".into(),
                unit: "retours".into(),
                target_table: "user_feedbacks".into(),
                slices,
            });
        }
    }

    (kpis, Vec::new(), bars)
}

pub(crate) async fn build_orders_widgets(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
) -> (Vec<TabKpiItem>, Vec<DonutWidgetData>, Vec<BarWidgetData>) {
    let orders_cnt = safe_count(source, schema, profile, "orders", None).await;
    let assign_cnt = safe_count(source, schema, profile, "delivery_assignments", None).await;
    let drivers_cnt = safe_count(source, schema, profile, "delivery_persons", None).await;
    let pending_flt = Some(QueryFilter { column: "verification_status".into(), op: "eq".into(), value: "pending".into() });
    let pending_cnt = safe_count(source, schema, profile, "delivery_persons", pending_flt.clone()).await;

    let kpis = vec![
        TabKpiItem { id: "ord-cnt".into(), label: "Commandes".into(), formatted_value: format_metric_value(orders_cnt as f64, None), raw_value: orders_cnt as f64, tone: "accent".into(), target_table: "orders".into(), filter: None },
        TabKpiItem { id: "deliv-cnt".into(), label: "Assignations livraisons".into(), formatted_value: format_metric_value(assign_cnt as f64, None), raw_value: assign_cnt as f64, tone: "accent".into(), target_table: "delivery_assignments".into(), filter: None },
        TabKpiItem { id: "drv-cnt".into(), label: "Livreurs".into(), formatted_value: format_metric_value(drivers_cnt as f64, None), raw_value: drivers_cnt as f64, tone: "ok".into(), target_table: "delivery_persons".into(), filter: None },
        TabKpiItem { id: "drv-pend".into(), label: "Livreurs à vérifier".into(), formatted_value: format_metric_value(pending_cnt as f64, None), raw_value: pending_cnt as f64, tone: if pending_cnt > 0 { "warn" } else { "ok" }.into(), target_table: "delivery_persons".into(), filter: pending_flt },
    ];

    let mut donuts = Vec::new();
    if let Some(d) = safe_donut(source, schema, profile, ("ord-d-status", "Commandes par statut", "orders", "status")).await {
        donuts.push(d);
    }
    if let Some(d) = safe_donut(source, schema, profile, ("ord-d-deliv", "Livraisons par statut", "delivery_assignments", "status")).await {
        donuts.push(d);
    }

    let mut bars = Vec::new();
    if let Some(tbl) = find_table(schema, "orders") {
        if let Some(col) = find_first_col(tbl, &["delivery_mode", "mode", "fulfillment_mode"]) {
            let filters = tab_filters(tbl, profile, None);
            if let Ok(slices) = source.breakdown_where("orders", col, &filters).await {
                bars.push(BarWidgetData {
                    id: "ord-bar-mode".into(),
                    title: "Modes de livraison".into(),
                    subtitle: format!("Colonne {col}"),
                    unit: "cmd".into(),
                    target_table: "orders".into(),
                    slices,
                });
            }
        }
    }

    (kpis, donuts, bars)
}

pub(crate) async fn build_moderation_widgets(
    source: &Arc<dyn DataSource>,
    schema: &SchemaInfo,
    profile: Option<&ProjectProfileConfig>,
) -> (Vec<TabKpiItem>, Vec<DonutWidgetData>, Vec<BarWidgetData>) {
    let f_rep = Some(QueryFilter { column: "status".into(), op: "eq".into(), value: "open".into() });
    let f_susp = Some(QueryFilter { column: "is_suspect".into(), op: "eq".into(), value: "true".into() });
    let f_ban = Some(QueryFilter { column: "ban_appeal_status".into(), op: "neq".into(), value: "none".into() });

    let rep_cnt = safe_count(source, schema, profile, "reports", f_rep.clone()).await;
    let disp_cnt = safe_count(source, schema, profile, "order_disputes", f_rep.clone()).await;
    let susp_cnt = safe_count(source, schema, profile, "users", f_susp.clone()).await;
    let ban_cnt = safe_count(source, schema, profile, "users", f_ban.clone()).await;
    let rej_cnt = safe_count(source, schema, profile, "account_rejoin_flags", None).await;

    let kpis = vec![
        TabKpiItem { id: "mod-rep".into(), label: "Signalements ouverts".into(), formatted_value: format_metric_value(rep_cnt as f64, None), raw_value: rep_cnt as f64, tone: if rep_cnt > 0 { "danger" } else { "ok" }.into(), target_table: "reports".into(), filter: f_rep.clone() },
        TabKpiItem { id: "mod-disp".into(), label: "Litiges ouverts".into(), formatted_value: format_metric_value(disp_cnt as f64, None), raw_value: disp_cnt as f64, tone: if disp_cnt > 0 { "danger" } else { "ok" }.into(), target_table: "order_disputes".into(), filter: f_rep },
        TabKpiItem { id: "mod-susp".into(), label: "Comptes suspects".into(), formatted_value: format_metric_value(susp_cnt as f64, None), raw_value: susp_cnt as f64, tone: if susp_cnt > 0 { "warn" } else { "ok" }.into(), target_table: "users".into(), filter: f_susp },
        TabKpiItem { id: "mod-ban".into(), label: "Appels bannissement".into(), formatted_value: format_metric_value(ban_cnt as f64, None), raw_value: ban_cnt as f64, tone: if ban_cnt > 0 { "warn" } else { "ok" }.into(), target_table: "users".into(), filter: f_ban },
        TabKpiItem { id: "mod-rej".into(), label: "Drapeaux ré-inscription".into(), formatted_value: format_metric_value(rej_cnt as f64, None), raw_value: rej_cnt as f64, tone: if rej_cnt > 0 { "warn" } else { "ok" }.into(), target_table: "account_rejoin_flags".into(), filter: None },
    ];

    let mut donuts = Vec::new();
    if let Some(d) = safe_donut(source, schema, profile, ("mod-d-rep", "Signalements par statut", "reports", "status")).await {
        if !d.slices.is_empty() { donuts.push(d); }
    }
    if let Some(d) = safe_donut(source, schema, profile, ("mod-d-disp", "Litiges par statut", "order_disputes", "status")).await {
        if !d.slices.is_empty() { donuts.push(d); }
    }

    (kpis, donuts, Vec::new())
}
