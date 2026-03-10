# Netmon Server - Training Materials

## 1. Introduction
These training materials are designed for onboarding new members to the IT operations team. They provide practical scenarios and exercises focused on monitoring critical healthcare infrastructure using the Netmon Server.

## 2. Objective
By completing these exercises, technicians will learn how to:
1. Translate a clinical service requirement into a Netmon configuration.
2. Monitor service health using the web dashboard.
3. Use historical logs to diagnose intermittent connectivity issues.
4. Safely manage the lifecycle of a monitored node.

## 3. Scenario 1: Onboarding a New Clinic Server
**Background:** A new satellite clinic ("Northside Family Practice") has just had its primary EHR (Electronic Health Record) server installed. The clinical team needs assurance that the server is online and responding quickly before they begin seeing patients.

**Task:** Configure Netmon to monitor the new server.

1. **Gather Information:**
   * **Service Name:** Northside EHR Gateway
   * **IP Address:** 10.5.20.10
   * **Test Type:** ICMP Ping (`ping`)
   * **Expected Response:** "Reply from"
   * **Latency Requirement:** Responses must be under 30ms to ensure the desktop client doesn't time out during patient intake.

2. **Action:**
   * Open the Netmon Dashboard.
   * Navigate to the **Nodes** tab.
   * Click **Add Node**.
   * Fill in the form:
     * **Config ID:** `northside-ehr-ping`
     * **Service Name:** `Northside EHR Gateway`
     * **Requested Test:** `ping`
     * **IP Address:** `10.5.20.10`
     * **Port:** `0`
     * **Expected Response:** `Reply from`
     * **Expected Latency:** `30`
   * Save the configuration.

3. **Verification:**
   * Switch to the **Overview** tab. Verify the "Unknown" count has increased by one.
   * Wait for the remote agent deployed at the clinic to pick up the new configuration and begin sending logs.
   * Check the **Nodes** tab again to confirm the node status changes from "Unknown" to "Passing".

## 4. Scenario 2: Troubleshooting an Intermittent PACS Outage
**Background:** The Radiology department reported that the main PACS (Picture Archiving and Communication System) server was "slow and occasionally disconnecting" between 2:00 PM and 3:00 PM yesterday. They want to know if it was a network issue or an application problem.

**Task:** Use Netmon logs to investigate the report.

1. **Action:**
   * Open the Netmon Dashboard.
   * Navigate to the **Logs** tab.
   * The logs are ordered chronologically. Since the incident occurred yesterday, you might need to query the database directly if the logs have rolled off the recent 100 entries displayed on the dashboard.

2. **Database Query (Advanced Troubleshooting):**
   * If necessary, connect to the Netmon database using a PostgreSQL client:
     ```sql
     SELECT timestamp, actual_response, actual_latency, response_boolean, latency_boolean
     FROM health_log
     WHERE config_id = 'pacs-main-tcp'
       AND timestamp >= '2023-10-26 14:00:00'
       AND timestamp <= '2023-10-26 15:00:00'
     ORDER BY timestamp ASC;
     ```

3. **Analysis:**
   * Review the returned logs. Look for patterns:
     * **High Latency:** Are the `actual_latency` values spiking significantly above the baseline during that hour? This suggests network congestion or severe server load.
     * **Failed Responses:** Did the `response_boolean` flip to `false`? If the test was a `tcp_connect` on port 104 (DICOM), a failure means the application completely stopped listening, indicating an application crash or reboot rather than just network slowness.

4. **Conclusion:** Report the findings back to the Radiology IT liaison based on the data.

## 5. Scenario 3: Decommissioning Legacy Equipment
**Background:** An old lab results interface engine (Config ID: `lab-interface-legacy`) has finally been migrated to a new platform. The old server is being powered down this afternoon.

**Task:** Remove the node from Netmon to prevent false "Failing" alerts.

1. **Action:**
   * Open the Netmon Dashboard.
   * Navigate to the **Nodes** tab.
   * Locate the row for `lab-interface-legacy`.
   * Click the **Delete** button next to it.
   * Confirm the deletion.

2. **Verification:**
   * Verify the node no longer appears in the list.
   * Understand that this action cascades; all historical health logs for that specific configuration have also been removed from the database to save space.
