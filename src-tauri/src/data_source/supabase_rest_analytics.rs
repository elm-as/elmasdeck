use chrono::Utc;
use reqwest::Client;
use serde_json::Value;

use super::filter_sql::bucket_timestamps_to_heatmap;
use super::sensitivity::validate_identifier;
use super::supabase_rest_helpers::{
    compute_rest_boolean_stats, compute_rest_numeric_stats, encode_rest_filters,
    group_rest_breakdown, group_rest_series,
};
use super::types::{
    BooleanStats, BreakdownSlice, HeatmapCell, NumericStats, QueryFilter, SeriesResult,
};

pub(crate) async fn rest_count_where(
    client: &Client,
    base_url: &str,
    api_key: &str,
    table: &str,
    select_col: &str,
    filters: &[QueryFilter],
) -> Result<i64, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(select_col)?;
    let filter_qs = encode_rest_filters(filters)?;
    let mut url = format!("{base_url}/rest/v1/{valid_table}?select={valid_col}");
    if !filter_qs.is_empty() {
        url.push('&');
        url.push_str(&filter_qs);
    }
    let resp = client
        .head(&url)
        .header("apikey", api_key)
        .header("Authorization", format!("Bearer {api_key}"))
        .header("Prefer", "count=exact")
        .send()
        .await
        .map_err(|e| format!("Comptage Supabase échoué : {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Supabase HEAD HTTP {}", resp.status().as_u16()));
    }
    let total = resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split('/').nth(1))
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(0);
    Ok(total)
}

async fn fetch_filtered_rows(
    client: &Client,
    base_url: &str,
    api_key: &str,
    table: &str,
    select_col: &str,
    filters: &[QueryFilter],
    extra_qs: Option<&str>,
) -> Result<Vec<Value>, String> {
    let valid_table = validate_identifier(table)?;
    let valid_col = validate_identifier(select_col)?;
    let filter_qs = encode_rest_filters(filters)?;
    let mut url = format!("{base_url}/rest/v1/{valid_table}?select={valid_col}&limit=5000");
    if !filter_qs.is_empty() {
        url.push('&');
        url.push_str(&filter_qs);
    }
    if let Some(extra) = extra_qs {
        url.push('&');
        url.push_str(extra);
    }
    let resp = client
        .get(&url)
        .header("apikey", api_key)
        .header("Authorization", format!("Bearer {api_key}"))
        .send()
        .await
        .map_err(|e| format!("Lecture analytique Supabase échouée : {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Supabase REST HTTP {}", resp.status().as_u16()));
    }
    resp.json::<Vec<Value>>()
        .await
        .map_err(|e| format!("Décodage JSON Supabase : {e}"))
}

pub(crate) async fn rest_series_where(
    client: &Client,
    base_url: &str,
    api_key: &str,
    table: &str,
    date_col: &str,
    days: u32,
    filters: &[QueryFilter],
) -> Result<SeriesResult, String> {
    let since = (Utc::now() - chrono::Duration::days(i64::from(days.clamp(7, 180)))).to_rfc3339();
    let extra = format!("{date_col}=gte.{since}");
    let rows = fetch_filtered_rows(client, base_url, api_key, table, date_col, filters, Some(&extra)).await?;
    Ok(SeriesResult {
        name: table.to_string(),
        points: group_rest_series(&rows, date_col),
    })
}

pub(crate) async fn rest_breakdown_where(
    client: &Client,
    base_url: &str,
    api_key: &str,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<Vec<BreakdownSlice>, String> {
    let rows = fetch_filtered_rows(client, base_url, api_key, table, col, filters, None).await?;
    Ok(group_rest_breakdown(&rows, col))
}

pub(crate) async fn rest_numeric_stats(
    client: &Client,
    base_url: &str,
    api_key: &str,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<NumericStats, String> {
    let rows = fetch_filtered_rows(client, base_url, api_key, table, col, filters, None).await?;
    Ok(compute_rest_numeric_stats(&rows, col))
}

pub(crate) async fn rest_boolean_stats(
    client: &Client,
    base_url: &str,
    api_key: &str,
    table: &str,
    col: &str,
    filters: &[QueryFilter],
) -> Result<BooleanStats, String> {
    let rows = fetch_filtered_rows(client, base_url, api_key, table, col, filters, None).await?;
    Ok(compute_rest_boolean_stats(&rows, col))
}

pub(crate) async fn rest_heatmap(
    client: &Client,
    base_url: &str,
    api_key: &str,
    table: &str,
    date_col: &str,
    days: u32,
) -> Result<Vec<HeatmapCell>, String> {
    let since = (Utc::now() - chrono::Duration::days(i64::from(days.clamp(7, 180)))).to_rfc3339();
    let extra = format!("{date_col}=gte.{since}");
    let rows = fetch_filtered_rows(client, base_url, api_key, table, date_col, &[], Some(&extra)).await?;
    let stamps: Vec<&str> = rows
        .iter()
        .filter_map(|r| r.get(date_col).and_then(Value::as_str))
        .collect();
    Ok(bucket_timestamps_to_heatmap(stamps))
}
