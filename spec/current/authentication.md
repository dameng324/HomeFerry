# Xiaomi Account Authorization

HomeFerry connects to one Xiaomi account at a time. The dashboard presents a QR code from Xiaomi's account service and waits for phone approval. The region selected during sign-in determines the cloud gateway. Inventory and device control use the resulting Xiaomi account session and signed MIoT requests.

Open **Connections** in the local dashboard and choose the region configured in Xiaomi Home. Start QR sign-in and approve the request from a phone signed into Xiaomi.

| Local path | Behavior |
| --- | --- |
| `POST /api/miot/auth/qr/start` | Creates a QR challenge for the requested region and sets an HttpOnly browser cookie. |
| `GET /api/miot/auth/qr/image` | Serves a no-store PNG to the browser that initiated the active challenge. |
| `POST /api/miot/auth/qr/poll` | Waits up to eight seconds and reports `authorizing` or `authorized`. HomeFerry keeps the upstream wait open across requests until it receives a result or the QR expires. A missing, expired or unmatched challenge returns `410`. |
| `GET /api/miot/auth/status` | Reports `disconnected`, `authorizing` or `authorized`. |
| `POST /api/miot/auth/refresh` | Renews a saved session. |
| `POST /api/miot/auth/unlink` | Removes local credentials and cancels pending approval. |

A rejected QR approval returns `401`. An additional verification requirement returns `403`, and rate limiting returns `429`. The dashboard displays the reason in the QR sign-in flow. Logs include the upstream step and its numeric status when available. HomeFerry omits QR URLs, raw replies and service tokens from logs.

HomeFerry stores the session and account link in `HOMEFERRY_STATE_DIR/xiaomi-session.redb`. Renewal preserves the account link. An invalid renewal requires another scan. The bridge can renew a session after a read or inventory request is rejected. Unlink leaves provider-side authorization management to Xiaomi. Keep the state directory and its backups private.

## Reauthorization

When automatic renewal is denied or requires verification, HomeFerry removes the expired credential and keeps the link to the previously published accessories. `GET /api/miot/auth/status` reports `reauthorization_required: true` while this link is retained. Scanning with the same account and region reuses that link, device selection and accessory identities. A different account or region receives `422` after QR confirmation. To switch accounts, first explicitly unlink the original connection in the dashboard. Unlink also removes its published accessories from the active bridge.

Management uses the configured Host and requires the corresponding Origin for mutations. If dashboard login is enabled, these routes also require the administrator session token. Provider requests use verified TLS, bounded responses and fixed or validated destinations. [Diagnostics](diagnostics.md)
