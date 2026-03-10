mod sync_config;

use axum::{
    extract::State,
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres, Row};
use std::net::SocketAddr;
use dotenvy::dotenv;
use sync_config::sync_from_file;
use chrono::NaiveDateTime;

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
            
            // Check permissions for node_configuration (lowercase)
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

            // Check permissions for health_log (lowercase)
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
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Netmon Server listening on {}", addr);
    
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
