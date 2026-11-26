# LightSensor · `84`

HAP service UUID `00000084-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md) · [Xiaomi motion and lux sensors](../xiaomi/0000A014-motion-sensor.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| CurrentAmbientLightLevel | `6B` | `float` | `pr,ev` | min `0.0001`, max `100000`, unit `lux` |

## Mapping notes

CurrentAmbientLightLevel is a lux value. Check the provider unit and how a zero reading maps into the HAP minimum. A missing observation needs the normal unavailable state.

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

1. Measure a dark and bright condition, including a provider value of zero. Confirm that lux updates leave the motion characteristic independent.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
