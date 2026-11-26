# Read-only Xiaomi Device Discovery

HomeFerry can display the homes, rooms, and devices visible to one Xiaomi account and region. After approving [QR sign-in](authentication.md), open **Devices** and click **Refresh inventory**. Inventory refresh reads device metadata. The [Devices page](dashboard.md#device-controls) uses the snapshot to resolve and control switch and light channels. The [live bridge](xiaomi-homekit.md) uses the same snapshot to publish and control supported devices.

## API and snapshot behavior

| Local path | Behavior |
| --- | --- |
| `GET /api/miot/inventory/view` | Displays the account's latest snapshot and a manual refresh form. |
| `POST /api/miot/inventory/view` | Refreshes the snapshot and redirects on success. On failure it displays the previous snapshot, if any. |
| `GET /api/miot/inventory` | Returns `{ "status", "refreshing", "last_error", "snapshot" }`. |
| `POST /api/miot/inventory/refresh` | Refreshes from the remote read-only endpoints; `204` on success. |

The routes require the configured Host and the exact `Origin` for POSTs. Responses use `Cache-Control: no-store`. Use `Origin: http://<HOMEFERRY_BIND_IP>:<HOMEFERRY_PORT>` for CLI POSTs and omit the port when it is `80`. If dashboard login is enabled, include its Bearer token.

- A snapshot contains `region`, `fetched_at` (Unix seconds), `homes` (including rooms and a shared flag), and `devices`. A device has its provider `id`, display `name`, optional `model`, `spec_type`, `online`, `directly_shared`, and all `locations` (`home_id`, nullable `room_id`). Its ID is stable across metadata changes within the linked account and region. Unknown status is `null`; no-room locations use `room_id: null`. A directly shared device has no home placement. Provider tokens, owner data, IP addresses and Wi-Fi data are not exported.
- Snapshot status is `disconnected`, `empty`, `ready`, or `stale`. Partial pages, provider failure or limits retain the last complete snapshot, which becomes `stale`. A snapshot also becomes `stale` after 15 minutes. If the live HAP bridge is enabled, it refreshes inventory on startup and approximately every three minutes. The inventory snapshot is in memory only and is cleared by restart, local unlink, or a provider invalid grant. The live bridge persists its last announced graph separately.
- A refresh uses one account operation slot (`409` when busy). HomeFerry can renew the account session and restart discovery once after the provider rejects the current credential. It does not auto-retry `403`, `429`, malformed data or timeouts. A `401` may require reauthorization; a `403` usually means the configured account or client lacks access. Check `last_error` for a sanitized reason and send only that reason and the status when reporting a failure.
- Refresh has a 25-second deadline, with at most 32 cloud page requests per pass and one MiB per response. Repeated or missing continuation cursors and unresolved referenced device IDs invalidate the refresh. Limits are 256 homes, 2,048 rooms, 2,500 devices and 12,000 membership entries. They guard the personal deployment, not the cloud provider's quotas.
