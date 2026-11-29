# Native HomeKit IP Bridge

HomeFerry implements an opt-in HAP IP accessory server for [selected Xiaomi devices](xiaomi-homekit.md). The advanced settings also support synthetic switches for lab testing. Synthetic switch state starts off each time the service starts. Software interoperability, iPhone pairing and light control have been exercised on the Windows acceptance instance. [Supported device types](xiaomi-homekit.md) · [HAP services and characteristics](homekit/device-capabilities.md)

## Enable

Set `HOMEFERRY_HAP_ADDRESS` to a private or link-local IPv4 address assigned to the host on a trusted LAN. The live bridge listens on TCP `51826` by default and advertises on the selected interface. Set `HOMEFERRY_HAP_PORT` to use a different TCP port. Use the environment variable in the [Compose file](../../compose.yml) or set it before starting the native executable. The app generates a setup code using OS randomness and saves it in the private HAP database. Supply `HOMEFERRY_HAP_SETUP_CODE` or `HOMEFERRY_HAP_SETUP_CODE_FILE` when you need to use an existing code. A valid explicit code takes precedence over the generated code.

For initial pairing, open the HomeFerry dashboard and use **Connections → Apple Home Bridge → Show pairing QR code**. Scan the code through **Add Accessory** in iPhone Home on the same LAN. The bridge must be unpaired and advertising. The QR setup ID derives from the persisted bridge identifier and matches the mDNS `sh` record. Manual code entry is also available with a known setup code.

## Advanced settings

| Variable | Default | Purpose |
| --- | --- | --- |
| `HOMEFERRY_HAP_ADVERTISE` | `true` | Advertise the bridge over mDNS. Set `false` to permit a loopback address for testing. |
| `HOMEFERRY_HAP_LIVE` | `true` | Expose selected Xiaomi devices. Set `false` for synthetic switch testing. |
| `HOMEFERRY_HAP_SWITCH_NAME` | `HomeFerry switch` | First synthetic switch name, at most 64 bytes without control characters. |
| `HOMEFERRY_HAP_SECOND_SWITCH` | `false` | Include a second synthetic switch. |
| `HOMEFERRY_HAP_SPEC_URL` | Built-in MIoT spec endpoint | Override the live bridge's spec endpoint with an absolute HTTPS URL without credentials, query or fragment. |
| `HOMEFERRY_HAP_SETUP_CODE` | Generated | Override the pairing code with eight digits or `XXX-XX-XXX`. HomeFerry rejects prohibited PINs. |
| `HOMEFERRY_HAP_SETUP_CODE_FILE` | Unset | Compatibility option for an explicit pairing code supplied through a local secret file. Use one explicit code source at a time. |

Set Boolean environment values to `"true"` or `"false"` in Compose. HomeFerry requires `HOMEFERRY_HAP_ADDRESS` for environment-based HAP settings. It skips the HAP listener when neither address nor legacy config is set.

### Legacy JSON configuration

Existing deployments can continue to set `HOMEFERRY_HAP_CONFIG`, which is mutually exclusive with the HAP environment settings except for the code sources. Provide exactly one explicit code source with JSON. An empty JSON object enables synthetic loopback HAP on TCP `51826`. Set `live: true` to expose selected Xiaomi devices.

The example below selects a LAN address and enables mDNS.

```json
{
  "address": "192.168.1.50",
  "port": 51826,
  "advertise": true,
  "switch_name": "Lab switch",
  "second_switch": false
}
```

The listener accepts only a specific loopback, private, or link-local IPv4 address. mDNS requires a nonloopback address, enables the selected interface and advertises `_hap._tcp.local.`. Port `0` is allowed for an ephemeral port. The [dashboard bind address](deployment.md#nas-dashboard-access) is configured separately. Transient Pair-Setup and accessory certification are outside this implementation. Verified `PUT /prepare` establishes a timed write for the current connection. A matching `pid` in `PUT /characteristics` executes once within the requested TTL. A missing, mismatched, expired or used preparation returns `-70410` for every item before any provider write or subscription update. [Timed writes](../features/2026-11-26-homekit-timed-writes/spec.md)

## Regression tests

The Rust workspace suite exercises authenticated HAP requests with an independent controller and synthetic Xiaomi property data. The [upstream test matrix](../features/2026-11-26-upstream-homekit-regression-cases/spec.md) and [community lifecycle cases](../features/2026-11-26-homekit-lifecycle-regressions/spec.md) list the ported scenarios and source revisions.

## Protocol and storage

The [public specification and ADK audit](../features/2026-11-26-light-toggle-hap-audit/spec.md#hap-ip-review) records the verified behavior and remaining compatibility choices. HAP event coalescing is deferred. [Range comparison and decision](../features/2026-11-26-xiaomi-property-event-feasibility/spec.md#temperature-and-light-ranges)

- Bridge accessory `1` publishes HAP Protocol Information and the Version characteristic.
- **Refresh Apple Home** increments the persisted configuration number and republishes mDNS. **Clear pairings** is a separate confirmed action that revokes all HomeKit controller pairings for this bridge and allows QR setup again.

- Pair-Setup provisions an administrator. Pair-Verify upgrades a TCP connection to encrypted HAP access. Unverified characteristic and topology requests are denied with `470` and HAP `-70411`. A paired bridge denies `/identify` with `400` and `-70401`. Only verified administrators can list or edit controller pairings. Removing the last administrator clears the pairing set, which invalidates existing sessions.
- Authenticated controllers can fetch `/accessories`, read and write characteristic values and subscribe to change notifications. Malformed characteristic IDs return HTTP `400` with HAP status `-70410`. A subscription for a known characteristic without the `ev` permission reports `-70406`. Mixed batches report each characteristic's status. The accessory database includes `value: null` for an unavailable readable characteristic. A direct read of that characteristic returns a communication failure. A characteristic request accepts up to 256 reads or subscription entries. Events propagate to subscribed sessions other than the writing connection. Idempotent writes do not emit events. Slow consumers that lag the bounded queue must reconnect and read current state.
- The bridge uses AID `1`, the switch AID `2`, and the optional second switch AID `3`. Both switches have service IID `7` and `On` IID `8`. Rename, address changes and removing the second switch preserve these synthetic IDs. Live devices allocate AIDs starting at `4`.
- 实时桥接的 `/accessories` 最多包含 150 个配件对象，AID `1` 为桥自身。继电器类型变更以新 AID 发布对应回路，旧身份一旦退役即保留为墓碑，共用原配件的其他回路保留原身份。分配记录随 HAP 数据库持久化。拓扑变化更新 `c#`，现有控制器用同一配对重新连接。
- `HOMEFERRY_STATE_DIR/hap.redb` persists the bridge identifier, signing key, generated setup code, controller keys and permissions, and topology revision. A changed switch name, second-switch selection or bridge firmware version bumps the advertised configuration number. Corrupt state fails startup rather than silently re-pairing. Shut down before copying the database for backup. Keep only one active instance of a restored bridge identity.
- Adding, removing or changing an accessory updates the advertised configuration number. Existing verified connections close after a short grace period so controllers can reconnect with their existing pairing and read the updated accessory list.
- Verified HAP connections use TCP keepalive to detect lost peers. An HTTP request with `Connection: close` receives its response before the bridge closes the socket. Valid requests and outgoing events reset the 90-hour inactivity deadline. Closing a connection discards its event subscriptions. A controller can reconnect with its existing pairing and subscribe again without a topology update.
- The server bounds connections, pairing attempts, input sizes, event queues and socket deadlines. Keep the listener off untrusted networks. Recovery from address changes requires updating configuration and restarting. Hardware compatibility, cross-subnet discovery and Docker networking are not established by the loopback suite.
