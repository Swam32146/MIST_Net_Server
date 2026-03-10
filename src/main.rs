mod sync_config;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres, Row};
use std::net::SocketAddr;
use dotenvy::dotenv;
use sync_config::sync_from_file;
use chrono::NaiveDateTime;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

#[derive(Debug, Serialize, Deserialize)]
struct HealthLog {
    log_id: String,
    timestamp: String,
    actual_response: String,
    actual_latency: String,
    response_boolean: String,
    latency_boolean: String,
    config_id: String,
}

#[derive(Clone)]
struct AppState {
    pool: Pool<Postgres>,
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    // --- TROUBLESHOOTING: Permissions Audit ---
    println!("--- Database Permissions Audit ---");
    match sqlx::query("SELECT current_user, current_database()").fetch_one(&pool).await {
        Ok(row) => {
            let user: String = row.get(0);
            let db: String = row.get(1);
            println!("Connected as User: '{}' to Database: '{}'", user, db);

            let perm_query = "
                SELECT
                    has_table_privilege(current_user, 'node_configuration', 'SELECT') as can_select,
                    has_table_privilege(current_user, 'node_configuration', 'INSERT') as can_insert,
                    has_table_privilege(current_user, 'node_configuration', 'UPDATE') as can_update
            ";
            match sqlx::query(perm_query).fetch_one(&pool).await {
                Ok(perm_row) => {
                    let s: bool = perm_row.get("can_select");
                    let i: bool = perm_row.get("can_insert");
                    let u: bool = perm_row.get("can_update");
                    println!("Permissions on 'node_configuration': SELECT: {}, INSERT: {}, UPDATE: {}", s, i, u);
                },
                Err(e) => println!("Error checking node_configuration permissions: {}", e),
            }

            let log_perm_query = "SELECT has_table_privilege(current_user, 'health_log', 'INSERT') as can_insert";
            match sqlx::query(log_perm_query).fetch_one(&pool).await {
                Ok(log_row) => {
                    let i: bool = log_row.get("can_insert");
                    println!("Permissions on 'health_log': INSERT: {}", i);
                },
                Err(e) => println!("Error checking health_log permissions: {}", e),
            }
        },
        Err(e) => eprintln!("Failed to run audit query: {}", e),
    }
    println!("---------------------------------\n");

    if let Err(e) = sync_from_file(&pool, "../net_client/config.json").await {
        eprintln!("Warning: Initial config sync failed: {}", e);
    }

    let state = AppState { pool };
    let app = Router::new()
        .route("/health-log", post(receive_log))
        .route("/api/stats", get(get_stats))
        .route("/api/services", get(get_services))
        .route("/api/logs", get(get_logs))
        .route("/api/config", post(create_config))
        .route("/api/config/:id", delete(delete_config))
        .fallback_service(ServeDir::new("static"))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Netmon Server listening on {}", addr);
    println!("Dashboard: http://{}/", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn receive_log(
    State(state): State<AppState>,
    Json(payload): Json<HealthLog>,
) -> &'static str {
    println!("Received health log from config_id: {}", payload.config_id);

    let ts = NaiveDateTime::parse_from_str(&payload.timestamp, "%Y-%m-%d %H:%M:%S").ok();
    let latency: f64 = payload.actual_latency.parse().unwrap_or(0.0);
    let resp_bool: bool = payload.response_boolean.to_lowercase() == "true";
    let lat_bool: bool = payload.latency_boolean.to_lowercase() == "true";

    let query = "
        INSERT INTO health_log (
            log_id, timestamp, actual_response, actual_latency,
            response_boolean, latency_boolean, config_id
        ) VALUES ($1, $2, $3, $4, $5, $6, $7)
    ";

    let result = sqlx::query(query)
        .bind(&payload.log_id)
        .bind(ts)
        .bind(&payload.actual_response)
        .bind(latency)
        .bind(resp_bool)
        .bind(lat_bool)
        .bind(&payload.config_id)
        .execute(&state.pool)
        .await;

    match result {
        Ok(_) => "Log saved to DB",
        Err(e) => {
            eprintln!("Database error: {}", e);
            "Error saving to DB"
        }
    }
}

async fn get_stats(State(state): State<AppState>) -> Json<serde_json::Value> {
    let sql = "
        SELECT
            COUNT(*)::bigint as total,
            SUM(CASE WHEN h.response_boolean = true AND h.latency_boolean = true THEN 1 ELSE 0 END)::bigint as passing,
            SUM(CASE WHEN (h.response_boolean = false OR h.latency_boolean = false) AND h.config_id IS NOT NULL THEN 1 ELSE 0 END)::bigint as failing,
            SUM(CASE WHEN h.config_id IS NULL THEN 1 ELSE 0 END)::bigint as unknown
        FROM node_configuration nc
        LEFT JOIN LATERAL (
            SELECT config_id, response_boolean, latency_boolean
            FROM health_log
            WHERE config_id = nc.config_id
            ORDER BY timestamp DESC
            LIMIT 1
        ) h ON true
    ";

    match sqlx::query(sql).fetch_one(&state.pool).await {
        Ok(row) => {
            let total: i64 = row.try_get("total").unwrap_or(0);
            let passing: i64 = row.try_get("passing").unwrap_or(0);
            let failing: i64 = row.try_get("failing").unwrap_or(0);
            let unknown: i64 = row.try_get("unknown").unwrap_or(0);
            Json(serde_json::json!({
                "total": total,
                "passing": passing,
                "failing": failing,
                "unknown": unknown
            }))
        }
        Err(e) => {
            eprintln!("Stats query error: {}", e);
            Json(serde_json::json!({ "total": 0, "passing": 0, "failing": 0, "unknown": 0 }))
        }
    }
}

async fn get_services(State(state): State<AppState>) -> Json<serde_json::Value> {
    let sql = "
        SELECT
            nc.config_id,
            nc.service_name,
            nc.requested_test,
            nc.ip_address,
            nc.port,
            nc.request,
            nc.expected_response,
            nc.expected_latency::float8 as expected_latency,
            h.timestamp as last_check,
            h.actual_response as last_response,
            h.actual_latency::float8 as last_latency,
            h.response_boolean,
            h.latency_boolean
        FROM node_configuration nc
        LEFT JOIN LATERAL (
            SELECT timestamp, actual_response, actual_latency, response_boolean, latency_boolean
            FROM health_log
            WHERE config_id = nc.config_id
            ORDER BY timestamp DESC
            LIMIT 1
        ) h ON true
        ORDER BY nc.service_name
    ";

    match sqlx::query(sql).fetch_all(&state.pool).await {
        Ok(rows) => {
            let services: Vec<serde_json::Value> = rows.iter().map(|row| {
                let last_check: Option<String> = row.try_get::<NaiveDateTime, _>("last_check")
                    .ok()
                    .map(|t| t.format("%Y-%m-%dT%H:%M:%S").to_string());
                serde_json::json!({
                    "config_id":         row.try_get::<String, _>("config_id").unwrap_or_default(),
                    "service_name":      row.try_get::<String, _>("service_name").unwrap_or_default(),
                    "requested_test":    row.try_get::<String, _>("requested_test").unwrap_or_default(),
                    "ip_address":        row.try_get::<String, _>("ip_address").unwrap_or_default(),
                    "port":              row.try_get::<i32, _>("port").unwrap_or_default(),
                    "request":           row.try_get::<String, _>("request").unwrap_or_default(),
                    "expected_response": row.try_get::<String, _>("expected_response").unwrap_or_default(),
                    "expected_latency":  row.try_get::<f64, _>("expected_latency").unwrap_or(0.0),
                    "last_check":        last_check,
                    "actual_response":   row.try_get::<String, _>("last_response").ok(),
                    "actual_latency":    row.try_get::<f64, _>("last_latency").ok(),
                    "response_boolean":  row.try_get::<bool, _>("response_boolean").ok(),
                    "latency_boolean":   row.try_get::<bool, _>("latency_boolean").ok(),
                })
            }).collect();
            Json(serde_json::Value::Array(services))
        }
        Err(e) => {
            eprintln!("Services query error: {}", e);
            Json(serde_json::Value::Array(vec![]))
        }
    }
}

async fn get_logs(State(state): State<AppState>) -> Json<serde_json::Value> {
    let sql = "
        SELECT
            hl.log_id,
            hl.timestamp,
            hl.actual_response,
            hl.actual_latency::float8 as actual_latency,
            hl.response_boolean,
            hl.latency_boolean,
            nc.service_name,
            nc.requested_test
        FROM health_log hl
        JOIN node_configuration nc ON hl.config_id = nc.config_id
        ORDER BY hl.timestamp DESC
        LIMIT 100
    ";

    match sqlx::query(sql).fetch_all(&state.pool).await {
        Ok(rows) => {
            let logs: Vec<serde_json::Value> = rows.iter().map(|row| {
                let ts_str = row.try_get::<NaiveDateTime, _>("timestamp")
                    .map(|t| t.format("%Y-%m-%dT%H:%M:%S").to_string())
                    .unwrap_or_default();
                serde_json::json!({
                    "log_id":           row.try_get::<String, _>("log_id").unwrap_or_default(),
                    "timestamp":        ts_str,
                    "actual_response":  row.try_get::<String, _>("actual_response").unwrap_or_default(),
                    "actual_latency":   row.try_get::<f64, _>("actual_latency").unwrap_or(0.0),
                    "response_boolean": row.try_get::<bool, _>("response_boolean").unwrap_or(false),
                    "latency_boolean":  row.try_get::<bool, _>("latency_boolean").unwrap_or(false),
                    "service_name":     row.try_get::<String, _>("service_name").unwrap_or_default(),
                    "requested_test":   row.try_get::<String, _>("requested_test").unwrap_or_default(),
                })
            }).collect();
            Json(serde_json::Value::Array(logs))
        }
        Err(e) => {
            eprintln!("Logs query error: {}", e);
            Json(serde_json::Value::Array(vec![]))
        }
    }
}

#[derive(Debug, Deserialize)]
struct ConfigPayload {
    config_id: String,
    requested_test: String,
    service_name: String,
    ip_address: String,
    port: i32,
    request: String,
    expected_response: String,
    expected_latency: f64,
}

async fn create_config(
    State(state): State<AppState>,
    Json(payload): Json<ConfigPayload>,
) -> (StatusCode, &'static str) {
    let sql = "
        INSERT INTO node_configuration (
            config_id, requested_test, service_name, ip_address,
            port, request, expected_response, expected_latency
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        ON CONFLICT (config_id) DO UPDATE SET
            requested_test    = EXCLUDED.requested_test,
            service_name      = EXCLUDED.service_name,
            ip_address        = EXCLUDED.ip_address,
            port              = EXCLUDED.port,
            request           = EXCLUDED.request,
            expected_response = EXCLUDED.expected_response,
            expected_latency  = EXCLUDED.expected_latency
    ";

    match sqlx::query(sql)
        .bind(&payload.config_id)
        .bind(&payload.requested_test)
        .bind(&payload.service_name)
        .bind(&payload.ip_address)
        .bind(payload.port)
        .bind(&payload.request)
        .bind(&payload.expected_response)
        .bind(payload.expected_latency)
        .execute(&state.pool)
        .await
    {
        Ok(_) => (StatusCode::OK, "Config saved"),
        Err(e) => {
            eprintln!("Config insert error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Error saving config")
        }
    }
}

async fn delete_config(
    State(state): State<AppState>,
    Path(config_id): Path<String>,
) -> (StatusCode, &'static str) {
    let mut tx = match state.pool.begin().await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Failed to begin transaction: {}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, "Error deleting config");
        }
    };

    // Remove associated health logs first to satisfy the foreign key constraint
    if let Err(e) = sqlx::query("DELETE FROM health_log WHERE config_id = $1")
        .bind(&config_id)
        .execute(&mut *tx)
        .await
    {
        eprintln!("Failed to delete health logs for {}: {}", config_id, e);
        return (StatusCode::INTERNAL_SERVER_ERROR, "Error deleting config");
    }

    if let Err(e) = sqlx::query("DELETE FROM node_configuration WHERE config_id = $1")
        .bind(&config_id)
        .execute(&mut *tx)
        .await
    {
        eprintln!("Failed to delete config {}: {}", config_id, e);
        return (StatusCode::INTERNAL_SERVER_ERROR, "Error deleting config");
    }

    match tx.commit().await {
        Ok(_) => (StatusCode::OK, "Config deleted"),
        Err(e) => {
            eprintln!("Failed to commit delete for {}: {}", config_id, e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Error deleting config")
        }
    }
}
