use std::sync::Arc;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use crate::data_source::sqlite_source::SqliteSource;
use crate::data_source::types::{
    AccessMode, ConnectionProfile, ConnectionStatus, DataSourceKind, QueryFilter, QuerySpec,
};
use crate::data_source::DataSource;

use super::auto_builder::build_auto_dashboard;
use super::profile::resolve_profile_for_source;
use super::profile_builder::build_profiled_dashboard;

fn dummy_profile(id: &str, name: &str) -> ConnectionProfile {
    ConnectionProfile {
        id: id.into(),
        name: name.into(),
        kind: DataSourceKind::Sqlite,
        access_mode: AccessMode::ReadOnly,
        source_hint: "sqlite".into(),
        project_path: String::new(),
        env_var_names: Vec::new(),
        host_summary: "local".into(),
        status: ConnectionStatus::Connected,
        last_error: None,
        last_latency_ms: Some(1),
    }
}

fn make_temp_test_dir(tag: &str) -> std::path::PathBuf {
    let nanos = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("elmas_{tag}_{}_{}", std::process::id(), nanos));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[tokio::test]
async fn daloamarket_profile_builds_real_kpis_excluding_test_and_deleted_rows() {
    let dir = make_temp_test_dir("dash_daloa");
    let db_path = dir.join("daloa.sqlite");
    let pool = SqlitePoolOptions::new()
        .connect_with(SqliteConnectOptions::new().filename(&db_path).create_if_missing(true))
        .await
        .expect("pool");

    let ddl = "
        CREATE TABLE users (id INTEGER PRIMARY KEY, created_at TEXT, is_test_user INTEGER, deleted_at TEXT, is_suspect INTEGER, ban_appeal_status TEXT, phone TEXT, password_hash TEXT);
        CREATE TABLE listings (id INTEGER PRIMARY KEY, user_id INTEGER REFERENCES users(id), status TEXT, district TEXT, category TEXT, created_at TEXT, deleted_at TEXT);
        CREATE TABLE orders (id INTEGER PRIMARY KEY, status TEXT, platform_commission REAL, created_at TEXT);
        CREATE TABLE monetization_transactions (id INTEGER PRIMARY KEY, status TEXT, amount REAL, created_at TEXT);
        CREATE TABLE events (id INTEGER PRIMARY KEY, created_at TEXT);
        CREATE TABLE listing_views (id INTEGER PRIMARY KEY);
        CREATE TABLE favorites (id INTEGER PRIMARY KEY);
        CREATE TABLE messages (id INTEGER PRIMARY KEY);
        CREATE TABLE reports (id INTEGER PRIMARY KEY, status TEXT);
    ";
    sqlx::raw_sql(ddl).execute(&pool).await.expect("ddl");

    let seed = "
        INSERT INTO users VALUES (1, datetime('now', '-2 days'), 0, NULL, 1, 'none', '0711223344', 'h1');
        INSERT INTO users VALUES (2, datetime('now', '-1 days'), 1, NULL, 0, 'none', '0799887766', 'h2');
        INSERT INTO users VALUES (3, datetime('now', '-1 days'), 0, datetime('now'), 0, 'pending', '0755443322', 'h3');
        INSERT INTO listings VALUES (10, 1, 'active', 'Lobia', 'Électronique', datetime('now'), NULL);
        INSERT INTO listings VALUES (11, 1, 'sold', 'Commerce', 'Maison', datetime('now'), NULL);
        INSERT INTO orders VALUES (1, 'completed', 2500.0, datetime('now'));
        INSERT INTO monetization_transactions VALUES (1, 'confirmed', 1500.0, datetime('now'));
        INSERT INTO events VALUES (1, datetime('now'));
        INSERT INTO reports VALUES (1, 'open');
    ";
    sqlx::raw_sql(seed).execute(&pool).await.expect("seed");
    pool.close().await;

    let src: Arc<dyn DataSource> = Arc::new(
        SqliteSource::connect("daloa-1".into(), db_path.to_str().unwrap(), AccessMode::ReadOnly)
            .await
            .expect("connect"),
    );
    let schema = src.introspect().await.expect("introspect");
    let conn = dummy_profile("daloa-1", "DaloaMarket");
    let prof = resolve_profile_for_source(&conn, &schema).expect("should match bundled daloamarket");
    let dash = build_profiled_dashboard(&conn, &src, &schema, &prof, 30).await;

    let users_kpi = dash.kpis.iter().find(|k| k.id == "users-total").unwrap();
    assert_eq!(users_kpi.raw_value, 1.0);
    let rev_kpi = dash.kpis.iter().find(|k| k.id == "platform-revenue").unwrap();
    assert_eq!(rev_kpi.formatted_value, "4 000 F");
    let reports_att = dash.attention_items.iter().find(|a| a.id == "open-reports").unwrap();
    assert_eq!(reports_att.count, 1);

    let filtered = src
        .query(&QuerySpec {
            table: "listings".into(),
            search: None,
            filters: vec![QueryFilter {
                column: "user_id".into(),
                op: "eq".into(),
                value: "1".into(),
            }],
            sort_by: None,
            sort_dir: None,
            page: 1,
            page_size: 20,
        })
        .await
        .expect("filtered query");
    assert_eq!(filtered.rows.len(), 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn generic_auto_dashboard_detects_series_status_amount_and_booleans() {
    let dir = make_temp_test_dir("dash_auto");
    let db_path = dir.join("studio.sqlite");
    let pool = SqlitePoolOptions::new()
        .connect_with(SqliteConnectOptions::new().filename(&db_path).create_if_missing(true))
        .await
        .expect("pool");

    let ddl = "
        CREATE TABLE invoices (
            id INTEGER PRIMARY KEY,
            status TEXT,
            total_amount REAL,
            is_paid INTEGER,
            created_at TEXT
        );
    ";
    sqlx::raw_sql(ddl).execute(&pool).await.expect("ddl");
    let seed = "
        INSERT INTO invoices VALUES (1, 'paid', 100.0, 1, datetime('now', '-2 days'));
        INSERT INTO invoices VALUES (2, 'pending', 50.0, 0, datetime('now'));
    ";
    sqlx::raw_sql(seed).execute(&pool).await.expect("seed");
    pool.close().await;

    let src: Arc<dyn DataSource> = Arc::new(
        SqliteSource::connect("auto-1".into(), db_path.to_str().unwrap(), AccessMode::ReadOnly)
            .await
            .expect("connect"),
    );
    let schema = src.introspect().await.expect("introspect");
    let conn = dummy_profile("auto-1", "Facturation Studio");
    assert!(resolve_profile_for_source(&conn, &schema).is_none());

    let dash = build_auto_dashboard(&conn, &src, &schema, 30).await;
    assert_eq!(dash.kpis.len(), 1);
    assert_eq!(dash.kpis[0].raw_value, 2.0);
    assert_eq!(dash.donuts.len(), 1);
    assert_eq!(dash.numeric_widgets.len(), 1);
    assert_eq!(dash.numeric_widgets[0].stats.sum, 150.0);
    assert_eq!(dash.boolean_widgets.len(), 1);
    assert_eq!(dash.boolean_widgets[0].stats.true_count, 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn daloamarket_tab_analytics_cover_finances_feedback_and_orders() {
    use super::tab_analytics::build_project_tab_analytics;

    let dir = make_temp_test_dir("dash_tabs");
    let db_path = dir.join("tabs.sqlite");
    let pool = SqlitePoolOptions::new()
        .connect_with(SqliteConnectOptions::new().filename(&db_path).create_if_missing(true))
        .await
        .expect("pool");

    let ddl = "
        CREATE TABLE users (id INTEGER PRIMARY KEY);
        CREATE TABLE listings (id INTEGER PRIMARY KEY);
        CREATE TABLE orders (id INTEGER PRIMARY KEY, status TEXT, delivery_mode TEXT);
        CREATE TABLE events (id INTEGER PRIMARY KEY);
        CREATE TABLE delivery_persons (id INTEGER PRIMARY KEY, verification_status TEXT);
        CREATE TABLE delivery_assignments (id INTEGER PRIMARY KEY, status TEXT);
        CREATE TABLE escrow_transactions (id INTEGER PRIMARY KEY, status TEXT, amount REAL);
        CREATE TABLE payouts (id INTEGER PRIMARY KEY, status TEXT, amount REAL);
        CREATE TABLE monetization_transactions (id INTEGER PRIMARY KEY, type TEXT, amount REAL);
        CREATE TABLE admin_financial_audit_logs (id INTEGER PRIMARY KEY);
        CREATE TABLE user_feedbacks (id INTEGER PRIMARY KEY, pricing_too_high BOOLEAN, visibility_issue BOOLEAN, slow_response_issue BOOLEAN);
        CREATE TABLE feature_suggestions (id INTEGER PRIMARY KEY);
    ";
    sqlx::raw_sql(ddl).execute(&pool).await.expect("ddl");

    let seed = "
        INSERT INTO orders VALUES (1, 'completed', 'courier');
        INSERT INTO delivery_persons VALUES (1, 'pending');
        INSERT INTO delivery_assignments VALUES (1, 'delivered');
        INSERT INTO escrow_transactions VALUES (1, 'funded', 15000.0);
        INSERT INTO payouts VALUES (1, 'completed', 8000.0);
        INSERT INTO monetization_transactions VALUES (1, 'boost', 2500.0);
        INSERT INTO user_feedbacks VALUES (1, 1, 1, 0);
        INSERT INTO user_feedbacks VALUES (2, 1, 0, 1);
    ";
    sqlx::raw_sql(seed).execute(&pool).await.expect("seed");
    pool.close().await;

    let src: Arc<dyn DataSource> = Arc::new(
        SqliteSource::connect("daloa-tabs".into(), db_path.to_str().unwrap(), AccessMode::ReadOnly)
            .await
            .expect("connect"),
    );
    let schema = src.introspect().await.expect("introspect");
    let conn = dummy_profile("daloa-tabs", "DaloaMarket");
    let prof = resolve_profile_for_source(&conn, &schema).expect("profile");

    let fin = build_project_tab_analytics(&conn, &src, &schema, Some(&prof), "finances").await;
    assert_eq!(fin.kpis[0].formatted_value, "15 000 F");
    assert_eq!(fin.donuts.len(), 2);
    assert_eq!(fin.bar_charts.len(), 1);

    let fb = build_project_tab_analytics(&conn, &src, &schema, Some(&prof), "feedback").await;
    assert_eq!(fb.bar_charts.len(), 1);
    assert_eq!(fb.bar_charts[0].slices[0].label, "pricing_too_high");
    assert_eq!(fb.bar_charts[0].slices[0].value, 2);

    let ord = build_project_tab_analytics(&conn, &src, &schema, Some(&prof), "orders").await;
    assert_eq!(ord.donuts.len(), 2);
    assert_eq!(ord.bar_charts.len(), 1);

    let _ = std::fs::remove_dir_all(&dir);
}
