# Netmon Server - Testing Data

## 1. Introduction
This document provides sample JSON payloads and configuration structures for manually testing the Netmon Server API endpoints. It is intended for quality assurance engineers, developers, and administrators who need to simulate agent interactions or verify system behavior.

## 2. API Endpoint Testing Data

### 2.1 Receiving Health Logs (`POST /health-log`)
This endpoint accepts health log entries from remote monitoring agents. It expects a JSON payload matching the `HealthLog` struct.

#### Payload Structure: `HealthLog`
```json
{
  "log_id": "string (unique identifier, e.g., UUID)",
  "timestamp": "string (format: YYYY-MM-DD HH:MM:SS)",
  "actual_response": "string (the raw response or status code)",
  "actual_latency": "string (the measured latency in milliseconds as a string)",
  "response_boolean": "string (true/false indicating if the response met expectations)",
  "latency_boolean": "string (true/false indicating if the latency met expectations)",
  "config_id": "string (the ID of the configuration this log corresponds to)"
}
```

#### Example Payloads:

**Successful Ping Test:**
```json
{
  "log_id": "log-123e4567-e89b-12d3-a456-426614174000",
  "timestamp": "2023-10-27 14:30:00",
  "actual_response": "Reply from 192.168.1.100: bytes=32 time=5ms TTL=64",
  "actual_latency": "5.0",
  "response_boolean": "true",
  "latency_boolean": "true",
  "config_id": "config-core-router"
}
```

**Failed HTTP Request (Timeout):**
```json
{
  "log_id": "log-987f6543-e21b-45c6-b789-123456789012",
  "timestamp": "2023-10-27 14:35:12",
  "actual_response": "Connection Timed Out",
  "actual_latency": "5000.0",
  "response_boolean": "false",
  "latency_boolean": "false",
  "config_id": "config-web-api"
}
```

### 2.2 Creating a Node Configuration (`POST /api/config`)
This endpoint defines a new monitoring configuration or updates an existing one based on the `config_id`. It expects a JSON payload matching the `ConfigPayload` struct.

#### Payload Structure: `ConfigPayload`
```json
{
  "config_id": "string (unique identifier for this configuration)",
  "requested_test": "string (the type of test, e.g., ping, http, tcp)",
  "service_name": "string (a descriptive name for the service)",
  "ip_address": "string (the target IP or hostname)",
  "port": "integer (the target port number)",
  "request": "string (the request payload or path)",
  "expected_response": "string (the expected successful response or status code)",
  "expected_latency": "float (the maximum acceptable latency in milliseconds)"
}
```

#### Example Payloads:

**ICMP Ping Configuration:**
```json
{
  "config_id": "config-core-router",
  "requested_test": "ping",
  "service_name": "Main Office Router",
  "ip_address": "192.168.1.1",
  "port": 0,
  "request": "",
  "expected_response": "Reply from",
  "expected_latency": 20.0
}
```

**HTTP GET Configuration:**
```json
{
  "config_id": "config-patient-portal",
  "requested_test": "http_get",
  "service_name": "Patient Information Portal",
  "ip_address": "portal.hospital.internal",
  "port": 443,
  "request": "/api/health",
  "expected_response": "200 OK",
  "expected_latency": 500.0
}
```

**TCP Port Check Configuration:**
```json
{
  "config_id": "config-database-server",
  "requested_test": "tcp_connect",
  "service_name": "Primary Database",
  "ip_address": "10.0.0.50",
  "port": 5432,
  "request": "",
  "expected_response": "Connected",
  "expected_latency": 50.0
}
```

## 3. Initial Configuration Synchronization (`../net_client/config.json`)
The server attempts to read and synchronize a JSON file on startup. This file contains an array of configuration objects.

#### Structure (`NodeConfig`):
The structure in the JSON file differs slightly from the API payload (e.g., `expected_latency` is a string).

```json
[
  {
    "config_id": "config-ehr-system",
    "requested_test": "http_get",
    "service_name": "EHR Application Server",
    "ip_address": "ehr.hospital.internal",
    "port": 8080,
    "protocol": "http",
    "request": "/status",
    "expected_response": "{\"status\":\"healthy\"}",
    "expected_latency": "200ms"
  },
  {
    "config_id": "config-dicom-server",
    "requested_test": "tcp_connect",
    "service_name": "Radiology DICOM Archive",
    "ip_address": "10.0.1.100",
    "port": 104,
    "protocol": "tcp",
    "request": "",
    "expected_response": "Connected",
    "expected_latency": "50ms"
  }
]
```