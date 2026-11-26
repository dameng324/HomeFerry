# HomeFerry Service

HomeFerry runs one Tokio process with an Axum HTTP listener and Tracing logs. With no optional settings it provides liveness and the unconfigured [Web dashboard](dashboard.md) when its frontend is embedded. It can also run [Xiaomi account authorization](authentication.md), [read-only Xiaomi inventory](device-discovery.md), and the [native HomeKit bridge](homekit-bridge.md) for synthetic or selected Xiaomi devices. The service does not require Node.js, Python or an external database.

## Device integration references

- [Xiaomi MIoT device type index](xiaomi/device-capabilities.md) links to each type's model properties, ranges, enum values and command routing.
- [HomeKit HAP service type index](homekit/device-capabilities.md) links to each service's characteristic metadata, instance IDs and integration checks.

## Development hooks

Run `lefthook install` once per clone. When a commit includes staged changes, the installed pre-commit hook checks both the service manifest and `experiments/hap-probe/Cargo.toml` with `cargo fmt --all -- --check`. Lefthook checks the working tree and temporarily hides unstaged edits to partially staged files. Run `lefthook run pre-commit --force` to check both packages without staging files.

## Runtime behavior

| Setting | Contract |
| --- | --- |
| `HOMEFERRY_BIND_IP` | Defaults to `127.0.0.1`. A specific private or link-local IPv4 address requires administrator login. |
| `HOMEFERRY_ADMIN_USER` and `HOMEFERRY_ADMIN_PASSWORD` | Enable dashboard login when both are set. [NAS dashboard access](deployment.md#nas-dashboard-access) |
| `HOMEFERRY_PORT` | Defaults to `8080` when unset. An explicit value must consist of decimal digits and parse to a port from `1` to `65535`. |
| `RUST_LOG` | Tracing filter. Missing or invalid filters fall back to `info`. The [rolling file log](diagnostics.md) is always limited to HomeFerry application events. |
| Shutdown | Ctrl+C on Windows and Unix, or SIGTERM on Unix. Axum stops accepting new connections and drains existing requests. |

Invalid settings and bind failures terminate startup with a readable error on standard error and a nonzero exit code. Bind errors identify the listener and target IP and port. Validation errors identify the relevant setting without echoing its raw value. Set `HOMEFERRY_HAP_ADDRESS` to enable the live LAN bridge and `HOMEFERRY_HAP_PORT` to override its default port. The [HomeKit settings](homekit-bridge.md#advanced-settings) list the remaining environment options and legacy JSON compatibility. `HOMEFERRY_STATE_DIR` defaults to `data`; the service writes diagnostics there even with optional features disabled. On Unix, state directories and files must restrict access to the owning user. On Windows, provision the state location with a private ACL for the service account before first use. Backups inherit the same sensitivity as the source data.

## HTTP contract

`GET /healthz` returns HTTP `200 OK`, `Content-Type: application/json`, and `{"status":"ok"}`. `HEAD /healthz` returns the same status with an empty body. Other methods on the route return `405`, and unrecognized paths return `404`.

The endpoint requires a session token when administrator login is enabled and is public in the default loopback setup. It reports only process liveness. It does not report provider status or HAP readiness. The inventory reports device metadata and membership. Device control is available only through the separately enabled [Xiaomi-to-HomeKit bridge](xiaomi-homekit.md). The separate HAP experiment does not start with the service.
