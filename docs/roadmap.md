# MVP Design and Roadmap

This document describes intended design. The implemented behavior is defined in the [current specs](../specs/current/overview.md).

## System boundaries

```mermaid
flowchart LR
    X[Xiaomi Home] <--> M[MIoT client]
    S[MIoT Spec cache and mapping] --> R[Device registry]
    M <--> R
    R <--> H[HAP bridge]
    H <--> A[Apple Home]
    R --> G[Management API]
    H --> G
    G <--> W[Web UI]
    G --> I[Apple Home Sync client]
```

- Introduce a module when its feature lands. First implement a regional cloud client for a single personal account. Use Xiaomi's official Home Assistant integration as the architectural reference for OAuth, refresh and transport boundaries. Give the registry one command path and one observed-state path. Add gateway and LAN strategies once device coverage and fallback behavior are understood.
- The client owns region, refresh, bounded requests and subscriptions. Merge partial inventory only after tracking paging and per-home completeness. Retain original home, room and device IDs, display names and relationships. Represent unassigned rooms and shared devices explicitly.
- The parser caches versioned Spec URNs and resolves semantic device, service and property roles against declared format, access, units, ranges and enums. Keep local device overrides small and fixture-backed. Unsupported characteristics are omitted rather than inferred from a label. Retain SIID/PIID/AIID bindings at the MIoT edge.
- Keep the model centered on devices, typed capabilities, online state and observed values with freshness. Derive candidate source keys from provider, account/region namespace and device ID. Validate shared-device and reauthorization stability before finalizing the key. Exclude room, display name and network address from identity.
- Apply HomeKit writes as validated intents with deadlines. Accept MIoT reports as observations and publish changed values to HomeKit without invoking the write path. Reconcile after reconnect and distinguish offline, stale and write-rejected states. Bound polling and queue sizes. Avoid automatically retrying ambiguous non-idempotent actions.
- Implement the HAP accessory server in HomeFerry. Reference `hap-rs` for the accessory graph and `homecore-hap` for pairing, session bounds and storage. Use maintained crypto and mDNS libraries. Persist the bridge's long-term identity and controller pairings separately from device state. Reserve AID 1 for the bridge. Allocate and persist AIDs and IIDs from stable semantic keys, with tombstones to avoid reassignment. Commit identity changes before publishing a rebuilt graph. Keep the HAP configuration version consistent with graph changes and mDNS advertisements. Test upgrade, restore, corruption and crash behavior before shipping.
- Prefer `redb` for the first identity-store design. It offers transactions in an embedded Rust library. Evaluate crash recovery, migrations and volume ownership with the actual storage feature. Compare bundled SQLite if relational queries or tooling become material. Evaluate protected storage for secrets separately from identity mappings.
- Separate the management listener from HAP discovery and transport. Introduce authenticated access and secure transport before allowing remote management. Keep the Web UI in React/TypeScript/Vite/Tailwind and embed its build output when introduced. For the future Apple Home Sync client, design an authenticated versioned mapping endpoint with stable HomeFerry handles and home/room/display metadata. Validate which HomeKit Framework identifiers the client can safely correlate on real devices.

## Delivery order

| Stage | Slice and exit gate |
| --- | --- |
| 1. Bootstrap | Reproducible build, local liveness and HAP feasibility probe. |
| 2. Personal Xiaomi connectivity | Implement OAuth and refresh with synthetic fixtures. Follow with read-only discovery and MIoT Spec parsing. Validate one region and account with the operator's available client settings, then test a property round trip and bounded subscription recovery. |
| 3. HAP vertical slice | Implement the HomeFerry accessory server alongside the Xiaomi work. Prove discovery, pairing, read/write, events and stable identity with a synthetic switch and an Apple controller. Then connect one Xiaomi switch. Extend to outlets, lights, temperature and humidity after the two-way path works. |
| 4. Management and deployment | Add authenticated onboarding, bridge selection, backup/restore and an embedded UI. Test Docker builds, persistent volume permissions, mDNS addresses and controller reachability on supported host platforms. |
| 5. Coverage and sync | Add capability-driven mappings for fans, air conditioners, curtains, purifiers, humidifiers and more sensors. Evaluate gateway/LAN transport and the sync data interface. |

Matter, additional ecosystems, cameras and the Apple Home Sync application are separate features.

## Hardware acceptance

- Use an authorized Xiaomi test account and selected region. Verify owned/shared and multi-page inventories, room moves, name changes, token revocation, offline recovery, and read/write/event semantics on each MVP device class. Exercise gateway firmware and supported LAN hardware in their respective features.
- Use a current iPhone with Apple Home and test Home Hub behavior separately. Check manual or QR pairing, encrypted reconnect, commands, event subscriptions, restart, address change, rename, topology changes and upgrade. Verify automations and room assignments stay attached to existing accessories.
- Test native LAN discovery and Linux Docker separately. Check UDP multicast, advertised IP and TCP reachability across host, container and controller. Docker Desktop and VLAN topologies require separate evidence.
