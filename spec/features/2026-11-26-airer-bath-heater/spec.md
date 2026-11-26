# 0036 Clothes airer and bath heater controls

**Status** Implemented

**Legacy record** 0036. Original status `Completed`.

## Scope

Add the M1 Super clothes airer and Viomi V1 bath heater revisions found in inventory to the dashboard and the HomeKit bridge. Use one device entry and one stable accessory identity per physical device. Resolve the exact public MIoT instance before mapping any control.

| Device | Dashboard | HomeKit |
| --- | --- | --- |
| `mrbond.airer.m1super` revision 1 | Light power, up, down and pause | Lightbulb and WindowCovering. Target `100` raises, `0` lowers, and Hold Position pauses. Position reflects the last acknowledged endpoint. Start and pause use `50` as the unknown-position placeholder. |
| `viomi.bhf_light.v1` revision 1 | Light power | Lightbulb |

The dashboard keeps quick light power on both cards. The motor uses its declared write-only enum.

## Acceptance

- Verify the exact model profiles and command addresses using private synthetic provider state and the independent HAP controller.
- Preserve existing identities and pairings. Add only these two devices to the acceptance bridge selection and verify the refreshed catalog without moving or heating physical equipment.
- Document the model behavior and preserve complete public instance responses.

## Verification

The signed-session fixture verifies both light addresses, the two endpoint commands, write-only pause, the rejected intermediate target and the HomeKit position estimate after a dashboard command. It also verifies that the bath heater has one published light service and that its heating service cannot be written through the dashboard. Both public instance responses were preserved byte for byte. All 47 Rust tests, seven web tests, strict Clippy, formatting and the Windows release build passed.

Both devices were selected and published on the Windows acceptance bridge. The paired controller read configuration revision 43. Live dashboard reads confirmed both lighting states and the airer's lift action availability. Physical movement and lighting writes were exercised only in the synthetic provider fixture.
