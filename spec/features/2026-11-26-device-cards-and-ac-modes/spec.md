# Device Cards and Apple Home Updates

**Status** Implemented

**Legacy record** 0014. Original status `Completed`.

## Scope

Show device cards in bordered room groups. Report whether a selected device has been published by the bridge. Notify Apple Home controllers of additions as well as removals. Expose each air conditioner's declared running modes in Apple Home.

## Design

Use the existing dashboard groups and selection state. Read published device IDs from the live HAP graph. Persist and advertise the configuration revision, then allow existing verified sessions to reconnect after every accessory graph change.

The native Heater Cooler service maps the declared Auto, Heat and Cool modes. Additional named switch services provide direct access to each running mode, including modes absent from the native Apple Home picker. Turning a mode switch on selects the mode, then powers on the unit if needed. Turning off the selected mode switch powers off the unit. Execute mode and power writes serially within one operation and stop on the first failure. Use the main service to power off. The named controls preserve the existing accessory ID and use stable service slots derived from MIoT mode codes.

## Acceptance

The independent controller reconnected after adding an initially absent window covering. It found the new accessory and exercised native Auto, named Dry, power and setpoint writes against a fixture. The Windows release served the card layout, reported that the selected curtain had been published, and published four mode switches for the selected `xiaomi.aircondition.mt7`. The LAN advertised configuration revision 16 with the existing pairing. Tile visibility and physical actuation require an iPhone check.
