# 0037 Separate airer light and lift in HomeKit

**Status** Implemented

**Legacy record** 0037. Original status `Completed`.

## Scope

Publish the selected M1 Super as a lift accessory and a Lightbulb accessory in Apple Home. Keep one MIoT device, dashboard card and bridge-selection entry. Retain the previous HomeKit AID and covering service IDs for the lift. Allocate a stable additional AID for the light and add a light suffix to its default name.

Keep the physical device key for Xiaomi reads and writes. Use a separate namespace for light accessory allocations. Persist both accessories and count selection by physical device when validating saved catalogs. A layout change advances the HomeKit configuration revision and preserves pairing.

## Acceptance

- Upgrade an existing combined airer allocation and verify that the lift retains its previous AID. Reopen the saved state and verify that the additional light AID persists.
- Verify independent HAP writes to the light and lift with the signed Xiaomi fixture. Verify that the dashboard still lists the physical device once.
- Deploy to the Windows acceptance bridge and verify publication and controller refresh without actuating the physical equipment.

## Verification

The upgrade fixture retains the lift AID and pairing, reopens the new light AID, and verifies the saved catalog at the physical device selection limit. The signed provider fixture confirms independent accessory addresses, light and lift writes, and a single published physical device entry for the airer. All 48 Windows tests, strict Clippy, formatting and the locked release build passed.
