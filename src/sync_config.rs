use sqlx::{Pool, Postgres};
use serde::{Deserialize, Serialize};
use std::fs;
use anyhow::Result;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NodeConfig {
    pub config_id: String,
    pub requested_test: String,
    pub service_name: String,
    pub ip_address: String,
    pub port: i32, // Consistent with DB INTEGER
    pub protocol: String,
    pub request: String,
    pub expected_response: String,
    pub expected_latency: String, // String in JSON like "20ms"
}

pub async fn sync_from_file(pool: &Pool<Postgres>, file_path: &str) -> Result<()> {
    println!("Syncing configuration from {} to database...", file_path);
    
    let content = fs::read_to_string(file_path)?;
    let configs: Vec<NodeConfig> = serde_json::from_str(&content)?;

    for config in configs {
        // Parse "20ms" to 20.0 for NUMERIC column
        let latency_val: f64 = config.expected_latency
            .trim_end_matches("ms")
            .parse()
            .unwrap_or(0.0);

        let query = "
            INSERT INTO node_configuration (
                config_id, requested_test, service_name, ip_address, 
                port, request, expected_response, expected_latency
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (config_id) DO UPDATE SET
                requested_test = EXCLUDED.requested_test,
                service_name = EXCLUDED.service_name,
                ip_address = EXCLUDED.ip_address,
                port = EXCLUDED.port,
                request = EXCLUDED.request,
                expected_response = EXCLUDED.expected_response,
                expected_latency = EXCLUDED.expected_latency
        ";

        sqlx::query(query)
            .bind(&config.config_id)
            .bind(&config.requested_test)
            .bind(&config.service_name)
            .bind(&config.ip_address)
            .bind(config.port)
            .bind(&config.request)
            .bind(&config.expected_response)
            .bind(latency_val)
            .execute(pool)
            .await?;
            
        println!("Synced config: {}", config.config_id);
    }

    Ok(())
}
