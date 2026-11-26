# Curtains and Air Conditioners in Apple Home

**Status** Implemented

**Legacy record** 0010. Original status `Completed`.

## Scope

Publish selected curtains as Window Covering services with current position, target position and movement state. Publish selected air conditioners as Heater Cooler services with power, heat and cool mode selection, measured room temperature and the device's target temperature. Retain switch, light, outlet, and temperature and humidity sensor mappings. Maintain an explicit capability table and unsupported-feature list in the current specs.

## Mapping and compatibility

Resolve the MIoT service and property IIDs from the published device spec. Curtains require readable and writable percentage position properties as applicable and a known movement enum. Heat and cool enum codes are resolved by label, and setpoints honor the declared Celsius range and step. Power and mode are separate HomeKit controls, with one Xiaomi property write per command. Heating and cooling thresholds represent the device's shared setpoint. Estimate active heating and cooling from the configured mode and measured temperature. Fan, dry and vendor-specific modes remain controllable from Xiaomi Home.

Reuse the polling, selection, write acknowledgement and event paths. Preserve existing AIDs and sensor IIDs. Publish the new control service within the same bridged accessory. Persist the additional mapping as optional catalog data with safe defaults for catalogs written by older builds.

## Verification

The Windows test suite exercised HomeKit writes for curtain position, air conditioner power, mode and setpoint. The controller received curtain position and air conditioner mode events and reconnected after restart with the same accessory and characteristic IDs. The suite also verified switch writes and humidity events.

The Windows acceptance instance loaded the public specs and published two `lumi.curtain.hmcn01` curtains and two air conditioners (`xiaomi.aircondition.ma5` and `xiaomi.aircondition.mt7`). The existing iPhone pairing remained registered after the upgrade. In the current setup, use the iPhone to verify the new tiles and physical controls.
