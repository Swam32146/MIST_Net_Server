# Netmon Server - Maintenance Manual

## 1. Introduction
This manual provides instructions for building, running, and maintaining the Netmon Server. It is intended for IT operations teams and system administrators responsible for ensuring the ongoing reliability of the monitoring infrastructure.

## 2. Prerequisites
The server is built with the Rust programming language. To compile and run it from the source code, you must have the Rust toolchain installed.

* **Rustup**: The recommended way to install Rust. Provides the `cargo` build tool and package manager.
* **PostgreSQL**: A running instance of the database server.
* **Git**: Used for version control and retrieving the source code.

## 3. Building and Running

### 3.1 Initial Setup
1. Clone the repository:
   ```bash
   git clone <repository_url> net_server
   cd net_server
   ```
2. Create and configure the `.env` file:
   Ensure the file contains the correct `DATABASE_URL` for your environment.
   ```
   DATABASE_URL=postgres://Test:gawkgawk9000@localhost:5432/Netmon
   ```

### 3.2 Compiling the Source Code
Rust uses `cargo` to manage dependencies and build the application.

1. Navigate to the project directory:
   ```bash
   cd net_server
   ```
2. Build the server:
   ```bash
   cargo build --release
   ```
   This command fetches all necessary dependencies defined in `Cargo.toml`, compiles the code, and produces an optimized executable in the `target/release/` directory.

### 3.3 Running the Application
The server can be started using the compiled binary:

```bash
./target/release/net_server
```

Alternatively, during development or testing, you can use `cargo run` to build and execute the code in one step:

```bash
cargo run
```

## 4. Managing Dependencies
The project's dependencies are specified in the `Cargo.toml` file.

* **Adding or Updating Dependencies**: Use the `cargo add` or `cargo update` commands to manage external crates.
* **Security Advisories**: Periodically check for security vulnerabilities using the `cargo audit` tool. Install it with `cargo install cargo-audit` and run `cargo audit` in the project directory.

## 5. Troubleshooting and Diagnostics

### 5.1 Application Logs
The server utilizes `println!` and `eprintln!` macros to output informational messages and errors to the standard output and error streams.

* **Startup Issues**: Check the initial console output for the "Database Permissions Audit" block. This section reports whether the application successfully connected to the database and verified its permissions.
* **Configuration Sync Errors**: If the server fails to read the local `../net_client/config.json` file on startup, it will output a warning: `Warning: Initial config sync failed: <error_message>`. Ensure the file exists and is accessible.
* **Database Errors**: Runtime errors, such as failing to insert a health log or execute a query, will be printed to standard error with the prefix `Database error:` or `Stats query error:`.

### 5.2 Network Connectivity
* **Port Binding**: Ensure the configured listening port (default: 3000) is available and not blocked by a firewall. The startup logs will print: `Netmon Server listening on 127.0.0.1:3000`.
* **Database Connection**: Verify the PostgreSQL database is reachable from the server machine using the credentials in the `.env` file.

## 6. Maintenance Procedures

### 6.1 Database Backups
Regular database backups are crucial for preventing data loss. Utilize standard PostgreSQL backup utilities like `pg_dump`.

```bash
pg_dump -U Test -h localhost Netmon > netmon_backup.sql
```

### 6.2 Log Rotation and Archival
The `health_log` table will grow indefinitely as new health checks are performed. Implement a data retention policy and schedule periodic scripts to archive or delete older log entries to maintain database performance.
