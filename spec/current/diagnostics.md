# Local Diagnostics

HomeFerry writes application logs to the console and to `HOMEFERRY_STATE_DIR/logs/homeferry.YYYY-MM-DD.log` (by default, `data/logs/` next to the working directory). Files roll at UTC midnight and up to seven daily files are retained. The state directory must be private. On Windows, place it under the service account's user directory or pre-create it with an appropriate ACL. Do not expose it through a web server or commit it.

The default log level is `info`. Use `RUST_LOG=homeferry=debug` for extra diagnostics; third-party request logging stays disabled. The file writer has a bounded buffer and can drop log lines under saturation rather than stall the service. Failure to initialize the log directory or writer stops startup.

Management operations carry an `X-HomeFerry-Request-Id` response header. The dashboard displays the diagnostic ID after an operation failure. Logs correlated to that operation report sanitized status, duration and provider failure stage. Inventory refresh, command acknowledgements, HAP setup and topology publication also log outcomes. Provider failures and command acknowledgements are logged. HomeKit value-write logs identify the public HAP service and characteristic types and report the HAP status. The process-local session number correlates those entries with reads and subscription batches. Each batch logs at most 16 individual writes. Debug logs record timed write preparation, rejection and whether each batch used a timed write. They also classify unsupported routes in verified sessions. HomeKit thermostat logs also record whether the request included mode or setpoint, the number of planned and acknowledged provider writes, and any failure status. The service does not log request bodies, raw or callback URLs, cookies, authorization codes, tokens, setup codes, device IDs or device names.

## Dashboard summary

The overview shows separate Xiaomi authorization, inventory and Apple Home status. Inventory shows the last successful snapshot time when available, identifies failed or stale refreshes and points to the device page. For a paired bridge the summary distinguishes an unread catalog revision from a read observed during this process. Xiaomi QR errors give guidance for refusal, expiry, verification and rate limiting.

Failed tracked requests include the operation and UTC failure time in response headers. The dashboard can copy a plain-text excerpt containing only the request ID, operation, HTTP status, time and service version. When automatic clipboard access is unavailable, it offers selectable text.
