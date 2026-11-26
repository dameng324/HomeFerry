# 0034 Trace HomeKit characteristic dispatch

**Status** Implemented

**Legacy record** 0034. Original status `Completed`.

## Scope

The operator confirmed using the iPhone Home thermostat mode menu for Cool and Heat. Configuration revision 35 showed a reachable MT7 thermostat and generic Xiaomi write acknowledgements around both reported windows. Existing thermostat-specific logging counted zero value requests. Add request dispatch evidence that can identify which published characteristic received a write while retaining pairing and service IDs.

Log value writes with their public HAP service and characteristic types, routing status and session sequence number. Log a bounded summary for subscription-only batches. A verified HTTP response log distinguishes reads from writes. Verified unsupported requests classify the route as Prepare, Secure Message, a known HAP route or other. The logs omit device IDs, instance IDs, names, raw requests and values.

## Operator follow-up

The 12:36 local-time retest used the iPhone Home Cool mode menu. The verified controller fetched configuration revision 35 with all thermostat values available. Characteristic requests in the window contained reads and subscription changes. Value writes totaled zero. A signed provider read found the unit still powered off. Verified unsupported request logging covers requests outside the characteristic endpoint, including Prepare attempts.

The next retest at 12:41 logged `PUT /prepare` as an unsupported verified request. The `404` explains why no value write followed. [Timed-write implementation](../2026-11-26-homekit-timed-writes/spec.md)

## Verification

- Verify classification for thermostat mode, thermostat temperature, light power and unknown characteristics.
- Run the Windows HomeKit and Xiaomi fixtures. Deploy with the existing pairing, check an updated controller read, and inspect the new trace for traffic from a subsequent operator action.

All 45 Rust tests, formatting, strict Clippy and the locked Windows release build passed. Value-write diagnostics are active at the default INFO level. Physical iPhone routing needs a command captured after deployment.
