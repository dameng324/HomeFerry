# 0040 Dashboard curtain and appliance controls

**Status** Implemented

**Legacy record** 0040. Original status `Completed`.

Add local dashboard status and native controls for Aqara curtains and supported appliance models from the current Xiaomi inventory. Preserve existing HomeKit selection, identities and pairing. Keep the protected Aqara outlet excluded.

## Design

- Resolve a model-specific allowlist against the public MIoT instance. Resolve service and property IDs, formats, access, ranges and enum labels on the server. The client selects an inventory device and a named field or action. It cannot select a provider address.
- Show curtain position, target and motion, with open, close, apply and pause commands where declared. Use the native position property and the explicit Pause enum member for the Aqara HMCN01 curtain motor.
- Reuse the visible-card polling batch for appliance readouts. Show settings and commands in the device dialog, then reread status after provider acknowledgement. Use declared bounds and enum choices. Render missing readings separately.
- Cover fan, purifier, vacuum, TV, speakers, laundry, dishwasher, refrigerator, water heater, water purifier, camera settings, cooker, health pot, juicer, microwave, printer, gateway, lock, gas sensor, walking pad, router, watch and scale as their readable properties and model-specific commands permit. Button events and video streaming need separate transports. Keep location and network credentials out of the dashboard, and keep the walking pad's remote controls limited to stopping.
- Use the signed session for allowlisted zero-argument actions and verify a matching acknowledgement. Preserve the existing card power and inventory selection contracts.

## Acceptance

Run Windows formatting, lint, build and test gates. Use signed fixtures to verify model resolution, protected outlet rejection, curtain position and pause, an appliance setting, action acknowledgement and failure. Deploy with rollback and verify live status reads and embedded assets without actuating equipment.

## Verification

Formatting, strict Clippy, 50 Rust tests, nine web tests and the Windows release build passed. The signed fixture verified curtain reads, position validation, Pause enum resolution, appliance mode writes, successful action acknowledgement, provider rejection and protected outlet exclusion. The action request envelope was checked against the [pinned Homebridge MIoT reference](https://github.com/merdok/homebridge-miot/blob/46b1dd1c8861eaaa1b261abd2785b047fc82e486/lib/protocol/MiCloud.js#L444-L449).

The acceptance instance served the rebuilt assets and returned 27 profiles across 26 model revisions. Both curtains returned position, target and movement. Xiaomi returned readings for 23 devices in the final batch. The juicer, gas sensor, router and scale returned no readable properties. Physical commands were exercised against the provider fixture. The paired bridge reported revision `45`. The protected outlet was excluded from the dashboard controls and bridge selection. A rollback executable and bridge database were retained.
