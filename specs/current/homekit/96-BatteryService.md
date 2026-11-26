# BatteryService · `96`

HAP service UUID `00000096-0000-1000-8000-0026BB765291`. Candidate battery observation service.

[HomeKit service index](device-capabilities.md) · [Xiaomi vacuums](../xiaomi/0000A006-vacuum.md) · [Xiaomi locks](../xiaomi/0000A038-lock.md)

## Required characteristics

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| StatusLowBattery | `79` | `uint8` | `pr,ev` | `0` BatteryLevelNormal, `1` BatteryLevelLow |
| BatteryLevel | `68` | `uint8` | `pr,ev` | min `0`, max `100`, step `1`, unit `percentage` |
| ChargingState | `8F` | `uint8` | `pr,ev` | `0` NotCharging, `1` Charging, `2` NotChargeable |

## Mapping notes

BatteryLevel is a percentage. ChargingState distinguishes not charging, charging and a device that is not chargeable. Specify the source of the low-battery indicator before deriving it from a percentage.

## Optional HAP characteristics

The catalog defines these optional characteristics. The publication description above identifies the current mapping.

| Characteristic | Type | Format | Permissions | Metadata or valid values |
| --- | --- | --- | --- | --- |
| Name | `23` | `string` | `pr` | max length `64` |

## Integration checks

1. Check endpoints, low battery and each supported charging state. Confirm a paired controller renders battery as a service of the same device.

## Sources

[HAP service catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/services.json) · [HAP characteristic catalog](https://github.com/ikalchev/HAP-python/blob/9b4f0799e96c8b84ec42ee108c2f62ab15f01971/pyhap/resources/characteristics.json) · [HomeFerry validation checklist](device-capabilities.md#integration-validation)
