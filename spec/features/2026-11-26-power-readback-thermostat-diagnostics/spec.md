# 0033 Power readback and thermostat diagnostics

**Status** Implemented

**Legacy record** 0033. Original status `Completed`.

## Scope

Confirm acknowledged power writes on both the device card and device dialog with bounded per-device readback. Investigate the reported thermostat control failure using the acceptance log. Publish the documented thermostat enum metadata and log command stages with no device identifiers, setpoints or credentials.

## Acceptance incident

The selected and published study thermostat uses the public MT7 revision 1 profile. The paired controller fetched configuration revision 34 and the populated thermostat catalog. Web readback found the device powered off. The reported attempt window contained successful HAP characteristic responses and no logged Xiaomi property writes from HomeKit. The previous status-only log could not identify value writes within the successful responses.

The thermostat previously published an enum value list for each mode field. The numeric bounds and step now follow the [Apple ADK characteristic definitions](https://github.com/apple/HomeKitADK/blob/fb201f98f5fdc7fef6a455054f08b59cca5d1ec8/HAP/HAPCharacteristicTypes.h). Schema revision 8 makes the updated metadata visible to paired controllers. A fresh phone operation is required to establish where its physical power-on request stops.

## Follow-up on configuration revision 35

The Windows acceptance instance served a populated thermostat catalog during the reported iPhone attempts. After restart and through 12:25 local time, the thermostat value request count was zero. Four generic Xiaomi write acknowledgements appeared around 12:22, each followed by an HAP `204`. The logs omit the target of those writes. The thermostat path logs the mode or setpoint field before it calls the provider. A later signed read showed the study MT7 powered off with a saved Cool mode and a 27 °C setpoint.

A target temperature change and a mode change use separate HAP characteristics. The selected mode controls power. The next diagnostic requires identifying the iPhone action that produced the reported temperature changes or correlating a direct Cool or Heat selection with the thermostat traces. The signed-session HomeKit round-trip test passed again, including power-on from Off and a combined mode and setpoint command.

## Acceptance

- A stale first read does not reverse the displayed power while confirmation is pending. The control settles on a matching read or reports that the write could not be confirmed and displays the latest readable state.
- A busy `409` can be retried within a small bound. Retrying a definitive write rejection or a transport failure could resend a command and must be avoided.
- Thermostat control logs distinguish value requests, rejected command plans, and provider acknowledgements. The accessory retains its existing service and characteristic IDs.
- Windows tests cover power confirmation and thermostat metadata. Acceptance deployment preserves the Xiaomi link and HomeKit pairing. Physical iPhone control requires a new attempt after deployment to correlate the command stages.

## Verification

All 44 Rust tests and seven frontend tests passed. The added cases exercise stale readback, readback expiration, bounded busy retries and thermostat mode metadata. Formatting, strict Clippy and both production builds passed on Windows.
