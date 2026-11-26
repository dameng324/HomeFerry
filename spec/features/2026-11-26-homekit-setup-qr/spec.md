# HomeKit Setup QR Code

**Status** Implemented

**Legacy record** 0011. Original status `Completed`.

## Background and requirements

HomeFerry supports manual HomeKit pairing on a trusted LAN. Show a scannable code in the Connections dashboard for an unpaired advertised bridge. Use the configured PIN for the existing Pair-Setup exchange. Keep the bridge name, identifier and stored controller pairings while upgrading.

## Technical design

Render an IP bridge `X-HM://` payload as a PNG on the server. Derive a stable four-character setup ID from the existing persisted bridge identity. Advertise the matching HAP setup hash (`sh`) on `_hap._tcp.local.`. Require the exact local Host and Origin for the POST that returns the image. Apply no-store caching to the response and keep the payload and PIN out of logs and status responses. Hide the image when the bridge becomes paired. Keep manual code entry available.

## Acceptance and tests

Decode the served PNG with an independent QR decoder and check that the payload matches the HAP category, transport, setup ID and PIN. Pair an independent HomeKit controller using the decoded code and verify that image requests stop succeeding after pairing. Check that the bridge keeps its identity and setup hash after restart.

The Windows suite passed these checks. A separate Windows release instance with fresh state served the image and advertised a matching setup hash on the LAN. Physical camera scanning requires an iPhone.
