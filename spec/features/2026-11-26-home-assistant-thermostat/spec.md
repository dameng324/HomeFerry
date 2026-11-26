# 0019 Home Assistant thermostat compatibility

**Status** Implemented

**Legacy record** 0019. Original status `Completed`.

## Scope

Publish each Xiaomi air conditioner as one primary HomeKit Thermostat while retaining the accessory identity and pairing. Use the model's shared setpoint and supported Off, Heat, Cool and Auto options. Keep the existing sensor services.

## Design

Home Assistant HomeKit (`65ad08efb8c9f567ae606d58f2e07dc40e9fc264`, `type_thermostats.py`) uses Thermostat with a single target temperature for a single-setpoint entity. It translates Off, Heat, Cool and Auto, displays Dry and Fan as Cool when Cool is supported, ignores a repeat mode from the controller, and processes mode before temperature in the same characteristic request. HAP-python defines the required temperature display units characteristic. Xiaomi Miot Auto (`8ac4df7005aefb6a92ae5f66f53fa56e2e548c16`, `climate.py`) combines power and mode when switching an off air conditioner to an operating mode. Its action is derived from the Xiaomi mode and power state.

Implement the behavior in Rust using the existing Xiaomi session driver. Bound each HVAC request to one device, one target mode and one target temperature, and retain acknowledged progress when the provider rejects a later operation. Keep the thermostat service IID and the ambient-temperature IID, and allocate new IIDs for characteristics whose types change. Increment the HAP schema version.

## Acceptance and verification

The independent paired controller exercised the signed-session fixture, including Off, power-on through mode selection, multi-characteristic requests, mode echoes, write rejection and partial acknowledgement, and temperature limits. On Windows, the existing controller read configuration revision 32 after the upgrade. The catalog contained one Thermostat and its characteristics were all available. The iPhone interface and physical air conditioner operation still require household acceptance.
