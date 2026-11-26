# Current system contracts

These pages describe HomeFerry's implemented behavior and verification boundaries. The [specification guide](../README.md) covers feature approval and how these contracts are updated.

| Area | Contract |
| --- | --- |
| Service | [Overview](overview.md) covers runtime defaults, shutdown, and the liveness endpoint. |
| Deployment | [Deployment](deployment.md) covers Windows, Docker Compose, NAS access, previews, releases and backups. |
| Compatibility | [Compatibility matrix](compatibility.md) covers platforms, network conditions and model-level evidence. |
| Xiaomi account | [Authorization](authentication.md) covers QR sign-in, verification and renewal. |
| Xiaomi inventory | [Discovery](device-discovery.md) covers account and room scoping, snapshots and refresh. |
| Dashboard | [Dashboard](dashboard.md) covers administrator login, browsing, device controls and HTTP routes. |
| Device bridge | [Xiaomi devices in Apple Home](xiaomi-homekit.md) covers selection, mapping, publication and supported behavior. |
| HomeKit | [Native bridge](homekit-bridge.md) covers pairing, mDNS, accessory identities and controller sessions. |
| Diagnostics | [Diagnostics](diagnostics.md) covers log levels, request IDs and safe support excerpts. |
| Verification | [Validation](validation.md) distinguishes automated checks, independent controller tests and live acceptance. |

## Device references

- [Xiaomi MIoT device types](xiaomi/device-capabilities.md) lists model examples, properties, ranges and write routing.
- [HomeKit HAP service types](homekit/device-capabilities.md) lists characteristics, permissions and instance IDs.
