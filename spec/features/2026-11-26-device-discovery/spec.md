# Read-only Xiaomi Device Discovery

**Status** Implemented

**Legacy record** 0005. Original status `Completed`.

## Background

The OAuth adapter stores a single account and the native HAP transport can expose a synthetic switch. The next slice needs a locally testable inventory before real devices can be mapped to HAP.

## Goals

- Fetch and normalize home, room and device records for one operator-configured Xiaomi region.
- Preserve device identity and room membership across rename, move, and repeated discovery.
- Distinguish a complete inventory from a partial response or offline provider.

## Non-goals

Real device writes, MQTT, local gateways, LAN transport, MIoT capability inference and HomeKit publication.

## Requirements

Use only the operator's approved read-only provider settings. Refresh credentials through the OAuth owner when necessary. Bound paging, response sizes and retries, omit secrets from errors, and retain the most recent complete inventory on failed refreshes. Treat unassigned rooms and shared devices explicitly. Do not use mutable names or addresses as identifiers.

## Technical Design

Enable inventory with an optional `inventory` block on the Xiaomi OAuth profile. Use an operator-configured regional origin matching the token origin, and an operator-supplied business ID. Read home metadata and paginated room membership, then read the paginated device catalog and request details in bounded batches for missing referenced IDs. Preserve all home/room placements, roomless devices, and directly shared devices. Publish the fully assembled inventory in memory for the currently linked account only. A normal provider failure annotates the last complete snapshot as stale. Unlink and invalid grants remove it. The same OAuth operation guard covers refresh and discovery, with at most one token refresh and one restart of the read flow. Reuse the loopback Host/Origin checks; provide a small browser page and JSON endpoints.

## Acceptance Criteria

Fixtures verify multiple homes, roomless and shared devices, stable IDs across rename and moves, paginated results, and bounded failure recovery. A partial or failed refresh does not delete the last complete inventory. Live provider validation is recorded separately once usable settings are available.

## Test Plan

Use synthetic provider credentials and fixture pages. Cover duplicate records, repeating cursors, request deadlines, stale state, credential refresh and invalidation. Separately validate regional discovery with the operator's test account.

## Acceptance Results

- The local HTTP fixture verifies paginated home memberships and catalogs, duplicate device details, shared homes, directly shared and roomless devices, rename and move, timeouts, response and request limits, and incomplete responses. Partial results leave the previous snapshot intact. A browser smoke test exercised synthetic sign-in, inventory refresh and unlink, showing two homes and four devices before unlink.
- Tests also verify proactive token refresh, one refresh and full restart after an HTTP 401, stale retention after 403/429, invalid-grant cleanup, and the local Host/Origin guard. Windows and WSL Debian each passed 19 service tests and the locked format, lint and release build checks. The interactive demo is excluded from the default test run.
- The [current discovery contract](../../current/device-discovery.md) and [manual test guide](../../../docs/manual-testing.md) describe the implementation. Live Xiaomi account behavior remains unverified and can be tested separately. The native HomeKit bridge still serves only synthetic switches.

## Open Questions

- Which provider permissions and response schema are available for the operator's region?
- Which device identity fields stay stable when devices become shared or change ownership?
