# HeaterCooler · `BC`

HAP service UUID `000000BC-0000-1000-8000-0026BB765291`. Candidate service for independently active heater or cooler controls.

[HomeKit service index](device-capabilities.md) · [Xiaomi air conditioners](../xiaomi/0000A004-air-conditioner.md) · [Xiaomi heaters](../xiaomi/0000A01A-heater.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Active | `B0` | `uint8` | `pr,pw,ev` | `0` Inactive, `1` Active |
| CurrentHeaterCoolerState | `B1` | `uint8` | `pr,ev` | `0` Inactive, `1` Idle, `2` Heating, `3` Cooling |
| TargetHeaterCoolerState | `B2` | `uint8` | `pr,pw,ev` | `0` Auto, `1` Heat, `2` Cool |
| CurrentTemperature | `11` | `float` | `pr,ev` | min `-270`, max `100`, step `0.1`, unit `celsius` |

## Mapping notes

Active is distinct from target HVAC mode. Here TargetHeaterCoolerState uses `0` Auto, `1` Heat, and `2` Cool. Separate heating and cooling thresholds require matching provider semantics. TemperatureDisplayUnits changes the display preference while temperature values remain Celsius. HomeFerry publishes the Thermostat service for its existing Xiaomi air conditioner mapping. [Thermostat](4A-Thermostat.md)

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| LockPhysicalControls | `A7` | `uint8` | `pr,pw,ev` | `0` ControlLockDisabled, `1` ControlLockEnabled |
| Name | `23` | `string` | `pr` | max length `64` |
| RotationSpeed | `29` | `float` | `pr,pw,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| SwingMode | `B6` | `uint8` | `pr,pw,ev` | `0` SwingDisabled, `1` SwingEnabled |
| CoolingThresholdTemperature | `0D` | `float` | `pr,pw,ev` | min `10`, max `35`, step `0.1`, unit `celsius` |
| HeatingThresholdTemperature | `12` | `float` | `pr,pw,ev` | min `0`, max `25`, step `0.1`, unit `celsius` |
| TemperatureDisplayUnits | `36` | `uint8` | `pr,pw,ev` | `0` Celsius, `1` Fahrenheit |

## Integration checks

1. Verify each supported target value, separate Active behavior and current heating, cooling and idle states. Check whether a device exposes one or two setpoints.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
