# Netmon Server - User Reference

## 1. Introduction
This reference manual details the RESTful API endpoints exposed by the Netmon Server. It provides the exact request and response schemas, error handling behavior, and usage guidelines for developers and system integrators.

## 2. API Endpoints

### 2.1 Receiving Health Logs
* **Endpoint**: `POST /health-log`
* **Purpose**: Accepts health check results from remote monitoring agents and persists them to the `health_log` database table.

#### Request Body
Expects a JSON payload adhering to the `HealthLog` structure.

```json
{
  "log_id": "string",
  "timestamp": "string (format: YYYY-MM-DD HH:MM:SS)",
  "actual_response": "string",
  "actual_latency": "string (convertible to float)",
  "response_boolean": "string ('true' or 'false')",
  "latency_boolean": "string ('true' or 'false')",
  "config_id": "string"
}
```

#### Responses
* **Success (200 OK)**:
  * Body: `"Log saved to DB"`
* **Error (500 Internal Server Error)**:
  * Body: `"Error saving to DB"` (e.g., database connection failure or invalid foreign key `config_id`).

### 2.2 Retrieving System Statistics
* **Endpoint**: `GET /api/stats`
* **Purpose**: Returns aggregated health statistics across all monitored services based on their most recent health log entries.

#### Request Body
None.

#### Response
Returns a JSON object containing the total count of configurations and their current status breakdown.

```json
{
  "total": integer,
  "passing": integer,
  "failing": integer,
  "unknown": integer
}
```
* **passing**: Both `response_boolean` and `latency_boolean` are true.
* **failing**: Either `response_boolean` or `latency_boolean` is false.
* **unknown**: The configuration has no associated health logs.

### 2.3 Listing Monitored Services
* **Endpoint**: `GET /api/services`
* **Purpose**: Retrieves all node configurations along with their most recent health check data.

#### Request Body
None.

#### Response
Returns a JSON array of objects, ordered alphabetically by `service_name`. Each object combines data from the `node_configuration` table and the latest matching entry in the `health_log` table.

```json
[
  {
    "config_id": "string",
    "service_name": "string",
    "requested_test": "string",
    "ip_address": "string",
    "port": integer,
    "request": "string",
    "expected_response": "string",
    "expected_latency": float,
    "last_check": "string (format: YYYY-MM-DDTHH:MM:SS) or null",
    "actual_response": "string or null",
    "actual_latency": float or null,
    "response_boolean": boolean or null,
    "latency_boolean": boolean or null
  }
]
```

### 2.4 Retrieving Recent Logs
* **Endpoint**: `GET /api/logs`
* **Purpose**: Retrieves the 100 most recent health log entries across all services, enriched with basic service configuration details.

#### Request Body
None.

#### Response
Returns a JSON array of log objects, ordered by timestamp descending.

```json
[
  {
    "log_id": "string",
    "timestamp": "string (format: YYYY-MM-DDTHH:MM:SS)",
    "actual_response": "string",
    "actual_latency": float,
    "response_boolean": boolean,
    "latency_boolean": boolean,
    "service_name": "string",
    "requested_test": "string"
  }
]
```

### 2.5 Creating or Updating a Configuration
* **Endpoint**: `POST /api/config`
* **Purpose**: Inserts a new monitoring configuration into the `node_configuration` table or updates an existing one if the `config_id` already exists (Upsert).

#### Request Body
Expects a JSON payload adhering to the `ConfigPayload` structure.

```json
{
  "config_id": "string",
  "requested_test": "string",
  "service_name": "string",
  "ip_address": "string",
  "port": integer,
  "request": "string",
  "expected_response": "string",
  "expected_latency": float
}
```

#### Responses
* **Success (200 OK)**:
  * Body: `"Config saved"`
* **Error (500 Internal Server Error)**:
  * Body: `"Error saving config"`

### 2.6 Deleting a Configuration
* **Endpoint**: `DELETE /api/config/:id`
* **Purpose**: Permanently removes a node configuration and all of its associated health log entries from the database.

#### Parameters
* **`id`**: The `config_id` of the configuration to delete, provided in the URL path.

#### Responses
* **Success (200 OK)**:
  * Body: `"Config deleted"`
* **Error (500 Internal Server Error)**:
  * Body: `"Error deleting config"` (e.g., failure to begin transaction or foreign key constraint violation during deletion).
