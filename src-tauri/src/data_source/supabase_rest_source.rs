use std::collections::HashMap;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use serde_json::Value;
use tokio::sync::RwLock;

use super::sensitivity::{classify_column_sensitivity, validate_identifier};
use super::supabase_rest_analytics::{
    rest_boolean_stats, rest_breakdown_where, rest_count_where, rest_heatmap, rest_numeric_stats,
    rest_series_where,
};
use super::supabase_rest_helpers::{
    encode_rest_filters, encode_rest_search, parse_openapi_columns, sanitize_rest_row,
};
use super::types::{
    BooleanStats, BreakdownSlice, ColumnSchema, ColumnSensitivity, HealthReport, HeatmapCell,
    NumericStats, PageResult, QueryFilter, QuerySpec, SchemaInfo, SeriesResult, TableSchema,
};
use super::{DataSource, RevealCellRequest};

const REST_TIMEOUT: Duration = Duration::from_secs(8);

pub struct SupabaseRestSource {
    connection_id: String,
    base_url: String,
    api_key: String,
    client: Client,
    first_col_by_table: RwLock<HashMap<String, String>>,
}

impl SupabaseRestSource {
    pub fn new(connection_id: String, base_url: String, api_key: String) -> Result<Self, String> {
        let clean_url = base_url.trim().trim_end_matches('/').to_string();
        if !clean_url.starts_with("http://") && !clean_url.starts_with("https://") {
            return Err("URL Supabase invalide (http/https attendu)".into());
        }
        let client = Client::builder()
            .timeout(REST_TIMEOUT)
            .build()
            .map_err(|e| format!("Initialisation client HTTP impossible : {e}"))?;
        Ok(Self {
            connection_id,
            base_url: clean_url,
            api_key,
            client,
            first_col_by_table: RwLock::new(HashMap::new()),
        })
    }

    async fn resolve_first_col(&self, table: &str) -> String {
        if let Some(col) = self.first_col_by_table.read().await.get(table).cloned() {
            return col;
        }
        if let Ok(spec) = self.fetch_openapi_spec().await {
            if let Some(def) = spec.get("definitions").and_then(|d| d.get(table)) {
                let cols = parse_openapi_columns(table, def);
                if let Some(first) = cols.first().map(|c| c.name.clone()) {
                    self.first_col_by_table.write().await.insert(table.to_string(), first.clone());
                    return first;
                }
            }
        }
        "id".to_string()
    }

    async fn fetch_openapi_spec(&self) -> Result<Value, String> {
        let url = format!("{}/rest/v1/", self.base_url);
        let resp = self
            .client
            .get(&url)
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .map_err(|e| format!("Erreur connexion Supabase REST : {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Supabase REST HTTP {}", resp.status().as_u16()));
        }
        resp.json::<Value>()
            .await
            .map_err(|e| format!("Réponse OpenAPI PostgREST invalide : {e}"))
    }

    async fn count_table(&self, table: &str, first_col: &str) -> i64 {
        let url = format!("{}/rest/v1/{table}?select={first_col}", self.base_url);
        let Ok(resp) = self
            .client
            .head(&url)
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Prefer", "count=exact")
            .send()
            .await
        else {
            return 0;
        };
        resp.headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split('/').nth(1))
            .and_then(|n| n.parse::<i64>().ok())
            .unwrap_or(0)
    }
}

#[async_trait]
impl DataSource for SupabaseRestSource {
    async fn health(&self) -> HealthReport {
        let started = Instant::now();
        let url = format!("{}/rest/v1/", self.base_url);
        let res = self
            .client
            .get(&url)
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await;
        let latency_ms = started.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        match res {
            Ok(resp) if resp.status().is_success() => HealthReport {
                ok: true,
                latency_ms,
                server_version: Some("Supabase PostgREST".into()),
                error: None,
                checked_at: Utc::now().to_rfc3339(),
            },
            Ok(resp) => HealthReport {
                ok: false,
                latency_ms,
                server_version: None,
                error: Some(format!("HTTP {}", resp.status().as_u16())),
                checked_at: Utc::now().to_rfc3339(),
            },
            Err(err) => HealthReport {
                ok: false,
                latency_ms,
                server_version: None,
                error: Some(err.to_string()),
                checked_at: Utc::now().to_rfc3339(),
            },
        }
    }

    async fn introspect(&self) -> Result<SchemaInfo, String> {
        let spec = self.fetch_openapi_spec().await?;
        let Some(defs) = spec.get("definitions").and_then(Value::as_object) else {
            return Err("Schéma PostgREST sans definitions".into());
        };

        let mut tables = Vec::new();
        let mut first_cols = HashMap::new();
        for (table_name, def) in defs {
            if validate_identifier(table_name).is_err() {
                continue;
            }
            let columns = parse_openapi_columns(table_name, def);
            let first_col = columns.first().map(|c| c.name.as_str()).unwrap_or("id");
            first_cols.insert(table_name.clone(), first_col.to_string());
            let estimated_rows = if columns.is_empty() {
                0
            } else {
                self.count_table(table_name, first_col).await
            };
            tables.push(TableSchema { name: table_name.clone(), estimated_rows, columns });
        }
        *self.first_col_by_table.write().await = first_cols;
        tables.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(SchemaInfo {
            connection_id: self.connection_id.clone(),
            tables,
            introspected_at: Utc::now().to_rfc3339(),
        })
    }

    async fn query(&self, spec: &QuerySpec) -> Result<PageResult, String> {
        let table = validate_identifier(&spec.table)?;
        let openapi = self.fetch_openapi_spec().await?;
        let def = openapi
            .get("definitions")
            .and_then(|d| d.get(table))
            .ok_or_else(|| format!("Table introuvable : {table}"))?;

        let visible_cols: Vec<ColumnSchema> = parse_openapi_columns(table, def)
            .into_iter()
            .filter(|c| c.sensitivity != ColumnSensitivity::Excluded)
            .collect();
        if visible_cols.is_empty() {
            return Err("Aucune colonne autorisée sur cette table".into());
        }

        let select_cols = visible_cols
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()
            .join(",");

        let limit = spec.page_size.clamp(1, 100);
        let offset = spec.page.saturating_sub(1) * limit;
        let mut url = format!("{}/rest/v1/{table}?select={select_cols}&limit={limit}&offset={offset}", self.base_url);
        let filter_qs = encode_rest_filters(&spec.filters)?;
        if !filter_qs.is_empty() {
            url.push('&');
            url.push_str(&filter_qs);
        }
        if let Some(search_qs) = encode_rest_search(spec.search.as_deref(), &visible_cols) {
            url.push('&');
            url.push_str(&search_qs);
        }
        if let Some(sort_col) = spec.sort_by.as_deref() {
            if visible_cols.iter().any(|c| c.name == sort_col) {
                let dir = if spec.sort_dir.as_deref() == Some("desc") { "desc" } else { "asc" };
                url.push_str(&format!("&order={sort_col}.{dir}"));
            }
        }

        let resp = self
            .client
            .get(&url)
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Prefer", "count=exact")
            .send()
            .await
            .map_err(|e| format!("Requête Supabase échouée : {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Supabase REST HTTP {}", resp.status().as_u16()));
        }

        let total_estimate = resp
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split('/').nth(1))
            .and_then(|n| n.parse::<i64>().ok())
            .unwrap_or(0);

        let raw_rows: Vec<Value> = resp
            .json()
            .await
            .map_err(|e| format!("Décodage JSON Supabase impossible : {e}"))?;

        let rows = raw_rows
            .into_iter()
            .map(|row| sanitize_rest_row(row, &visible_cols))
            .collect();

        Ok(PageResult {
            table: table.to_string(),
            columns: visible_cols,
            rows,
            total_estimate,
            page: spec.page.max(1),
            page_size: limit,
        })
    }

    async fn series(&self, table: &str, date_col: &str, days: u32) -> Result<SeriesResult, String> {
        rest_series_where(&self.client, &self.base_url, &self.api_key, table, date_col, days, &[]).await
    }

    async fn breakdown(&self, table: &str, col: &str) -> Result<Vec<BreakdownSlice>, String> {
        rest_breakdown_where(&self.client, &self.base_url, &self.api_key, table, col, &[]).await
    }

    async fn count_where(&self, table: &str, filters: &[QueryFilter]) -> Result<i64, String> {
        let first_col = self.resolve_first_col(table).await;
        rest_count_where(&self.client, &self.base_url, &self.api_key, table, &first_col, filters).await
    }

    async fn series_where(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
        filters: &[QueryFilter],
    ) -> Result<SeriesResult, String> {
        rest_series_where(&self.client, &self.base_url, &self.api_key, table, date_col, days, filters).await
    }

    async fn breakdown_where(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<Vec<BreakdownSlice>, String> {
        rest_breakdown_where(&self.client, &self.base_url, &self.api_key, table, col, filters).await
    }

    async fn numeric_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<NumericStats, String> {
        rest_numeric_stats(&self.client, &self.base_url, &self.api_key, table, col, filters).await
    }

    async fn boolean_stats(
        &self,
        table: &str,
        col: &str,
        filters: &[QueryFilter],
    ) -> Result<BooleanStats, String> {
        rest_boolean_stats(&self.client, &self.base_url, &self.api_key, table, col, filters).await
    }

    async fn weekday_hour_heatmap(
        &self,
        table: &str,
        date_col: &str,
        days: u32,
    ) -> Result<Vec<HeatmapCell>, String> {
        rest_heatmap(&self.client, &self.base_url, &self.api_key, table, date_col, days).await
    }

    async fn reveal_cell(&self, req: &RevealCellRequest) -> Result<String, String> {
        let table = validate_identifier(&req.table)?;
        let pk_col = validate_identifier(&req.pk_column)?;
        let col = validate_identifier(&req.column)?;
        if classify_column_sensitivity(table, col) == ColumnSensitivity::Excluded {
            return Err("Colonne exclue par la politique de sécurité".into());
        }
        let encoded_pk: String = url::form_urlencoded::byte_serialize(req.pk_value.as_bytes()).collect();
        let url = format!("{}/rest/v1/{table}?select={col}&{pk_col}=eq.{encoded_pk}&limit=1", self.base_url);
        let resp = self
            .client
            .get(&url)
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .map_err(|e| format!("Révélation Supabase échouée : {e}"))?;
        let rows: Vec<Value> = resp.json().await.unwrap_or_default();
        Ok(rows
            .first()
            .and_then(|r| r.get(col))
            .and_then(|v| v.as_str().map(str::to_string).or_else(|| Some(v.to_string())))
            .unwrap_or_default())
    }
}
