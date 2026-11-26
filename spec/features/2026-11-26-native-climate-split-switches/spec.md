# Native Air Conditioner Controls and Split Switch Routing

**Status** Implemented

**Legacy record** 0017. Original status `Completed`.

## Scope and evidence

Use the native Apple Home air conditioner control. Remove the separate mode-switch accessories. Keep Auto, Heat and Cool when the model declares them. Dry and Fan remain selectable in Xiaomi Home. Home Assistant HomeKit maps climate entities onto the standard HomeKit mode characteristic.

The affected dining and downlight entries are split channels of `lumi.ctrl_neutral2.v1`. Each entry has a matching parent in inventory. The public device specification defines the two relay properties on services 2 and 3. Xiaomi Miot Auto requests physical devices and resolves switches from the parent specification.

## Design

Map known split aliases to one logical relay service and route requests to the verified parent device. Keep the existing bridged accessory allocation and the channel's characteristic identifiers. Deduplicate requests if the same relay is reachable through multiple selections. Ensure results are mapped back to each requested logical property. Writes require the selected alias and its corresponding relay.

Use a compatible thermostat target indication when Xiaomi Home has selected a mode outside the HAP enum. Continue polling actual power, temperature and setpoint.

## Study light

Publish brightness and color temperature on the existing Lightbulb service when writable MIoT percentage and Kelvin properties are declared. Quantize writes to the advertised range and step. Apple Home uses reciprocal color temperature in mireds.

## Verification

The signed-session fixture verified the native HVAC service, absence of the old switch accessories, channel routing through a matching parent, and brightness and color-temperature writes from the existing Lightbulb service. On the Windows acceptance instance both selected Aqara relay channels returned values, and the paired controller fetched the revised accessory list. Actual light adjustments and relay operation in the iPhone app remain user checks.
