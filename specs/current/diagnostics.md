# Local Diagnostics

HomeFerry writes application logs to the console and to `HOMEFERRY_STATE_DIR/logs/homeferry.YYYY-MM-DD.log` (by default, `data/logs/` next to the working directory). Files roll at UTC midnight and up to seven daily files are retained. The state directory must be private. On Windows, place it under the service account's user directory or pre-create it with an appropriate ACL. Do not expose it through a web server or commit it.

The default log level is `info`. Use `RUST_LOG=homeferry=debug` for extra diagnostics; third-party request logging stays disabled. The file writer has a bounded buffer and can drop log lines under saturation rather than stall the service. Failure to initialize the log directory or writer stops startup.

Management operations carry an `X-HomeFerry-Request-Id` response header. The dashboard displays the diagnostic ID after an operation failure. Logs correlated to that operation report sanitized status, duration and provider failure stage. Inventory refresh, command acknowledgements, HAP setup and topology publication also log outcomes. The service does not log request bodies, raw or callback URLs, cookies, authorization codes, tokens, setup codes, device IDs or device names.

Keep the log file or copy just the few lines around the problem, including the UTC timestamp and request ID. Always review the excerpt before sharing it. Share only the relevant log excerpt. Keep state databases, configurations and pairing codes private. No data is sent to a logging service.
