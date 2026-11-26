# 0032 Native dashboard ranges and HomeKit limits

**Status** Implemented

**Legacy record** 0032. Original status `Completed`.

## Scope

Keep the device-declared ranges in dashboard controls and apply the Apple reference bounds to the HomeKit accessories. Use `0..100 °C` for current temperature, `10..38 °C` for target temperature, and `50..400` mirek for color temperature. See the [public specification and ADK comparison](../2026-11-26-xiaomi-property-event-feasibility/spec.md#temperature-and-light-ranges).

## Acceptance

- Dashboard controls report and accept MIoT units, ranges and steps, including supported values outside the HAP range.
- HomeKit clamps observations and publishes writable bounds within both the Apple range and the device's usable range. Commands quantize to a native step inside those bounds.
- Direct reads, catalog reads, write responses and events agree. Multiple native values that clamp to the same endpoint produce no duplicate event.
- Existing pairings and accessory identities survive the metadata revision. Verify on Windows with the signed-session fixture and the acceptance instance.

## Verification

The signed-session fixture verifies that the dashboard can set `2000 K` and `45 °C` while HomeKit reports `400` mirek and `38 °C`. A native ambient reading of `−8 °C` appears as `0 °C` on the thermostat and temperature sensor. The fixture verifies the event boundary and an unchanged HAP value after a further native adjustment. Independent unit coverage verifies how endpoints align to native steps. The HAP schema advances to `7` to refresh controller metadata. All 44 Rust tests and four frontend tests passed on Windows. Formatting, strict Clippy, the frontend production build and the locked Windows release build passed.
