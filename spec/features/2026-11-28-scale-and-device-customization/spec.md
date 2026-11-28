# Higher device scale, per-device HomeKit mapping and expanded models

**Status** Draft

**Drafted** 2026-11-28

**Approval** Pending review.

## Problem and scope

Three practical limits restrict adoption in larger or more varied Xiaomi smart-home setups:
1. [Xiaomi devices in Apple Home](../../current/xiaomi-homekit.md) currently caps bridge selection at **24 devices**, whereas real households with wall switches and room sensors commonly exceed 40–100 devices (HAP supports up to 150 accessories per bridge).
2. Users cannot customize how a device projects into Apple Home—for example, selecting individual channels on a multi-gang switch or exposing a smart wall switch controlling a non-smart ceiling fixture as a HomeKit `Lightbulb` instead of a `Switch`.
3. Several high-demand Xiaomi device families—such as RGB color lights (hue/saturation), humidifiers ([profile](../../current/xiaomi/0000A00E-humidifier.md)), heaters ([profile](../../current/xiaomi/0000A01A-heater.md)), and additional multi-channel switches—remain dashboard-only or unsupported in Apple Home.

This feature covers scaling the bridge selection limit safely, per-device/per-channel HomeKit projection overrides, and expanding verified HomeKit device families. Camera video streaming (RTP), locks, and stateless programmable switches requiring push events are covered separately. [Xiaomi-to-HomeKit bridge](../../current/xiaomi-homekit.md) · [HAP bridge](../../current/homekit-bridge.md)

## Requirements

1. **Scale beyond 24 bridged devices**:
   - Evaluate and raise the per-bridge selection limit toward the HAP accessory ceiling while bounding Xiaomi cloud property-poll batch sizes, concurrency, and memory usage.
   - Ensure inventory refresh, `/accessories` payload generation, and 5-second property polling degrade gracefully (or batch cleanly without starving HAP writes or hitting provider rate limits) as accessory counts grow.
2. **Per-device and per-channel HomeKit overrides**:
   - Allow operators in the dashboard to choose a compatible HomeKit display category override where safe (e.g., `Switch` ↔ `Lightbulb` ↔ `Outlet` for relay channels) and optionally exclude unused channels on multi-channel devices.
   - Preserve durable HomeKit AID/IID allocation rules and tombstone previously published identities when overrides change, bumping the HAP configuration number consistently without corrupting existing pairings.
3. **Expanded HomeKit device support**:
   - Add HomeKit projection and command/state round-trips for RGB color lights (`Hue` and `Saturation` characteristics when declared by the MIoT spec), humidifiers (`HumidifierDehumidifier` service `BD`), and space heaters (`HeaterCooler` / `Thermostat` where MIoT properties match).
   - Back each newly supported capability with public MIoT instance fixtures and independent HAP controller tests before advertising support in [the compatibility matrix](../../current/compatibility.md).

## Open decisions

- Determine the safe maximum bridged device count (e.g., 64, 100, or dynamic up to 149 non-bridge accessories) based on Xiaomi cloud batch API limits and polling latency.
- Decide how changing a device's HomeKit category override (e.g., `Switch` → `Lightbulb`) handles Apple Home identity: whether it bumps configuration on the same AID with new service IIDs or allocates a fresh AID/tombstones the old one so Apple Home does not retain stale service caches.
- Confirm whether per-device overrides are stored in `xiaomi-session.redb` (alongside selection) or `hap.redb`, and how backup/restore preserves them.

## Acceptance criteria

- Automated fixtures verify selecting and publishing more than 24 eligible devices (up to the chosen cap) with bounded polling batches and valid `/accessories` responses.
- Toggling a relay override from `Switch` to `Lightbulb` updates the Apple Home preview and `/accessories` database deterministically and preserves identity across restarts.
- New RGB light, humidifier, and heater mappings pass both MIoT fixture tests and independent HAP controller read/write/event interoperability tests.

## Verification

Pending review and implementation.
