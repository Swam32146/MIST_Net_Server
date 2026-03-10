# Netmon Server - System Manual

## 1. Introduction
The Netmon Server is a Rust-based backend application designed to monitor the health and performance of network nodes and services. It provides a RESTful API for receiving health logs from remote agents, managing node configurations, and serving a web-based dashboard for visualization.

## 2. Architecture Overview
The system is built using the Rust programming language, leveraging several key libraries:
* **`axum`**: A web application framework that routes HTTP requests to the appropriate handler functions.
* **`tokio`**: An asynchronous runtime for Rust, allowing the server to handle multiple concurrent connections efficiently.
* **`sqlx`**: An asynchronous, pure Rust SQL crate used for interacting with the PostgreSQL database.
* **`serde` & `serde_json`**: Used for serializing and deserializing data structures to and from JSON format.
* **`tower-http`**: Provides middleware for CORS (Cross-Origin Resource Sharing) and serving static files (the dashboard).

### High-Level Flow
1. **Startup**: The application reads the `.env` file to retrieve configuration settings, primarily the `DATABASE_URL`.
2. **Database Connection**: It establishes a connection pool to the PostgreSQL database.
3. **Permissions Audit**: A diagnostic check is performed to ensure the connected user has the necessary permissions (`SELECT`, `INSERT`, `UPDATE`) on the required tables.
4. **Initial Configuration Sync**: The server attempts to read a local configuration file (`../net_client/config.json`) and synchronizes it with the database.
5. **Web Server Initialization**: The `axum` router is configured with API endpoints and a fallback route to serve the static frontend files (`static/` directory).
6. **Listening**: The server binds to a local address (e.g., `127.0.0.1:3000`) and begins accepting HTTP requests.

## 3. Database Schema
The server relies on a PostgreSQL database containing two primary tables:

### 3.1 `node_configuration`
This table stores the desired state and testing parameters for each monitored service.

* **`config_id`** (String, Primary Key): A unique identifier for the configuration.
* **`requested_test`** (String): The type of test to perform (e.g., "ping", "http_get").
* **`service_name`** (String): A human-readable name for the service.
* **`ip_address`** (String): The IP address or hostname of the target service.
* **`port`** (Integer): The network port the service listens on.
* **`request`** (String): The specific payload or path used for the test.
* **`expected_response`** (String): The value expected back from a successful test.
* **`expected_latency`** (Numeric/Float): The maximum acceptable response time (e.g., in milliseconds).

### 3.2 `health_log`
This table records the results of individual health checks performed by the monitoring agents.

* **`log_id`** (String, Primary Key): A unique identifier for the log entry.
* **`timestamp`** (Timestamp): The exact time the health check occurred.
* **`actual_response`** (String): The data actually received from the service.
* **`actual_latency`** (Numeric/Float): The measured response time.
* **`response_boolean`** (Boolean): Indicates whether the `actual_response` matched the `expected_response`.
* **`latency_boolean`** (Boolean): Indicates whether the `actual_latency` was within the `expected_latency`.
* **`config_id`** (String, Foreign Key): Links the log to the specific configuration in `node_configuration` that dictated the test.

## 4. Configuration (`.env`)
The server environment is configured via a `.env` file located in the root directory.

### Key Variables
* **`DATABASE_URL`**: The connection string for the PostgreSQL database.
  * **Format**: `postgres://<username>:<password>@<host>:<port>/<database_name>`
  * **Example**: `postgres://Test:gawkgawk9000@localhost:5432/Netmon`

## 5. Security and Access
* **CORS**: The server uses `CorsLayer::permissive()`, allowing cross-origin requests from any domain. In a production environment, this should be restricted to trusted origins.
* **Database Credentials**: The application connects using the credentials specified in the `.env` file. Proper database user management should ensure this user only has the necessary permissions.

## 6. Directory Structure
* `src/main.rs`: The primary entry point containing the web server setup and route handlers.
* `src/sync_config.rs`: Logic for reading configuration from a JSON file and upserting it into the database.
* `static/`: Contains the frontend HTML, CSS, and JavaScript files served by the application.
* `Cargo.toml`: The Rust project manifest detailing dependencies and build instructions.
