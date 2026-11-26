# ContactSensor · `80`

HAP service UUID `00000080-0000-1000-8000-0026BB765291`. Candidate service.

[HomeKit service index](device-capabilities.md) · [Xiaomi contact sensors](../xiaomi/0000A016-magnet-sensor.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| ContactSensorState | `6A` | `uint8` | `pr,ev` | `0` ContactDetected, `1` ContactNotDetected |

## Mapping notes

ContactSensorState uses `0` when physical contact is detected and `1` when it is absent. A Boolean provider reading may have a different polarity. Battery and tamper status can be added when the model reports them.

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

1. Test magnet present and absent, then compare the HAP value and the label shown in Apple Home.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
