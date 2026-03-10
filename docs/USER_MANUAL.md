# Netmon Server - User Manual

## 1. Introduction
Welcome to the Netmon User Manual. This guide is designed for IT professionals and administrators who rely on the Netmon system to monitor the health, availability, and performance of critical network infrastructure and services.

## 2. Accessing the System
Netmon provides a web-based dashboard for real-time monitoring and configuration management.

1. Ensure the Netmon Server is running.
2. Open a modern web browser (e.g., Chrome, Firefox, Edge).
3. Navigate to the server's address. By default, this is `http://127.0.0.1:3000/`. If the server is deployed on a remote machine, replace `127.0.0.1` with the server's IP address or hostname.

## 3. Navigating the Dashboard
The Netmon dashboard is divided into three primary sections: Overview, Nodes, and Logs. You can switch between these views using the navigation buttons in the top header.

### 3.1 Overview Tab
The Overview tab provides a high-level summary of your network's health. It displays key metrics calculated from the most recent health checks for all configured nodes.

* **Total Services**: The total number of node configurations currently managed by the system.
* **Passing**: The number of services whose last health check successfully met both the expected response and the expected latency criteria.
* **Failing**: The number of services whose last health check failed either the response validation or the latency threshold.
* **Unknown**: The number of configured services that have not yet reported a health check result.

### 3.2 Nodes Tab
The Nodes tab is the primary interface for managing and viewing the detailed status of individual services.

#### Viewing Node Status
This view lists all configured services, organized by `service_name`. For each node, you can see:
* The target IP address and port.
* The type of test being performed (e.g., ping, http_get).
* The expected response and maximum acceptable latency.
* The timestamp of the last health check.
* The actual response received and measured latency from the last check.
* The overall health status (Passing or Failing), visually indicated.

#### Managing Configurations
You can add new services to monitor or remove existing ones from this tab.

* **Adding a Node**:
    1. Click the "Add Node" button (usually located near the top of the node list).
    2. Fill out the required configuration details:
        * **Config ID**: A unique identifier for the service (e.g., `core-router-01`).
        * **Service Name**: A descriptive name (e.g., "Main Office Gateway").
        * **Requested Test**: The type of check to perform.
        * **IP Address**: The target's network address.
        * **Port**: The network port (use 0 for ICMP/Ping tests).
        * **Request Payload**: Any specific data needed for the test (e.g., an HTTP path).
        * **Expected Response**: The exact string expected upon success (e.g., "200 OK").
        * **Expected Latency**: The maximum allowed response time in milliseconds.
    3. Save the configuration. The server will immediately begin expecting health logs for this new node.

* **Removing a Node**:
    1. Locate the service you wish to stop monitoring in the node list.
    2. Click the "Delete" button associated with that service.
    3. Confirm the deletion. This will permanently remove the configuration and all associated historical health logs from the database.

### 3.3 Logs Tab
The Logs tab provides a historical record of recent health checks. This is crucial for diagnosing intermittent issues or tracing the timeline of an outage.

* The view displays the 100 most recent health log entries across all configured services.
* Each entry shows the exact timestamp, the service name, the actual response received, the measured latency, and whether the check passed or failed its specific criteria.
* This tab is automatically updated as new logs are received by the server.

## 4. Best Practices for Monitoring
* **Descriptive Names**: Use clear and consistent naming conventions for `Service Name` and `Config ID` to make identifying failing components easier during an incident.
* **Realistic Latency Thresholds**: Set `Expected Latency` values based on historical baselines rather than arbitrary numbers to avoid false positive alerts.
* **Regular Review**: Periodically review the Overview tab to ensure the number of "Unknown" services is zero, indicating that all deployed monitoring agents are successfully reporting data back to the central server.
