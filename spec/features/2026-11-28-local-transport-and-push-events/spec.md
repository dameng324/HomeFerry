# Local LAN control and push event transport

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review.

## Problem and scope

HomeFerry currently relies on regional Xiaomi cloud HTTP requests and 5-second property polling ([Xiaomi-to-HomeKit bridge](../../current/xiaomi-homekit.md#commands-and-state)). While simple and reliable for basic switches and climate readouts, cloud-only polling has two major limitations for HomeKit users:
1. **Latency and stateless triggers**: Motion, contact, and occupancy sensors can lag by up to 5 seconds, and wireless/scene buttons (`StatelessProgrammableSwitch`) cannot be bridged reliably because momentary button-press events are missed by periodic polling.
2. **Internet dependency**: Commands and state updates stop working during WAN outages even when the bridge and Xiaomi devices sit on the same LAN.

This feature explores and defines an incremental path to provider event subscriptions and local LAN/gateway transport, building on earlier [property event feasibility notes](../2026-11-26-xiaomi-property-event-feasibility/spec.md) and [the roadmap](../../../docs/roadmap.md). Modifying the personal QR OAuth flow or bundling restricted third-party integration code is out of scope. [Authentication](../../current/authentication.md)

## Requirements

1. **Event-driven property updates**:
   - Investigate and implement a sanctioned, verified subscription mechanism (within the licensing and authorization rules in `AGENTS.md`) to receive near-real-time property changes and device events from Xiaomi Home without relying solely on 5-second polling.
   - Route incoming push observations through the existing single observation path so HomeKit notifications fire promptly without re-triggering provider writes, while keeping bounded polling as a reconciliation fallback after reconnects.
2. **Stateless programmable switch support**:
   - Once reliable event delivery is verified, add HomeKit `StatelessProgrammableSwitch` (`89`) projection for supported Xiaomi wireless/scene buttons (single press, double press, long press) backed by public MIoT event specifications and fixture tests.
3. **Optional LAN / local gateway transport**:
   - Design an explicit transport strategy per device (`cloud`, `lan`, or `auto` with cloud fallback) for hardware that supports documented local MIoT/gateway communication on the LAN, keeping local device keys private inside the encrypted/protected state directory and never logging them.
   - Surface transport mode and connectivity status clearly in the dashboard device card and diagnostics without changing HomeKit accessory identities when falling back between LAN and cloud.

## Open decisions

- Verify which Xiaomi event subscription transport (e.g., documented cloud push / MQTT broker / local gateway) is legally and technically viable under MIT licensing and personal-account authorization boundaries.
- Decide how local device tokens/keys (if needed for LAN MIoT) are obtained via the authorized personal session and stored securely alongside `xiaomi-session.redb`.
- Determine deduplication and ordering rules when both push events and periodic reconciliation polls report the same property update.

## Acceptance criteria

- Push-delivered property changes trigger HAP event notifications on subscribed controllers without waiting for the 5-second poll cycle, and reconnects reconcile missed state cleanly.
- Wireless button fixtures emit the expected HAP `ProgrammableSwitchEvent` notifications for single, double, and long press events.
- Devices configured with local transport continue responding to HAP reads/writes when cloud reachability is simulated as unavailable in automated mock tests, and preserve AID/IID identities across transport transitions.

## Verification

Pending review and implementation.
