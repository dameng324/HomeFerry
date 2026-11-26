# TemperatureSensor · `8A`

HAP service UUID `0000008A-0000-1000-8000-0026BB765291`. Published for qualifying Celsius observations.

[HomeKit service index](device-capabilities.md) · [Xiaomi temperature readings](../xiaomi/0000A00A-temperature-humidity-sensor.md) · [Xiaomi air conditioners](../xiaomi/0000A004-air-conditioner.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| CurrentTemperature | `11` | `float` | `pr,ev` | HAP-python catalog `−270..100 °C`, step `0.1`. |

## Mapping notes

HomeFerry publishes CurrentTemperature as a read-only float in Celsius with metadata `−100..100`, step `0.1`. Apple's public R1 and Open Source ADK list `0..100 °C`. HomeFerry retains below-freezing observations, which some Xiaomi models declare. [Range comparison](../../features/0031-xiaomi-property-event-feasibility.md#temperature-and-light-ranges)

It can publish an ambient reading both here and on the same accessory’s Thermostat. The optional Name and status characteristics in the catalog require separate evidence if added.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Name | `23` | `string` | `pr` | max length `64` |
| StatusActive | `75` | `bool` | `pr,ev` | `true` or `false` |
| StatusFault | `77` | `uint8` | `pr,ev` | `0` NoFault, `1` GeneralFault |
| StatusLowBattery | `79` | `uint8` | `pr,ev` | `0` BatteryLevelNormal, `1` BatteryLevelLow |
| StatusTampered | `7A` | `uint8` | `pr,ev` | `0` NotTampered, `1` Tampered |

## Integration checks

1. Observe a negative or fractional value, a valid subsequent update and an unavailable provider row. Compare the separate sensor read with the Thermostat reading when both reference the same property.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
