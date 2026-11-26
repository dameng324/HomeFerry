# HumiditySensor · `82`

HAP service UUID `00000082-0000-1000-8000-0026BB765291`. Published for qualifying relative-humidity observations.

[HomeKit service index](device-capabilities.md) · [Xiaomi humidity readings](../xiaomi/0000A00A-temperature-humidity-sensor.md) · [Xiaomi humidifiers](../xiaomi/0000A00E-humidifier.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| CurrentRelativeHumidity | `10` | `float` | `pr,ev` | min `0`, max `100`, step `1`, unit `percentage` |

## Mapping notes

HomeFerry publishes CurrentRelativeHumidity as a read-only float between `0` and `100` percent with step `0.1` in the catalog. A device with a target humidity requires separate write semantics on a control service.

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

1. Verify both range endpoints and a fractional value. Confirm read-only permissions and events on provider changes.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
